//! Product logos drawn inline in the icon column, via the kitty graphics
//! protocol's Unicode placeholders.
//!
//! The icon column is text: a Nerd Font glyph picked in `icons.rs`. Some
//! terminals also ship a real logo in their own repository, and inside kitty
//! we can show that picture where the glyph would sit. The image is transmitted
//! once as a quiet virtual placement (`U=1`), then the icon slot is two
//! placeholder cells (`U+10EEEE`) whose foreground colour is the image id and
//! whose two combining diacritics give the cell's row and column in the grid.
//!
//! All of it only works in kitty (the placeholder character means nothing
//! elsewhere, and the id is carried in a truecolor foreground), so everything is
//! gated on the terminal we are talking to and the caller keeps the glyph path
//! for every other terminal and for `--color never` output.

use std::env;
use std::io::IsTerminal;

/// The kitty logo, copied from kitty's own repository (GPL-3.0, see `NOTICE`).
const KITTY_LOGO: &[u8] = include_bytes!("../assets/icons/kitty.png");

/// The image id for the inline icon. Any non-zero 24-bit number; the same one
/// must be used in the transmission and in the placeholder's foreground.
pub const KITTY_ICON_ID: u32 = 0x04B1D1;

/// The icon slot is the glyph plus the space before `[LABEL]`: two cells.
const ICON_COLS: u32 = 2;
const ICON_ROWS: u32 = 1;

/// The kitty protocol's placeholder character.
pub const PLACEHOLDER: char = '\u{10EEEE}';

/// Combining diacritics for 0 and 1 in the protocol's table
/// (`rowcolumn-diacritics.txt`) — the only numbers a 2x1 grid needs.
const DIA_0: char = '\u{0305}';
const DIA_1: char = '\u{030D}';

/// Chunk size of the protocol's base64 payload.
const CHUNK: usize = 4096;

/// Whether inline image icons can be drawn at all: inside kitty, on a terminal
/// (a pipe or a file would receive the escape codes and the placeholder
/// character).
pub fn enabled() -> bool {
    env::var_os("KITTY_WINDOW_ID").is_some() && std::io::stdout().is_terminal()
}

/// The image id to draw in the icon slot of a row, when the row's value names
/// a terminal we ship a logo for.
pub fn icon_id_for(key: &str, value: &str) -> Option<u32> {
    if !enabled() {
        return None;
    }
    value_icon_id(key, value)
}

fn value_icon_id(key: &str, value: &str) -> Option<u32> {
    let row = key.split('(').next().unwrap_or(key).trim();
    if row == "Terminal" && value.to_ascii_lowercase().contains("kitty") {
        Some(KITTY_ICON_ID)
    } else {
        None
    }
}

/// The two placeholder cells for the icon grid, with the foreground colour
/// that carries the image id. The caller must restore the label's tone after
/// these bytes, or `[LABEL]` would inherit the id colour.
pub fn placeholder_cells(id: u32) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "\x1b[38;2;{};{};{}m",
        (id >> 16) & 0xff,
        (id >> 8) & 0xff,
        id & 0xff
    ));
    // Cell (row 0, col 0) and cell (row 0, col 1): the diacritics are row
    // first, then column.
    for column in [DIA_0, DIA_1] {
        out.push(PLACEHOLDER);
        out.push(DIA_0);
        out.push(column);
    }
    out
}

/// The quiet escape sequence that transmits the icon PNG and creates its
/// virtual placement: `a=T` sends and places, `U=1` keeps the placement
/// virtual, `q=2` suppresses any reply that could leak into the output.
pub fn transmission() -> String {
    transmit(KITTY_LOGO, KITTY_ICON_ID, ICON_COLS, ICON_ROWS)
}

fn transmit(png: &[u8], id: u32, cols: u32, rows: u32) -> String {
    let encoded = crate::logo_image::base64_encode(png);
    let mut out = String::new();
    for (index, chunk) in encoded.as_bytes().chunks(CHUNK).enumerate() {
        let more = usize::from((index + 1) * CHUNK < encoded.len());
        if index == 0 {
            out.push_str(&format!(
                "\x1b_Ga=T,f=100,q=2,U=1,i={id},c={cols},r={rows},m={more};"
            ));
        } else {
            out.push_str(&format!("\x1b_Gm={more};"));
        }
        out.push_str(std::str::from_utf8(chunk).unwrap_or_default());
        out.push_str("\x1b\\");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        DIA_0, DIA_1, KITTY_ICON_ID, KITTY_LOGO, PLACEHOLDER, placeholder_cells, transmission,
        value_icon_id,
    };

    #[test]
    fn the_bundled_logo_is_a_png() {
        assert_eq!(
            crate::logo_image::png_dimensions(KITTY_LOGO),
            Some((256, 256))
        );
    }

    #[test]
    fn value_chooses_the_kitty_logo() {
        assert_eq!(value_icon_id("Terminal", "kitty"), Some(KITTY_ICON_ID));
        assert_eq!(value_icon_id("Terminal", "xterm-256color"), None);
        assert_eq!(value_icon_id("OS", "Arch Linux"), None);
        assert_eq!(value_icon_id("Shell", "zsh"), None);
    }

    #[test]
    fn placeholder_cells_carry_the_id_and_a_2x1_grid() {
        let cells = placeholder_cells(KITTY_ICON_ID);
        // Foreground colour is the 24-bit image id.
        assert!(cells.starts_with("\x1b[38;2;4;177;209m"));
        let body: String = cells.chars().skip_while(|c| *c != '\u{1b}').collect();
        let body = body.split_once('m').map(|(_, rest)| rest).unwrap_or("");
        let expected: String = [PLACEHOLDER, DIA_0, DIA_0, PLACEHOLDER, DIA_0, DIA_1]
            .iter()
            .collect();
        assert_eq!(body, expected);
    }

    #[test]
    fn transmission_is_a_quiet_virtual_placement() {
        let escape = transmission();
        assert!(escape.starts_with(&format!(
            "\x1b_Ga=T,f=100,q=2,U=1,i={KITTY_ICON_ID},c=2,r=1,"
        )));
        assert!(escape.ends_with("\x1b\\"));
        // The PNG is large enough that the base64 payload is split.
        assert!(escape.contains("m=1;"));
        assert!(escape.contains("\x1b_Gm=0;"));
    }
}
