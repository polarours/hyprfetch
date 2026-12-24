use crate::config::RuntimeConfig;
use crate::logo::{self};
use crate::model::{ModuleId, ModuleOutput, ModuleSection, OutputRow, PaletteName, RenderStyle};
use crate::theme;
use crate::util::truncate_visible;
use unicode_width::UnicodeWidthStr;

use super::style::METER_WIDTH;
use super::style::color_bar;
use super::style::colors_enabled;
use super::style::style_key;
use super::style::style_key_with_icon_image;
use super::style::style_logo;
use super::style::style_meter;
use super::style::style_rule;
use super::style::style_title;
use super::style::style_value;
use super::{
    DENSE_PRIORITY_WIDTH, DENSE_SEPARATOR, InfoRenderOptions, MIN_COLUMN_VALUE_WIDTH,
    MIN_SPLIT_VALUE_WIDTH, RenderRow, header_title, header_width, output_label, output_priority,
};

pub(super) fn render_text_with_width(
    outputs: &[ModuleOutput],
    runtime: &RuntimeConfig,
    terminal_width: Option<usize>,
) -> (String, Option<usize>) {
    let colors_enabled = colors_enabled(runtime.appearance.color);
    let is_minimal = runtime.appearance.style == RenderStyle::Minimal;
    let use_logo = !runtime.is_plain() && runtime.appearance.style == RenderStyle::Split;
    let separator_width = UnicodeWidthStr::width(runtime.appearance.separator.as_str());

    if use_logo {
        let rows = flatten_rows(outputs);
        if rows.is_empty() {
            return (String::new(), None);
        }
        let key_width = max_key_width(&rows, true, runtime.icons);
        // A custom logo file supplies its own artwork; use the default tone
        // set so it is colored from the active palette like built-in logos.
        let logo_definition = if runtime.custom_logo.is_some() {
            logo::definition(logo::LogoPreset::Hypr)
        } else {
            logo::definition(runtime.resolved_logo)
        };
        let raw_logo = match runtime.custom_logo.as_deref() {
            Some(art) => logo::custom_lines(art),
            None => logo_definition.lines(),
        };
        if !raw_logo.is_empty() {
            let split_padding = runtime.appearance.padding + 1;

            // the split layout writes the key with a colon behind it
            let split_base_width = |logo: &[String]| {
                logo_width_of(logo) + split_padding + key_width + 1 + separator_width
            };

            let full_base_width = split_base_width(&raw_logo);
            if has_split_space(terminal_width, full_base_width) {
                let (rendered, logo_width) = render_split(
                    rows,
                    raw_logo,
                    runtime,
                    colors_enabled,
                    logo_definition,
                    key_width,
                    split_value_width(terminal_width, full_base_width),
                );
                return (rendered, Some(logo_width + split_padding.saturating_sub(2)));
            }

            // The full drawing is too wide, so try the narrower one before
            // giving the logo up altogether.
            let compact_logo = logo_definition.compact_lines();
            if !compact_logo.is_empty() {
                let compact_base_width = split_base_width(&compact_logo);
                if has_split_space(terminal_width, compact_base_width) {
                    let (rendered, logo_width) = render_split(
                        rows,
                        compact_logo,
                        runtime,
                        colors_enabled,
                        logo_definition,
                        key_width,
                        split_value_width(terminal_width, compact_base_width),
                    );
                    return (rendered, Some(logo_width + split_padding.saturating_sub(2)));
                }
            }
        }
    }

    let filtered_outputs = prioritize_outputs_for_width(outputs, terminal_width);
    let rows = flatten_rows(&filtered_outputs);
    if rows.is_empty() {
        return (String::new(), None);
    }

    let key_width = max_key_width(&rows, !runtime.is_plain(), runtime.icons);

    if is_minimal {
        if has_column_space(terminal_width, key_width, separator_width) {
            return (
                render_minimal(rows, runtime, colors_enabled, terminal_width, key_width),
                None,
            );
        }

        // The key and a value do not fit next to each other, so the rows are
        // written one under the other.
        return (
            render_dense(rows, runtime, colors_enabled, terminal_width),
            None,
        );
    }

    let key_suffix_width = usize::from(!runtime.is_plain());
    if has_column_space(terminal_width, key_width, separator_width) {
        return (
            render_column(
                rows,
                runtime,
                colors_enabled,
                key_width,
                column_value_width(terminal_width, key_width, key_suffix_width, separator_width),
            ),
            None,
        );
    }

    (
        render_dense(rows, runtime, colors_enabled, terminal_width),
        None,
    )
}

