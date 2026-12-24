use std::env;
use std::io::{self, IsTerminal};

use crate::logo::{self, LogoTone};
use crate::model::{ColorMode, ModuleStatus, PaletteName};
use crate::theme;
use owo_colors::OwoColorize;

pub(super) fn colors_enabled(mode: ColorMode) -> bool {
    match mode {
        ColorMode::Always => true,
        ColorMode::Never => false,
        ColorMode::Auto => io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none(),
    }
}

/// Labels sit in the muted tone, all of them.
///
/// They used to be split across seven accent colours by topic, which made a
/// screenshot read as eight different codes at once: the meters already speak
/// in colour (green → gold → red for load), the values carry a second accent on
/// their figures, and the labels were a third. Dropping the labels to one muted
/// tone leaves the eye with a single bright row to read — the values — and the
/// meters as the only place colour means something.
pub(super) fn style_key(value: &str, palette: PaletteName, colors_enabled: bool) -> String {
    if !colors_enabled {
        return value.to_string();
    }
    let colors = palette.colors();
    if colors.mono {
        return value.bold().to_string();
    }
    format!("{}{}\x1b[0m", theme::sgr(colors.muted), value)
}

/// Style a label whose icon slot is an inline image instead of a glyph.
///
/// The placeholder cells set their own foreground (the image id), so the muted
/// label tone has to be restored right after them: without that `[TERMINAL]`
/// would inherit the id colour.
pub(super) fn style_key_with_icon_image(label: &str, id: u32, palette: PaletteName) -> String {
    let colors = palette.colors();
    format!(
        "{}{}{}\x1b[0m",
        crate::icon_image::placeholder_cells(id),
        theme::sgr(colors.muted),
        label
    )
}

/// Colour only the percentage inside a value — the figure the thresholds
/// speak about (a `53%`, a `91%`).
///
/// Sizes and readings stay in the value tone: "7.9 GiB / 15 GiB" is context,
/// "(51%)" is the reading. Colouring every number turned a whole row orange
/// and the warning lost its meaning — a row should have one coloured figure,
/// not three.
fn highlight_figures(value: &str, accent: &str, base: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut out = String::new();
    let mut plain = String::new();
    let flush_plain = |out: &mut String, plain: &mut String| {
        if !plain.is_empty() {
            out.push_str(&format!("{}{}\x1b[0m", base, plain));
            plain.clear();
        }
    };

    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            plain.push(chars[i]);
            i += 1;
            continue;
        }
        // Read a number, keeping any decimal point.
        let start = i;
        while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
            i += 1;
        }
        let mut end = i;
        while end > start && chars[end - 1] == '.' {
            end -= 1;
        }

        let percent = end < chars.len() && chars[end] == '%';
        if percent {
            flush_plain(&mut out, &mut plain);
            let mut figure: String = chars[start..end].iter().collect();
            // Keep the sign with the number so "53%" reads as one figure.
            figure.push('%');
            i = end + 1;
            out.push_str(&format!("{}{}\x1b[0m", accent, figure));
        } else {
            plain.extend(chars[start..i].iter());
        }
    }
    flush_plain(&mut out, &mut plain);
    out
}

/// The accent a value's figures are drawn in, chosen by the load the row
/// reports.
///
/// The thresholds match the meters (green under 60%, amber under 85%, red at
/// or above 85%) so the number and its bar agree. Only rows that pass a usage
/// figure take part: a 99% battery is healthy, and the number in a "31m uptime"
/// or a "88% health" is not a load at all.
fn usage_accent(usage: Option<f64>, colors: &crate::theme::ThemeColors) -> &str {
    match usage {
        Some(percent) if percent >= 85.0 => colors.accents[7],
        Some(percent) if percent >= 60.0 => colors.accents[1],
        Some(_) => colors.accents[2],
        None => colors.accents[0],
    }
}

pub(super) fn style_value(
    value: &str,
    status: ModuleStatus,
    usage: Option<f64>,
    palette: PaletteName,
    colors_enabled: bool,
) -> String {
    if !colors_enabled {
        return value.to_string();
    }
    let colors = palette.colors();
    if colors.mono {
        return match status {
            ModuleStatus::Ok => value.to_string(),
            _ => value.dimmed().to_string(),
        };
    }
    let color = match status {
        ModuleStatus::Unavailable => colors.muted.to_string(),
        ModuleStatus::Partial => colors.accents[1].to_string(),
        // Good values use a bright near-white tone (derived from the theme's
        // foreground) so they read like fastfetch's values in a screenshot,
        // with the actual figures picked out in the theme accent.
        ModuleStatus::Ok => {
            // value_color returns a hex string; the renderer needs SGR escapes
            // so the literal hex never leaks into the output.
            let base = theme::sgr(&theme::value_color(colors.foreground, colors.background));
            let accent = theme::sgr(usage_accent(usage, &colors));
            return highlight_figures(value, &accent, &base);
        }
    };
    format!("{}{}\x1b[0m", theme::sgr(&color), value)
}

