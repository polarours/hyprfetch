use anyhow::Result;
use std::env;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

use crate::animation::{self, Spinner};
use crate::cli::CliArgs;
use crate::config::{self, ModuleConfig, RuntimeConfig};
use crate::logo;
use crate::model::{ModuleOutput, OutputRow};
use crate::modules::{ModuleContext, build_module};
use crate::plugins::run_plugin;
use crate::providers::{Providers, SystemProvider};
use crate::render;
use crate::util;

#[derive(Debug, Default)]
pub struct App;

/// Collect every configured module, returning them in config order.
///
/// Sequential. Parallelism was tried twice and measured no better: running all
/// twenty modules as threads came out *slower* (thread spawn plus the external
/// commands contending for cores), and lifting just the GPU — whose `nvidia-smi`
/// probe looked like the obvious win at ~52 ms — moved the median by less than
/// the noise floor. This path is also what the CPU delta depends on: CPU runs
/// last so its usage window spans the collection.
fn collect_outputs(runtime: &RuntimeConfig, providers: &Providers) -> Vec<ModuleOutput> {
    let cpu_index = runtime
        .modules
        .iter()
        .position(|module| module.name == crate::model::ModuleId::Cpu);
    let context = ModuleContext { runtime, providers };

    let mut collected = runtime
        .modules
        .iter()
        .enumerate()
        .filter(|(index, _)| Some(*index) != cpu_index)
        .map(|(_, module_config)| {
            let output = build_module(module_config.name).run(&context, module_config);
            apply_module_display_options(output, module_config)
        })
        .collect::<Vec<_>>();

    if let Some(index) = cpu_index {
        let config = &runtime.modules[index];
        let output = build_module(config.name).run(&context, config);
        collected.insert(index, apply_module_display_options(output, config));
    }

    collected
}

impl App {
    pub fn new() -> Self {
        Self
    }

    pub fn run(&self, cli: CliArgs) -> Result<String> {
        Ok(self.render_with_reveal(cli)?.0)
    }

    /// Render the fetch output and decide how to present it: static, a plain
    /// line-by-line reveal, or the two-phase logo-first reveal.
    fn render_with_reveal(&self, cli: CliArgs) -> Result<(String, animation::Reveal)> {
        self.render_with_reveal_phase(cli, None)
    }