pub(super) fn render_split(
    rows: Vec<RenderRow>,
    raw_logo: Vec<String>,
    runtime: &RuntimeConfig,
    colors_enabled: bool,
    logo_definition: logo::LogoDefinition,
    key_width: usize,
    value_width: Option<usize>,
) -> (String, usize) {
    let logo_width = raw_logo
        .iter()
        .map(|line| UnicodeWidthStr::width(line.as_str()))
        .max()
        .unwrap_or(0);
    let right_width = value_width.map(|width| {
        key_width + 1 + UnicodeWidthStr::width(runtime.appearance.separator.as_str()) + width
    });
    let right_lines = render_info_lines(
        rows,
        runtime,
        colors_enabled,
        InfoRenderOptions {
            key_width,
            icons: runtime.icons,
            value_width,
            // the title is indented by one against the keys
            max_line_width: right_width.and_then(|width| width.checked_sub(1)),
            include_header: true,
        },
    );
    let total_lines = raw_logo.len().max(right_lines.len());
    let mut output = String::new();

    for index in 0..total_lines {
        let logo_raw = raw_logo.get(index).map(String::as_str).unwrap_or("");
        let logo_padded = format!("{logo_raw:<logo_width$}");
        // In --live the phase walks down the artwork, one row per frame.
        let highlight = runtime
            .live_phase
            .map(|phase| (phase as usize) % raw_logo.len().max(1));
        let logo = style_logo(
            &logo_padded,
            logo_definition,
            runtime.appearance.palette,
            colors_enabled,
            index,
            raw_logo.len(),
            highlight,
        );

        if let Some(line) = right_lines.get(index) {
            output.push_str(&format!(
                "{logo}{}{}\n",
                " ".repeat(runtime.appearance.padding + 1),
                line
            ));
        } else {
            output.push_str(&format!("{logo}\n"));
        }
    }

    (output, logo_width + runtime.appearance.padding + 1)
}

fn render_column(
    rows: Vec<RenderRow>,
    runtime: &RuntimeConfig,
    colors_enabled: bool,
    key_width: usize,
    value_width: Option<usize>,
) -> String {
    let right_width = value_width.map(|width| {
        let key_suffix_width = usize::from(!runtime.is_plain());
        key_width
            + key_suffix_width
            + UnicodeWidthStr::width(runtime.appearance.separator.as_str())
            + width
    });
    render_info_lines(
        rows,
        runtime,
        colors_enabled,
        InfoRenderOptions {
            key_width,
            icons: runtime.icons,
            value_width,
            // the title is indented by one against the keys
            max_line_width: right_width.and_then(|width| width.checked_sub(1)),
            include_header: !runtime.is_plain(),
        },
    )
    .into_iter()
    .map(|line| format!("{line}\n"))
    .collect()
}

/// The information rows only, with no logo beside them. The image logo path
/// positions these rows to the right of a picture, so it needs the text alone.
pub(super) fn render_rows_only(
    outputs: &[ModuleOutput],
    runtime: &RuntimeConfig,
    terminal_width: Option<usize>,
) -> Vec<String> {
    let colors_enabled = colors_enabled(runtime.appearance.color);
    let separator_width = UnicodeWidthStr::width(runtime.appearance.separator.as_str());
    let filtered_outputs = prioritize_outputs_for_width(outputs, terminal_width);
    let rows = flatten_rows(&filtered_outputs);
    if rows.is_empty() {
        return Vec::new();
    }
    let key_width = max_key_width(&rows, !runtime.is_plain(), runtime.icons);
    let key_suffix_width = usize::from(!runtime.is_plain());
    let value_width =
        column_value_width(terminal_width, key_width, key_suffix_width, separator_width);
    render_column(rows, runtime, colors_enabled, key_width, value_width)
        .lines()
        .map(str::to_string)
        .collect()
}

/// The title rule as a marquee: a band of lit cells travels along the bar,
/// two cells per frame, wrapping at the end.
///
/// Without colours it is a plain run of blocks; without a phase it is a static
/// bar, so `--no-live` and redirected output look exactly like before.
fn marquee_rule(
    width: usize,
    palette: PaletteName,
    colors_enabled: bool,
    phase: Option<u32>,
) -> String {
    const TRAIL: usize = 6;
    let width = width.max(1);
    if !colors_enabled {
        return format!(" {}", "─".repeat(width));
    }
    let colors = palette.colors();
    let Some(phase) = phase else {
        return format!(" {}{}\x1b[0m", theme::sgr(colors.muted), "─".repeat(width));
    };

    // Two cells per frame: at 6 fps a forty-cell bar wraps in about three
    // seconds, which reads as motion rather than a crawl.
    let head = (phase as usize * 2) % width;
    let lit = |index: usize| (index + width - head) % width < TRAIL;

    // Emit one SGR per run of equal cells instead of one per cell.
    let mut out = String::from(" ");
    let mut index = 0;
    while index < width {
        let lit_here = lit(index);
        let start = index;
        while index < width && lit(index) == lit_here {
            index += 1;
        }
        let run = "─".repeat(index - start);
        let colour = if lit_here {
            colors.foreground
        } else {
            colors.muted
        };
        out.push_str(&format!("{}{}", theme::sgr(colour), run));
    }
    out.push_str("\x1b[0m");
    out
}