pub(super) fn style_title(value: &str, palette: PaletteName, colors_enabled: bool) -> String {
    if !colors_enabled {
        return value.to_string();
    }
    let colors = palette.colors();
    if colors.mono {
        return value.bold().to_string();
    }
    format!("{}{}\x1b[0m", theme::sgr(colors.accents[0]), value)
}

pub(super) fn style_rule(value: &str, palette: PaletteName, colors_enabled: bool) -> String {
    if !colors_enabled {
        return value.to_string();
    }
    let colors = palette.colors();
    if colors.mono {
        return value.dimmed().to_string();
    }
    format!("{}{}\x1b[0m", theme::sgr(colors.muted), value)
}

/// Width in display columns of a usage meter bar (10 cells plus a leading space).
pub(super) const METER_WIDTH: usize = 15;
const METER_CELLS: usize = 14;

/// Render a compact usage bar: filled block glyphs colored green → gold → red
/// as usage rises, with the unfilled cells in the muted tone. fastfetch draws
/// these next to CPU/GPU/memory values; the color makes load readable at a
/// glance in a screenshot. Without colors the bar is still drawn in plain text.
pub(super) fn style_meter(
    percent: f64,
    palette: PaletteName,
    colors_enabled: bool,
    retro: bool,
) -> String {
    let percent = percent.clamp(0.0, 100.0);
    let filled = (percent / 100.0 * METER_CELLS as f64).round() as usize;
    let filled = filled.min(METER_CELLS);
    let empty = METER_CELLS - filled;

    let mut bar = String::from(" ");
    if !colors_enabled {
        if retro {
            // Same segmented cells without colour: lit versus hollow blocks
            // still carry the ratio.
            bar.push_str(&"\u{25b0}".repeat(filled));
            bar.push_str(&"\u{25b1}".repeat(empty));
        } else {
            bar.push_str(&"#".repeat(filled));
            bar.push_str(&".".repeat(empty));
        }
        return bar;
    }

    let colors = palette.colors();
    // Green under 60%, amber under 85%, red at or above 85%. This used to sit
    // behind the retro check: the arcade skin lit every cell in accents[0], so
    // a 94% swap bar looked exactly as calm as a 10% CPU bar. A meter that does
    // not change colour is decoration, not a readout.
    let fill_color = if percent < 60.0 {
        colors.accents[2]
    } else if percent < 85.0 {
        colors.accents[1]
    } else {
        colors.accents[7]
    };

    if retro {
        // Arcade LED energy cells: same threshold colours, with the spent
        // cells left dim like a segmented level meter on a coin-op.
        bar.push_str(&format!(
            "{}{}\x1b[0m{}{}\x1b[0m",
            theme::sgr(fill_color),
            "\u{25b0}".repeat(filled),
            theme::sgr(colors.muted),
            "\u{25b1}".repeat(empty)
        ));
        return bar;
    }
    bar.push_str(&format!(
        "{}{}\x1b[0m{}{}\x1b[0m",
        theme::sgr(fill_color),
        if retro { "▰" } else { "█" }.repeat(filled),
        theme::sgr(colors.muted),
        if retro { "▱" } else { "░" }.repeat(empty)
    ));
    bar
}

pub(super) fn color_bar(bright: bool, max_width: Option<usize>, palette: PaletteName) -> String {
    let colors = palette.colors();
    // The dim bar opens with the muted tone, then walks the accents; the
    // bright bar opens with the blue accent and walks the rest.
    let mut palette_colors: Vec<&str> = if bright {
        colors.accents.to_vec()
    } else {
        std::iter::once(colors.muted)
            .chain(colors.accents[..7].iter().copied())
            .collect()
    };
    if let Some(width) = max_width {
        let keep = (width / 4).min(palette_colors.len());
        palette_colors.truncate(keep);
    }

    let bar = palette_colors
        .into_iter()
        .map(|color| format!("{}███\x1b[0m", theme::sgr(color)))
        .collect::<Vec<_>>()
        .join(" ");
    format!(" {bar}")
}