    fn render_with_reveal_phase(
        &self,
        cli: CliArgs,
        live_phase: Option<u32>,
    ) -> Result<(String, animation::Reveal)> {
        let loaded = config::load(&cli)?;
        let mut runtime = config::merge(&cli, loaded.config);
        runtime.live_phase = live_phase;
        let providers = Providers::with_system(SystemProvider::with_fast(runtime.fast));
        let json = runtime.json;
        let diagnostics = runtime.diagnostics;
        // `static` turns every motion off, spinner included.
        let animated = runtime.animation != animation::RevealStyle::Static;
        let reveal = if animation::should_reveal(
            animated,
            json,
            diagnostics,
            runtime.is_plain(),
            util::stdout_is_tty(),
        ) {
            animation::Reveal::Lines
        } else {
            animation::Reveal::Static
        };
        let show_spinner = should_show_spinner(
            animated,
            json,
            diagnostics,
            runtime.is_plain(),
            runtime.appearance.color == crate::model::ColorMode::Never,
            util::stdout_is_tty(),
        );
        let spinner_palette = runtime.appearance.palette;
        // The spinner follows the same colour rules as the rendered output:
        // NO_COLOR turns the auto mode off for both.
        let spinner_colors = runtime.appearance.color == crate::model::ColorMode::Always
            || (runtime.appearance.color == crate::model::ColorMode::Auto
                && util::stdout_is_tty()
                && env::var_os("NO_COLOR").is_none());

        let mut collect = || {
            providers.hyprland.prefetch();
            let os_info = providers.system.os_info().ok();
            runtime.resolved_logo = logo::resolve(runtime.logo, os_info.as_ref());
            let context = ModuleContext {
                runtime: &runtime,
                providers: &providers,
            };

            // The CPU usage module needs a real sampling window between two
            // /proc/stat reads. Run it last so it reuses the time spent on the
            // other modules (hyprctl, GPU, audio, network) instead of adding
            // its own sleep. Its output is put back in config order afterwards.
            let cpu_index = runtime
                .modules
                .iter()
                .position(|m| m.name == crate::model::ModuleId::Cpu);
            let mut outputs = runtime
                .modules
                .iter()
                .enumerate()
                .filter(|(i, _)| Some(*i) != cpu_index)
                .map(|(_, module_config)| {
                    let output = build_module(module_config.name).run(&context, module_config);
                    apply_module_display_options(output, module_config)
                })
                .collect::<Vec<_>>();
            if let Some(index) = cpu_index {
                let cpu_output = build_module(crate::model::ModuleId::Cpu)
                    .run(&context, &runtime.modules[index]);
                let cpu_output = apply_module_display_options(cpu_output, &runtime.modules[index]);
                outputs.insert(index, cpu_output);
            }
            outputs.extend(runtime.plugins.iter().map(run_plugin));
            outputs
        };

        let outputs = if show_spinner {
            Spinner::with_palette(
                "Collecting system information",
                spinner_palette,
                spinner_colors,
            )
            .run(collect)
        } else {
            collect()
        };

        let (output, logo_width) = render::render(&outputs, &runtime)?;
        // Scrubbing happens on the finished text, so every row stays in place
        // and only the values change.
        let scrubbed = runtime.redact;
        let output = if scrubbed {
            crate::redact::redact(&output)
        } else {
            output
        };
        // The chosen style upgrades the reveal now that the logo width is
        // known: a layout without a logo column falls back to plain lines,
        // and a gated run stays static whatever the style says.
        //
        // The split and wave stories step the cursor back up over the printed
        // output; when the output is as tall as the window, the cursor cannot
        // return to the first row and the intermediate frames would scramble.
        // The single-pass reveal has no cursor motion, so it takes over.
        let fits_window = match render::detect_terminal_rows() {
            Some(rows) => output.lines().count() < rows,
            None => false,
        };
        let reveal = match (runtime.animation, logo_width) {
            (animation::RevealStyle::Split, Some(width))
                if reveal == animation::Reveal::Lines && fits_window =>
            {
                animation::Reveal::TwoPhase { width }
            }
            (animation::RevealStyle::Wave, Some(width))
                if reveal == animation::Reveal::Lines && fits_window =>
            {
                animation::Reveal::Wave { width }
            }
            (_, _) => reveal,
        };
        // The split and wave reveals cut each line at the logo width and step the
        // cursor back up over them. Scrubbing shortens some values (the account
        // name in the header sits well inside that prefix), so those cuts would
        // land in the wrong place and eat the header. The line-by-line reveal
        // prints whole lines and is safe to combine with redaction.
        let reveal = if scrubbed {
            match reveal {
                animation::Reveal::TwoPhase { .. } | animation::Reveal::Wave { .. } => {
                    animation::Reveal::Lines
                }
                other => other,
            }
        } else {
            reveal
        };

        Ok((output, reveal))
    }

    /// The single-shot run: render, then show the output — animated when the
    /// terminal and the mode allow it, printed at once otherwise.
    pub fn run_once(&self, cli: CliArgs) -> Result<()> {
        let (output, reveal) = self.render_with_reveal(cli)?;
        send_icon_images(&output);
        animation::present(&output, &reveal);
        io::stdout().flush().ok();
        Ok(())
    }

    /// Animate in the foreground until Ctrl+C.
    ///
    /// This is the only place the picture can be kept moving without lying to
    /// the terminal: a background process cannot tell whether the screen has
    /// scrolled, so it eventually paints the logo over whatever a command
    /// printed. In the foreground the loop owns the screen, so the rows stay
    /// valid and the layout never corrupts.
    pub fn run_live(&self, cli: CliArgs, fps: u64) -> Result<()> {
        let loaded = config::load(&cli)?;
        let mut runtime = config::merge(&cli, loaded.config);
        let providers = Providers::with_system(SystemProvider::with_fast(runtime.fast));

        providers.hyprland.prefetch();
        let os_info = providers.system.os_info().ok();
        runtime.resolved_logo = logo::resolve(runtime.logo, os_info.as_ref());

        let mut outputs = collect_outputs(&runtime, &providers);
        outputs.extend(runtime.plugins.iter().map(run_plugin));

        let delay = Duration::from_millis((1000 / fps.max(1)).max(40));
        let mut phase: u32 = 0;
        let mut icon_images_sent = false;
        loop {
            runtime.live_phase = Some(phase);
            let (output, _) = render::render(&outputs, &runtime)?;
            let output = if runtime.redact {
                crate::redact::redact(&output)
            } else {
                output
            };
            if !icon_images_sent {
                send_icon_images(&output);
                icon_images_sent = true;
            }
            print!("\x1b[H{output}\x1b[J");
            io::stdout().flush().ok();
            thread::sleep(delay);
            phase = phase.wrapping_add(1);
        }
    }