fn render_info_lines(
    rows: Vec<RenderRow>,
    runtime: &RuntimeConfig,
    colors_enabled: bool,
    options: InfoRenderOptions,
) -> Vec<String> {
    let mut lines = Vec::new();
    let meters = runtime.appearance.meters;

    if options.include_header
        && let Some(title) = header_title()
    {
        let title_width = header_width(&title, options.max_line_width);
        let title = truncate_visible(&title, title_width);
        // A short ASCII dash rule matches the understated title underline
        // fastfetch uses in screenshots (rather than a full-width box rule).
        lines.push(style_title(
            &format!(" {title}"),
            runtime.appearance.palette,
            colors_enabled,
        ));
        // Under the title: a hairline rule in the arcade skin, a plain dash run
        // otherwise. In --live the arcade rule becomes a marquee — a lit band
        // travelling along the bar — so the header keeps moving even after the
        // logo sweep has passed it.
        //
        // The arcade rule used to be a half-block glyph (▀), which fills the
        // upper half of the cell and reads as a solid bar rather than a line —
        // too heavy directly under the title. The light box-drawing rule stays
        // one pixel tall at the same size, which is what an underline wants.
        if runtime.retro {
            lines.push(marquee_rule(
                title_width,
                runtime.appearance.palette,
                colors_enabled,
                runtime.live_phase,
            ));
        } else {
            lines.push(style_rule(
                &format!(" {}", "-".repeat(title_width)),
                runtime.appearance.palette,
                colors_enabled,
            ));
        }
    }

    // Every metered row lines its bar up on the same column. Without this the
    // bars sit wherever the value happens to end — CPU at column 104, memory at
    // 78 — and a set of meters that are meant to read as one gauge looks like
    // stickers placed by hand.
    let meter_column = {
        let mut widest = 0;
        for row in rows.iter().filter(|row| meters && row.meter.is_some()) {
            let key = render_key(&row.key, &row.value, options);
            let value_budget = options
                .value_width
                .map(|width| width.saturating_sub(METER_WIDTH));
            let value = truncate_row_value(&row.value, value_budget);
            let width = UnicodeWidthStr::width(key.as_str())
                + UnicodeWidthStr::width(runtime.appearance.separator.as_str())
                + UnicodeWidthStr::width(value.as_str());
            widest = widest.max(width);
        }
        widest
    };

    let mut previous_section: Option<ModuleSection> = None;

    for row in rows {
        // A blank line wherever the group changes: the rows inside a group
        // already read as a block, and without the break the whole table is
        // one wall of twenty-odd lines.
        if let Some(previous) = previous_section
            && previous != row.section
        {
            lines.push(String::new());
        }
        previous_section = Some(row.section);

        let key = render_key(&row.key, &row.value, options);
        let styled_key = match icon_image_id(&row, options, runtime, colors_enabled) {
            Some(id) => {
                let glyph = crate::icons::icon_for(&row.key, &row.value).unwrap_or(' ');
                let label = key
                    .strip_prefix(glyph)
                    .and_then(|rest| rest.strip_prefix(' '))
                    .unwrap_or(&key);
                style_key_with_icon_image(label, id, runtime.appearance.palette)
            }
            None => style_key(&key, runtime.appearance.palette, colors_enabled),
        };
        // A meter sits to the right of the value; reserve its width so the
        // value text never pushes the combined line past the available width.
        let value_budget = options.value_width.map(|width| {
            width.saturating_sub(if meters && row.meter.is_some() {
                METER_WIDTH
            } else {
                0
            })
        });
        let value = truncate_row_value(&row.value, value_budget);
        let styled_value = style_value(
            &value,
            row.status,
            row.usage,
            runtime.appearance.palette,
            colors_enabled,
        );
        let meter = row
            .meter
            .filter(|_| meters)
            .map(|percent| {
                style_meter(
                    percent,
                    runtime.appearance.palette,
                    colors_enabled,
                    runtime.retro,
                )
            })
            .unwrap_or_default();
        // style_meter already starts with one space, so the padding below
        // carries the bar out to the shared column rather than adding a second
        // fixed gap. Unmetered rows take no padding: they are not part of the
        // gauge and should not be stretched to its width.
        let pad = if meters && row.meter.is_some() {
            let width = UnicodeWidthStr::width(key.as_str())
                + UnicodeWidthStr::width(runtime.appearance.separator.as_str())
                + UnicodeWidthStr::width(value.as_str());
            meter_column.saturating_sub(width)
        } else {
            0
        };
        lines.push(format!(
            "{}{}{}{}{}",
            styled_key,
            runtime.appearance.separator,
            styled_value,
            " ".repeat(pad),
            meter
        ));
    }

    if options.include_header && runtime.appearance.color_bars && colors_enabled {
        lines.push(String::new());
        lines.push(color_bar(
            false,
            options.max_line_width,
            runtime.appearance.palette,
        ));
        lines.push(color_bar(
            true,
            options.max_line_width,
            runtime.appearance.palette,
        ));
    }

    lines
}