pub(super) fn style_logo(
    value: &str,
    definition: logo::LogoDefinition,
    palette: PaletteName,
    colors_enabled: bool,
    line_index: usize,
    line_count: usize,
    highlight: Option<usize>,
) -> String {
    if !colors_enabled {
        return value.to_string();
    }
    if palette.colors().mono {
        return value.bold().to_string();
    }

    let tone = logo::tone_for_line(definition, palette, line_index, line_count);
    let colors = palette.colors();
    // The live sweep: one line at a time is painted in the foreground colour,
    // which reads as a highlight travelling down the artwork.
    if highlight == Some(line_index) {
        return format!("{}{}\x1b[0m", theme::sgr(colors.foreground).bold(), value);
    }
    let color = match tone {
        LogoTone::Blue => colors.accents[0],
        LogoTone::Cyan => colors.accents[4],
        LogoTone::Green => colors.accents[2],
        LogoTone::Indigo => colors.accents[3],
        LogoTone::Magenta => colors.accents[7],
        LogoTone::Red => colors.accents[6],
        LogoTone::Yellow => colors.accents[1],
        LogoTone::White => colors.foreground,
    };
    format!("{}{}\x1b[0m", theme::sgr(color), value)
}

#[cfg(test)]
mod tests {
    use unicode_width::UnicodeWidthStr;

    use super::{METER_WIDTH, color_bar, highlight_figures, style_meter};
    use crate::model::PaletteName;

    /// Visible width of a string after removing SGR escape sequences.
    fn visible_width(value: &str) -> usize {
        let mut plain = String::new();
        let mut chars = value.chars();
        while let Some(character) = chars.next() {
            if character == '\x1b' {
                for tail in chars.by_ref() {
                    if tail == 'm' {
                        break;
                    }
                }
            } else {
                plain.push(character);
            }
        }
        UnicodeWidthStr::width(plain.as_str())
    }

    #[test]
    fn color_bar_fits_the_available_width() {
        // A full bar is 32 columns. When the terminal offers less, the bar
        // must drop cells instead of overflowing the terminal.
        assert_eq!(
            visible_width(&color_bar(false, None, PaletteName::Hypr)),
            32
        );
        for budget in [4, 8, 12, 20, 31] {
            let bar = color_bar(false, Some(budget), PaletteName::Hypr);
            assert!(
                visible_width(&bar) <= budget,
                "bar {bar:?} is wider than {budget}"
            );
        }
    }

    #[test]
    fn padded_keys_keep_the_label_tone() {
        // The right-aligned minimal layout pads short keys with leading
        // spaces (" OS"); the padding must not change how the label is drawn.
        // Every key shares one tone now, so the assertion is that padding is
        // the only difference between the two strings.
        use super::style_key;
        let plain = style_key("OS", PaletteName::Hypr, true);
        let padded = style_key(" OS", PaletteName::Hypr, true);
        let color_of = |styled: &str| styled.split('m').next().unwrap_or_default().to_string();
        assert_eq!(color_of(&padded), color_of(&plain));
    }

    #[test]
    fn header_keys_with_colon_keep_the_label_tone() {
        // render_key produces "OS:" in the header layout. The colon is part of
        // the label text, not a reason to style the row differently.
        use super::style_key;
        let plain = style_key("OS", PaletteName::Hypr, true);
        let with_colon = style_key("OS:", PaletteName::Hypr, true);
        // Both are wrapped in the same tone; only the label text differs.
        let color_prefix = |styled: &str| styled.split("OS").next().unwrap().to_string();
        assert_eq!(
            color_prefix(&with_colon),
            color_prefix(&plain),
            "a trailing colon must not change the key color"
        );
    }

    #[test]
    fn meter_fill_scales_with_percent() {
        let low = style_meter(0.0, PaletteName::Hypr, true, false);
        let half = style_meter(50.0, PaletteName::Hypr, true, false);
        let full = style_meter(100.0, PaletteName::Hypr, true, false);
        assert_eq!(low.matches('█').count(), 0);
        assert_eq!(half.matches('█').count(), 7);
        assert_eq!(full.matches('█').count(), 14);
        assert_eq!(full.matches('░').count(), 0);
    }

    #[test]
    fn meter_uses_green_gold_red_by_threshold() {
        let green = style_meter(30.0, PaletteName::Hypr, true, false);
        let gold = style_meter(70.0, PaletteName::Hypr, true, false);
        let red = style_meter(95.0, PaletteName::Hypr, true, false);
        // hypr accents: green index 2, gold index 1, red/pink index 7.
        let sgr = |color: &str| {
            let hex = color.trim_start_matches('#');
            let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
            format!("\x1b[38;2;{};{};{}m", channel(0), channel(2), channel(4))
        };
        assert!(green.contains(&sgr("#9ece6a")));
        assert!(gold.contains(&sgr("#e0af68")));
        assert!(red.contains(&sgr("#f7768e")));
    }