    pub fn run_watch(&self, cli: CliArgs) -> Result<()> {
        let interval = Duration::from_secs(watch_interval_seconds(cli.watch_interval));
        let redraw = util::stdout_is_tty();
        let mut first = true;
        let mut icon_images_sent = false;

        loop {
            if redraw && !first {
                // Move the cursor home and clear the rest of the screen so each
                // refresh replaces the previous one instead of scrolling.
                print!("\x1b[H\x1b[J");
            }

            let (output, reveal) = self.render_with_reveal(cli.clone())?;
            // Only the first frame animates: a watch that flickers row by row
            // on every refresh would be exhausting instead of elegant.
            let reveal = if first {
                reveal
            } else {
                animation::Reveal::Static
            };
            if !icon_images_sent {
                send_icon_images(&output);
                icon_images_sent = true;
            }
            animation::present(&output, &reveal);
            first = false;
            io::stdout().flush().ok();
            thread::sleep(interval);
        }
    }
}

/// Transmit the inline icon image once, ahead of the text that references it.
///
/// The placeholder cells in the output only address the image id; the PNG has
/// to be sent first (quietly, as a virtual placement). Nothing is sent when the
/// output carries no placeholder — piped renders, plain text, other terminals.
fn send_icon_images(output: &str) {
    if output.contains(crate::icon_image::PLACEHOLDER) {
        print!("{}", crate::icon_image::transmission());
        io::stdout().flush().ok();
    }
}

/// A zero-second watch interval would make `run_watch` spin at full CPU,
/// reloading config and every module in a tight loop. Clamp it to one second.
fn watch_interval_seconds(requested: u64) -> u64 {
    requested.max(1)
}

fn should_show_spinner(
    animated: bool,
    json: bool,
    diagnostics: bool,
    plain: bool,
    color_never: bool,
    is_tty: bool,
) -> bool {
    animated && !json && !diagnostics && !plain && !color_never && is_tty
}

#[cfg(test)]
mod spinner_tests {
    use super::{should_show_spinner, watch_interval_seconds};

    #[test]
    fn watch_interval_never_spins_at_zero() {
        assert_eq!(watch_interval_seconds(0), 1);
        assert_eq!(watch_interval_seconds(5), 5);
    }

    #[test]
    fn spinner_needs_a_terminal() {
        assert!(should_show_spinner(true, false, false, false, false, true));
        assert!(!should_show_spinner(
            true, false, false, false, false, false
        ));
    }

    #[test]
    fn spinner_respects_plain_and_machine_modes() {
        assert!(!should_show_spinner(true, false, false, true, false, true));
        assert!(!should_show_spinner(true, true, false, false, false, true));
        assert!(!should_show_spinner(true, false, true, false, false, true));
        assert!(!should_show_spinner(true, false, false, false, true, true));
    }
}