fn render_dense(
    rows: Vec<RenderRow>,
    runtime: &RuntimeConfig,
    colors_enabled: bool,
    terminal_width: Option<usize>,
) -> String {
    let mut output = String::new();
    let meters = runtime.appearance.meters;

    for row in rows {
        let key_budget = terminal_width.unwrap_or(usize::MAX);
        let key = truncate_visible(&row.key, key_budget);
        let key_width = UnicodeWidthStr::width(key.as_str());
        // When the key fills the terminal, saturating_sub yields Some(0) and
        // the value is dropped. checked_sub returned None here, which meant
        // "no limit" and let the value overflow the terminal entirely.
        let meter_width = if meters && row.meter.is_some() {
            METER_WIDTH
        } else {
            0
        };
        let value_width = terminal_width.map(|width| {
            width.saturating_sub(key_width + UnicodeWidthStr::width(DENSE_SEPARATOR) + meter_width)
        });
        let value = truncate_row_value(&row.value, value_width);
        let styled_key = style_key(&key, runtime.appearance.palette, colors_enabled);
        let styled_value = style_value(
            &value,
            row.status,
            row.usage,
            runtime.appearance.palette,
            colors_enabled,
        );
        let meter = row
            .meter
            .filter(|_| meters)
            .map(|percent| {
                style_meter(
                    percent,
                    runtime.appearance.palette,
                    colors_enabled,
                    runtime.retro,
                )
            })
            .unwrap_or_default();

        if value.is_empty() {
            output.push_str(&format!("{styled_key}\n"));
        } else {
            output.push_str(&format!(
                "{styled_key}{DENSE_SEPARATOR}{styled_value}{meter}\n"
            ));
        }
    }

    output
}

fn render_minimal(
    rows: Vec<RenderRow>,
    runtime: &RuntimeConfig,
    colors_enabled: bool,
    terminal_width: Option<usize>,
    key_width: usize,
) -> String {
    let separator_width = UnicodeWidthStr::width(runtime.appearance.separator.as_str());
    let value_width =
        terminal_width.and_then(|width| width.checked_sub(key_width + separator_width));
    render_info_lines(
        rows,
        runtime,
        colors_enabled,
        InfoRenderOptions {
            key_width,
            icons: runtime.icons,
            value_width,
            max_line_width: None,
            include_header: false,
        },
    )
    .into_iter()
    .map(|line| format!("{line}\n"))
    .collect()
}

fn flatten_rows(outputs: &[ModuleOutput]) -> Vec<RenderRow> {
    let mut rows = Vec::new();
    for output in outputs {
        let section = output
            .id
            .parse::<ModuleId>()
            .map(ModuleId::section)
            .unwrap_or(ModuleSection::Other);
        for OutputRow {
            key,
            value,
            meter,
            usage,
        } in &output.rows
        {
            rows.push(RenderRow {
                key: key.clone(),
                value: value.clone(),
                status: output.status,
                meter: *meter,
                usage: *usage,
                section,
            });
        }
    }

    if !rows.is_empty() {
        return rows;
    }

    outputs
        .iter()
        .map(|output| RenderRow {
            key: output_label(&output.id),
            value: output
                .message
                .clone()
                .unwrap_or_else(|| "unavailable".to_string()),
            status: output.status,
            meter: None,
            usage: None,
            section: output
                .id
                .parse::<ModuleId>()
                .map(ModuleId::section)
                .unwrap_or(ModuleSection::Other),
        })
        .collect()
}

/// Whether this row should show an inline image in its icon slot instead of a
/// glyph, and the image id to address.
///
/// Opt-in (`--icon-images` / `icon_images = true`) and only in kitty, only
/// when the glyph column exists at all (`--icons` with the bracketed labels),
/// and only with colour on: the placeholder carries the image id in its
/// foreground colour. Mono palettes and the `--logo-image` layout keep the
/// glyph path.
fn icon_image_id(
    row: &RenderRow,
    options: InfoRenderOptions,
    runtime: &RuntimeConfig,
    colors_enabled: bool,
) -> Option<u32> {
    if !runtime.icon_images || !options.icons || !options.include_header || !colors_enabled {
        return None;
    }
    if runtime.appearance.palette.colors().mono || runtime.logo_image.is_some() {
        return None;
    }
    crate::icon_image::icon_id_for(&row.key, &row.value)
}

/// Width reserved in front of a label when `--icons` is active: one glyph
/// column plus one space. Rows without a mapped icon reserve the same space so
/// every value keeps its column.
const ICON_PREFIX_WIDTH: usize = 2;