    #[test]
    fn meter_plain_mode_and_width() {
        let plain = style_meter(50.0, PaletteName::Hypr, false, false);
        assert_eq!(plain, " #######.......", "plain meter uses ASCII glyphs");
        let colored = style_meter(50.0, PaletteName::Hypr, true, false);
        assert_eq!(
            visible_width(&colored),
            METER_WIDTH,
            "meter must reserve a fixed display width"
        );
    }

    #[test]
    fn color_bar_uses_the_selected_theme() {
        let hypr = color_bar(true, None, PaletteName::Hypr);
        let gruvbox = color_bar(true, None, PaletteName::Gruvbox);
        assert_ne!(hypr, gruvbox, "themes must produce different color bars");
        // both are still 32 columns wide
        assert_eq!(visible_width(&hypr), 32);
        assert_eq!(visible_width(&gruvbox), 32);
    }

    #[test]
    fn retro_meter_is_an_arcade_led_meter() {
        // Lit cells for the load, hollow cells for the remainder (14 cells).
        let lit = "\u{25b0}".repeat(14);
        let dim = "\u{25b1}".repeat(14);
        assert_eq!(
            style_meter(0.0, PaletteName::Arcade, false, true),
            format!(" {dim}")
        );
        assert_eq!(
            style_meter(100.0, PaletteName::Arcade, false, true),
            format!(" {lit}")
        );
        assert_eq!(
            style_meter(50.0, PaletteName::Arcade, false, true),
            format!(" {}{}", "\u{25b0}".repeat(7), "\u{25b1}".repeat(7))
        );
        // Every frame keeps the same visible width so rows stay aligned.
        for percent in [0.0, 17.0, 33.3, 50.0, 66.6, 84.2, 100.0] {
            assert_eq!(
                UnicodeWidthStr::width(
                    style_meter(percent, PaletteName::Arcade, false, true).as_str()
                ),
                METER_WIDTH,
                "led meter changed width at {percent}%"
            );
        }
    }

    #[test]
    fn figures_are_picked_out_in_the_accent() {
        let accent = "\x1b[38;2;1;2;3m";
        let base = "\x1b[38;2;4;5;6m";
        let styled = highlight_figures("8.1 GiB / 15 GiB (53%)", accent, base);
        // Only the percentage is accented; sizes are context and stay in the
        // value tone.
        assert!(
            styled.contains(&format!("{accent}53%\x1b[0m")),
            "percent figure: {styled}"
        );
        assert!(
            !styled.contains(&format!("{accent}8.1")),
            "size figure must stay in the base tone: {styled}"
        );
        assert!(
            !styled.contains(&format!("{accent}GiB")),
            "unit must not be accented"
        );
        // A version string is not a measurement and stays plain.
        let plain = highlight_figures("7.3.5-arch1-1", accent, base);
        assert!(
            !plain.contains(accent),
            "version numbers must stay plain: {plain}"
        );
    }

    #[test]
    fn usage_colour_follows_the_load_thresholds() {
        use super::usage_accent;
        let colors = PaletteName::Arcade.colors();
        // Below 60% green, 60–84 amber, 85 and up red, matching the meters.
        assert_eq!(usage_accent(Some(10.0), &colors), colors.accents[2]);
        assert_eq!(usage_accent(Some(59.9), &colors), colors.accents[2]);
        assert_eq!(usage_accent(Some(60.0), &colors), colors.accents[1]);
        assert_eq!(usage_accent(Some(84.9), &colors), colors.accents[1]);
        assert_eq!(usage_accent(Some(85.0), &colors), colors.accents[7]);
        assert_eq!(usage_accent(Some(99.0), &colors), colors.accents[7]);
    }

    #[test]
    fn a_battery_percentage_is_not_a_load() {
        use super::style_value;
        // The row reports no usage, so 99% charge and 88% health keep the
        // plain accent — a full battery must never render in warning red.
        let styled = style_value(
            "99% [Not charging], health 88%, 235 cycles",
            crate::model::ModuleStatus::Ok,
            None,
            PaletteName::Arcade,
            true,
        );
        let red = format!("38;2;{};{};{}", 255, 95, 109);
        assert!(!styled.contains(&red), "battery must not be red: {styled}");
        // A loaded row (disk at 91%) does take the red.
        let disk = style_value(
            "868 GiB / 953 GiB (91%) - btrfs",
            crate::model::ModuleStatus::Ok,
            Some(91.0),
            PaletteName::Arcade,
            true,
        );
        assert!(disk.contains(&red), "a 91% disk must be red: {disk}");
    }
}