/// Render a `format` template against a module's JSON data.
///
/// Placeholders `{field}` are replaced with scalar values from the data object.
/// An optional precision specifier rounds numbers: `{usage_percent:.0}` → `7`.
/// Missing fields are left as-is so a typo is visible instead of silently
/// producing an empty value. Arrays/objects are stringified compactly.
fn render_format(template: &str, data: &serde_json::Value) -> String {
    let mut out = String::with_capacity(template.len());
    let chars: Vec<char> = template.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{' {
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == '}') {
                let inner: String = chars[i + 1..i + 1 + end].iter().collect();
                let (field, precision) = match inner.split_once(":.") {
                    Some((f, p)) => (f, p.parse::<usize>().ok()),
                    None => (inner.as_str(), None),
                };
                if let Some(value) = data.get(field) {
                    let text = match value {
                        serde_json::Value::String(v) => v.clone(),
                        serde_json::Value::Number(v) => match precision {
                            Some(p) => format!("{:.*}", p, v.as_f64().unwrap_or(0.0)),
                            None => v.to_string(),
                        },
                        serde_json::Value::Bool(v) => v.to_string(),
                        serde_json::Value::Null => String::new(),
                        other => other.to_string(),
                    };
                    out.push_str(&text);
                    i += end + 2;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn apply_module_display_options(
    mut output: ModuleOutput,
    module_config: &ModuleConfig,
) -> ModuleOutput {
    let labels = module_config.option_string_map("labels");
    if !labels.is_empty() {
        for row in &mut output.rows {
            if let Some(label) = labels.get(&row.key) {
                row.key.clone_from(label);
            }
        }
    }

    if let Some(format) = module_config.option_string("format") {
        let value = render_format(&format, &output.data);
        let key = output
            .rows
            .first()
            .map(|r| r.key.clone())
            .unwrap_or_default();
        let meter = output.rows.first().and_then(|r| r.meter);
        output.rows = vec![if let Some(percent) = meter {
            OutputRow::metered(key, value, percent)
        } else {
            OutputRow::new(key, value)
        }];
    }

    if output.rows.len() == 1
        && let Some(label) = module_config.option_string("label")
    {
        output.rows[0].key = label;
    }

    output
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;
    use toml::Value;

    use super::{apply_module_display_options, render_format};
    use crate::config::ModuleConfig;
    use crate::model::{ModuleId, ModuleOutput, OutputRow};

    #[test]
    fn applies_single_row_label_override() {
        let mut options = BTreeMap::new();
        options.insert("label".to_string(), Value::String("Distro".to_string()));
        let config = ModuleConfig {
            name: ModuleId::Os,
            enabled: true,
            options,
        };
        let output = ModuleOutput::ok(
            ModuleId::Os,
            vec![OutputRow::new("OS", "Arch Linux")],
            json!({}),
        );

        let output = apply_module_display_options(output, &config);
        assert_eq!(output.rows[0].key, "Distro");
    }

    #[test]
    fn applies_multi_row_label_map_override() {
        let mut labels = toml::map::Map::new();
        labels.insert("Workspace".to_string(), Value::String("WS".to_string()));
        labels.insert("Clients".to_string(), Value::String("Wins".to_string()));

        let mut options = BTreeMap::new();
        options.insert("labels".to_string(), Value::Table(labels));
        let config = ModuleConfig {
            name: ModuleId::Hyprland,
            enabled: true,
            options,
        };
        let output = ModuleOutput::ok(
            ModuleId::Hyprland,
            vec![
                OutputRow::new("Hyprland", "0.48.1"),
                OutputRow::new("Workspace", "1"),
                OutputRow::new("Clients", "4"),
            ],
            json!({}),
        );

        let output = apply_module_display_options(output, &config);
        assert_eq!(output.rows[0].key, "Hyprland");
        assert_eq!(output.rows[1].key, "WS");
        assert_eq!(output.rows[2].key, "Wins");
    }

    #[test]
    fn format_replaces_scalar_placeholders() {
        let data = json!({"name": "Arch Linux", "usage_percent": 6.923});
        assert_eq!(render_format("{name}", &data), "Arch Linux");
        assert_eq!(
            render_format("{name} ({usage_percent:.0}%)", &data),
            "Arch Linux (7%)"
        );
        assert_eq!(render_format("{usage_percent:.1}", &data), "6.9");
    }

    #[test]
    fn format_keeps_literals_and_visible_typos() {
        let data = json!({"name": "Arch Linux"});
        assert_eq!(render_format("OS = {name}!", &data), "OS = Arch Linux!");
        assert_eq!(render_format("{missing}", &data), "{missing}");
    }

    #[test]
    fn format_option_rewrites_rows_and_keeps_meter() {
        let mut options = BTreeMap::new();
        options.insert("format".to_string(), Value::String("{model}".to_string()));
        let config = ModuleConfig {
            name: ModuleId::Cpu,
            enabled: true,
            options,
        };
        let output = ModuleOutput::ok(
            ModuleId::Cpu,
            vec![OutputRow::metered("CPU", "old value", 42.0)],
            json!({"model": "Ryzen 9", "usage_percent": 42.0}),
        );
        let out = apply_module_display_options(output, &config);
        assert_eq!(out.rows.len(), 1);
        assert_eq!(out.rows[0].value, "Ryzen 9");
        assert_eq!(out.rows[0].meter, Some(42.0));
    }
}