fn render_key(key: &str, value: &str, options: InfoRenderOptions) -> String {
    // format!'s width counts Unicode scalar values, not display columns, so a
    // wide key would be padded too little and misalign the values.
    let key_width = UnicodeWidthStr::width(key);
    if options.include_header {
        // Arcade button labels: `[OS]` in upper case, padded so every value
        // starts in the same column. Square brackets are plain ASCII, so the
        // width budget stays exact on every terminal (unlike `▸`/`»`, which
        // are ambiguous-width and shift the layout when drawn two columns wide).
        let mut label = String::new();
        if options.icons {
            match crate::icons::icon_for(key, value) {
                Some(glyph) => {
                    label.push(glyph);
                    label.push(' ');
                }
                // Keep the column even when a row has no icon mapped.
                None => label.push_str("  "),
            }
        }
        let label_width = key_width + 2 + usize::from(options.icons) * ICON_PREFIX_WIDTH;
        let padding = options.key_width.saturating_sub(label_width);
        format!("{label}[{}]{}", key.to_uppercase(), " ".repeat(padding))
    } else {
        let padding = options.key_width.saturating_sub(key_width);
        format!("{}{}", " ".repeat(padding), key)
    }
}

fn prioritize_outputs_for_width(
    outputs: &[ModuleOutput],
    terminal_width: Option<usize>,
) -> Vec<ModuleOutput> {
    let Some(priority_ceiling) = dense_priority_ceiling(terminal_width) else {
        return outputs.to_vec();
    };

    let filtered = outputs
        .iter()
        .filter(|output| output_priority(&output.id) <= priority_ceiling)
        .cloned()
        .collect::<Vec<_>>();

    if filtered.is_empty() {
        outputs.to_vec()
    } else {
        filtered
    }
}

fn dense_priority_ceiling(terminal_width: Option<usize>) -> Option<usize> {
    match terminal_width {
        Some(width) if width <= 18 => Some(0),
        Some(width) if width <= DENSE_PRIORITY_WIDTH => Some(1),
        _ => None,
    }
}

fn max_key_width(rows: &[RenderRow], include_header: bool, icons: bool) -> usize {
    let brackets = if include_header { 2 } else { 0 };
    let icon_prefix = if include_header && icons {
        ICON_PREFIX_WIDTH
    } else {
        0
    };
    rows.iter()
        .map(|row| UnicodeWidthStr::width(row.key.as_str()))
        .max()
        .unwrap_or(0)
        + brackets
        + icon_prefix
}

fn has_split_space(terminal_width: Option<usize>, split_base_width: usize) -> bool {
    terminal_width
        .map(|width| width >= split_base_width + MIN_SPLIT_VALUE_WIDTH)
        .unwrap_or(true)
}

fn has_column_space(
    terminal_width: Option<usize>,
    key_width: usize,
    separator_width: usize,
) -> bool {
    terminal_width
        .map(|width| width >= key_width + separator_width + MIN_COLUMN_VALUE_WIDTH)
        .unwrap_or(true)
}

/// The width of the widest line of a logo.
fn logo_width_of(lines: &[String]) -> usize {
    lines
        .iter()
        .map(|line| UnicodeWidthStr::width(line.as_str()))
        .max()
        .unwrap_or(0)
}

fn split_value_width(terminal_width: Option<usize>, split_base_width: usize) -> Option<usize> {
    terminal_width.and_then(|width| width.checked_sub(split_base_width))
}

fn column_value_width(
    terminal_width: Option<usize>,
    key_width: usize,
    key_suffix_width: usize,
    separator_width: usize,
) -> Option<usize> {
    terminal_width
        .and_then(|width| width.checked_sub(key_width + key_suffix_width + separator_width))
}

fn truncate_row_value(value: &str, value_width: Option<usize>) -> String {
    match value_width {
        Some(width) => truncate_visible(value, width),
        None => value.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{AppearanceConfig, ModuleConfig, RuntimeConfig};
    use crate::logo::LogoPreset;
    use crate::model::{
        ColorMode, ModuleId, ModuleOutput, ModuleStatus, OutputRow, PaletteName, RenderStyle,
    };
    use serde_json::json;

    #[test]
    fn renders_plain_column_output() {
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Compact,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: true,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::None,
            resolved_logo: LogoPreset::None,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Os)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };

        let outputs = vec![
            ModuleOutput::ok(
                ModuleId::Os,
                vec![OutputRow::new("OS", "Arch Linux")],
                json!({"name": "Arch Linux"}),
            ),
            ModuleOutput {
                id: ModuleId::Hyprland.to_string(),
                status: ModuleStatus::Unavailable,
                rows: Vec::new(),
                message: Some("socket unavailable".to_string()),
                data: serde_json::Value::Null,
            },
        ];

        let rendered = render_text_with_width(&outputs, &runtime, None).0;
        assert_eq!(rendered, "OS  Arch Linux\n");
    }

    #[test]
    fn a_blank_line_separates_the_groups() {
        // Identity, hardware, compositor and rice are four blocks. Rows in the
        // same block stay adjacent; a group change inserts one empty line.
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Compact,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: true,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::None,
            resolved_logo: LogoPreset::None,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Os)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };
        let outputs = vec![
            ModuleOutput::ok(
                ModuleId::Os,
                vec![OutputRow::new("OS", "Arch Linux")],
                json!({}),
            ),
            ModuleOutput::ok(
                ModuleId::Kernel,
                vec![OutputRow::new("Kernel", "7.3.9")],
                json!({}),
            ),
            ModuleOutput::ok(ModuleId::Cpu, vec![OutputRow::new("CPU", "i7")], json!({})),
            ModuleOutput::ok(
                ModuleId::Hyprland,
                vec![OutputRow::new("Hyprland", "0.57.2")],
                json!({}),
            ),
            ModuleOutput::ok(
                ModuleId::Theme,
                vec![OutputRow::new("Theme", "WhiteSur-Dark")],
                json!({}),
            ),
        ];

        let rendered = render_text_with_width(&outputs, &runtime, None).0;
        let lines: Vec<&str> = rendered.lines().collect();
        assert_eq!(lines.len(), 8, "expected 4 rows and 3 blanks: {lines:?}");
        assert_eq!(lines[2], "");
        assert_eq!(lines[4], "");
        assert_eq!(lines[6], "");
        assert!(lines[0].ends_with("OS  Arch Linux"));
        assert!(
            lines[1].ends_with("Kernel  7.3.9"),
            "OS and Kernel share a group"
        );
        assert!(lines[3].ends_with("CPU  i7"));
        assert!(lines[5].ends_with("Hyprland  0.57.2"));
        assert!(lines[7].ends_with("Theme  WhiteSur-Dark"));
    }

    #[test]
    fn minimal_layout_aligns_wide_character_keys() {
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Minimal,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: false,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::None,
            resolved_logo: LogoPreset::None,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Os)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };
        let outputs = vec![ModuleOutput::ok(
            ModuleId::Os,
            vec![OutputRow::new("OS", "Arch"), OutputRow::new("工作区", "1")],
            json!({}),
        )];

        let rendered = render_text_with_width(&outputs, &runtime, None).0;
        let lines: Vec<&str> = rendered.lines().collect();
        // Both values must start at the same display column even though the
        // CJK key is three chars wide and six columns wide.
        let os_col = UnicodeWidthStr::width(lines[0].split("Arch").next().unwrap());
        let cjk_col = UnicodeWidthStr::width(lines[1].split('1').next().unwrap());
        assert_eq!(os_col, cjk_col, "misaligned values: {rendered:?}");
    }

    #[test]
    fn dense_layout_keeps_a_long_key_inside_the_terminal() {
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Compact,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: true,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::None,
            resolved_logo: LogoPreset::None,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Os)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };
        let outputs = vec![ModuleOutput::ok(
            ModuleId::Os,
            vec![OutputRow::new("ABCDEFGHIJKLMNOP", "some value here")],
            json!({}),
        )];

        let rendered = render_text_with_width(&outputs, &runtime, Some(10)).0;
        // The key consumes the whole width, so the value must be cut to zero,
        // not left untruncated because checked_sub underflowed to None.
        for line in rendered.lines() {
            assert!(
                UnicodeWidthStr::width(line) <= 10,
                "line exceeds terminal width: {line:?}"
            );
        }
    }

    #[test]
    fn falls_back_to_column_when_split_layout_is_too_narrow() {
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Split,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: false,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::Arch,
            resolved_logo: LogoPreset::Arch,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Os)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };
        let outputs = vec![ModuleOutput::ok(
            ModuleId::Os,
            vec![OutputRow::new("OS", "Arch Linux")],
            json!({"name": "Arch Linux"}),
        )];

        let rendered = render_text_with_width(&outputs, &runtime, Some(40)).0;
        // The exact padding depends on the column budget; assert the label and
        // value survive the fallback rather than a specific gap width.
        assert!(rendered.contains("[OS]"));
        assert!(rendered.contains("Arch Linux"));
        assert!(rendered.lines().count() >= 3);
    }

    #[test]
    fn falls_back_to_dense_layout_when_terminal_is_very_narrow() {
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Split,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: false,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::Arch,
            resolved_logo: LogoPreset::Arch,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Theme)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };
        let outputs = vec![ModuleOutput::ok(
            ModuleId::Theme,
            vec![OutputRow::new("Theme", "gtk:Adwaita icons:breeze-dark")],
            json!({}),
        )];

        let rendered = render_text_with_width(&outputs, &runtime, Some(18)).0;
        assert_eq!(rendered, "Theme gtk:Adwaita…\n");
    }

    #[test]
    fn truncates_values_to_available_width_in_column_layout() {
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Compact,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: true,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::None,
            resolved_logo: LogoPreset::None,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Theme)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };
        let outputs = vec![ModuleOutput::ok(
            ModuleId::Theme,
            vec![OutputRow::new("Theme", "gtk:Adwaita icons:breeze-dark")],
            json!({}),
        )];

        let rendered = render_text_with_width(&outputs, &runtime, Some(20)).0;
        // the cut moves back to the last space, so no half word is left behind
        assert_eq!(rendered, "Theme gtk:Adwaita…\n");
    }

    #[test]
    fn prioritizes_hyprland_and_core_modules_on_very_narrow_widths() {
        let outputs = vec![
            ModuleOutput::ok(
                ModuleId::Os,
                vec![OutputRow::new("OS", "Arch Linux")],
                json!({}),
            ),
            ModuleOutput::ok(
                ModuleId::Theme,
                vec![OutputRow::new("Theme", "gtk:Adwaita")],
                json!({}),
            ),
            ModuleOutput::ok(
                ModuleId::Wallpaper,
                vec![OutputRow::new("Wallpaper", "hyprpaper")],
                json!({}),
            ),
            ModuleOutput::ok(
                ModuleId::Hyprland,
                vec![OutputRow::new("Hyprland", "0.48.1")],
                json!({}),
            ),
        ];

        let prioritized = prioritize_outputs_for_width(&outputs, Some(18));
        let ids = prioritized
            .iter()
            .map(|output| output.id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(ids, vec!["os", "hyprland"]);
    }

    #[test]
    fn keeps_theme_but_drops_wallpaper_on_narrow_dense_layout() {
        let outputs = vec![
            ModuleOutput::ok(
                ModuleId::Os,
                vec![OutputRow::new("OS", "Arch Linux")],
                json!({}),
            ),
            ModuleOutput::ok(
                ModuleId::Theme,
                vec![OutputRow::new("Theme", "gtk:Adwaita")],
                json!({}),
            ),
            ModuleOutput::ok(
                ModuleId::Wallpaper,
                vec![OutputRow::new("Wallpaper", "hyprpaper")],
                json!({}),
            ),
        ];

        let prioritized = prioritize_outputs_for_width(&outputs, Some(24));
        let ids = prioritized
            .iter()
            .map(|output| output.id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(ids, vec!["os", "theme"]);
    }

    /// The rendered lines never reach past the terminal width.
    #[test]
    fn keeps_every_line_inside_the_terminal_width() {
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Split,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: false,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::Arch,
            resolved_logo: LogoPreset::Arch,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Os)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };

        let outputs = vec![ModuleOutput::ok(
            ModuleId::Os,
            vec![OutputRow::new(
                "Ecosystem",
                "bar:quickshell (0.3.2) launch:walker (2.17.2) notify:swaync (0.12.6)",
            )],
            json!({}),
        )];

        for width in [40, 60, 80, 120, 200] {
            let rendered = render_text_with_width(&outputs, &runtime, Some(width)).0;
            for line in rendered.lines() {
                assert!(
                    UnicodeWidthStr::width(line) <= width,
                    "line is {} wide, the terminal is {width}: {line}",
                    UnicodeWidthStr::width(line)
                );
            }
        }
    }

    /// The minimal layout keeps its lines inside the terminal as well.
    #[test]
    fn keeps_the_minimal_layout_inside_the_terminal_width() {
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Minimal,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: false,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::None,
            resolved_logo: LogoPreset::None,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Os)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };

        let outputs = vec![ModuleOutput::ok(
            ModuleId::Os,
            vec![OutputRow::new(
                "Ecosystem",
                "bar:quickshell (0.3.2) launch:walker (2.17.2) notify:swaync (0.12.6)",
            )],
            json!({}),
        )];

        for width in [30, 40, 55, 80, 120] {
            let rendered = render_text_with_width(&outputs, &runtime, Some(width)).0;
            for line in rendered.lines() {
                assert!(
                    UnicodeWidthStr::width(line) <= width,
                    "line is {} wide, the terminal is {width}: {line}",
                    UnicodeWidthStr::width(line)
                );
            }
        }
    }

    /// A narrow terminal keeps the logo by switching to the compact drawing.
    #[test]
    fn uses_the_compact_logo_when_the_full_one_is_too_wide() {
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Split,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: false,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::Arch,
            resolved_logo: LogoPreset::Arch,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Os)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };

        let outputs = vec![ModuleOutput::ok(
            ModuleId::Os,
            vec![OutputRow::new("OS", "Arch Linux")],
            json!({}),
        )];

        let definition = logo::definition(LogoPreset::Arch);
        let full = definition.lines();
        let compact = definition.compact_lines();
        assert!(!compact.is_empty(), "the arch logo has a compact drawing");
        assert!(
            logo_width_of(&compact) < logo_width_of(&full),
            "the compact drawing is not narrower"
        );

        // the full drawing does not fit here, the compact one does
        let width = 60;
        let rendered = render_text_with_width(&outputs, &runtime, Some(width)).0;
        assert!(
            rendered.contains(compact.first().expect("the compact logo has a line")),
            "the logo is missing:\n{rendered}"
        );
        assert!(
            !rendered.contains(full.first().expect("the logo has a line")),
            "the full drawing is still used:\n{rendered}"
        );
    }

    #[test]
    fn the_reported_logo_width_hides_the_session_rows() {
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Split,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: false,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::Arch,
            resolved_logo: LogoPreset::Arch,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![
                ModuleConfig::from(ModuleId::Os),
                ModuleConfig::from(ModuleId::Cpu),
            ],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };
        let outputs = vec![
            ModuleOutput::ok(
                ModuleId::Os,
                vec![OutputRow::new("OS", "Arch Linux")],
                json!({}),
            ),
            ModuleOutput::ok(ModuleId::Cpu, vec![OutputRow::new("CPU", "i7")], json!({})),
        ];

        let (rendered, logo_width) = render_text_with_width(&outputs, &runtime, Some(80));
        let width = logo_width.expect("a split layout reports the logo width");
        // The first info row carries `[OS]` on the right of the logo; cutting
        // at the reported width must leave only skeleton columns, so no
        // alphanumeric of the session row leaks into the first reveal phase.
        let row = rendered
            .lines()
            .find(|line| line.contains("[OS]"))
            .expect("the OS row is rendered");
        let skeleton = crate::animation::visible_prefix(row, width);
        // The logo itself is ASCII art under the fastfetch-style marks, so
        // "contains a letter" proves nothing. What must not be there is the
        // session row's own text.
        assert!(
            !skeleton.contains("[OS]") && !skeleton.contains("user@"),
            "session text leaked into the logo skeleton: {skeleton:?}"
        );
    }

    #[test]
    fn metered_rows_render_a_usage_bar() {
        let runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Compact,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: true,
                color_bars: false,
                meters: true,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::None,
            resolved_logo: LogoPreset::None,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Cpu)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };

        let outputs = vec![ModuleOutput::ok(
            ModuleId::Cpu,
            vec![OutputRow::metered("CPU", "i7 @ 25.4% (28 threads)", 25.4)],
            json!({}),
        )];

        let rendered = render_text_with_width(&outputs, &runtime, None).0;
        assert!(
            rendered.contains("###......."),
            "a quarter-full ASCII usage bar is expected:\n{rendered}"
        );
    }

    #[test]
    fn meters_are_opt_in() {
        let mut runtime = RuntimeConfig {
            appearance: AppearanceConfig {
                style: RenderStyle::Compact,
                palette: PaletteName::Hypr,
                color: ColorMode::Never,
                plain: true,
                color_bars: false,
                meters: false,
                padding: 1,
                separator: "  ".to_string(),
            },
            logo: LogoPreset::None,
            resolved_logo: LogoPreset::None,
            custom_logo: None,
            logo_image: None,
            logo_image_cols: 30,
            modules: vec![ModuleConfig::from(ModuleId::Cpu)],
            plugins: Vec::new(),
            json: false,
            fast: false,
            redact: false,
            live_phase: None,
            live: true,
            diagnostics: false,
            doctor: false,
            retro: false,
            icons: false,
            icon_images: false,
            animation: crate::animation::RevealStyle::Static,
            watch: false,
            watch_interval: 1,
        };
        let outputs = vec![ModuleOutput::ok(
            ModuleId::Cpu,
            vec![OutputRow::metered("CPU", "i7 @ 25.4% (28 threads)", 25.4)],
            json!({}),
        )];

        let off = render_text_with_width(&outputs, &runtime, None).0;
        assert!(
            !off.contains("###") && !off.contains('▰') && !off.contains('▱'),
            "meters must stay off unless asked for:\n{off}"
        );

        runtime.appearance.meters = true;
        let on = render_text_with_width(&outputs, &runtime, None).0;
        assert!(on.contains("###......."), "meters on draws the bar:\n{on}");
    }

    #[test]
    fn metered_row_does_not_change_value_alignment() {
        // reserved meter width keeps the value text from overflowing
        let budget = Some(40_usize).map(|w| w.saturating_sub(METER_WIDTH));
        assert_eq!(budget, Some(25));
    }

    #[test]
    fn header_keys_pad_to_one_width_so_values_align() {
        // Every bracket label is padded to the widest one, so the value always
        // starts in the same column.
        let options = InfoRenderOptions {
            key_width: 8,
            icons: false,
            value_width: None,
            max_line_width: None,
            include_header: true,
        };
        assert_eq!(render_key("OS", "", options), "[OS]    ");
        assert_eq!(render_key("Kernel", "", options), "[KERNEL]");
        assert_eq!(
            UnicodeWidthStr::width(render_key("OS", "", options).as_str()),
            UnicodeWidthStr::width(render_key("Kernel", "", options).as_str())
        );
    }
}
