//! Nerd Font glyphs for `--icons`.
//!
//! The mapping is keyed by the rendered row label (`OS`, `CPU`, `Workspace`…)
//! and returns a private-use-area icon. Icons are opt-in because a terminal
//! without a Nerd Font renders them as tofu; the default layout keeps the
//! plain `[LABEL]` text.

/// The icon for a row, if one is mapped.
///
/// The value matters: the OS row wears its distro's own logo (`linux-archlinux`
/// for Arch, `linux-debian` for Debian, …) and the GPU row carries the vendor.
/// Only glyphs from the Nerd Font PUA are used so they exist in every build.
pub fn icon_for(key: &str, value: &str) -> Option<char> {
    // Rows such as `Disk (/)` or `Battery (L23M4PK5)` carry a detail in
    // parentheses; match on the stable prefix.
    let base = key.split('(').next().unwrap_or(key).trim();
    let glyph = match base {
        // system
        "OS" => distro_icon(value).unwrap_or('\u{f17c}'), // fa-linux fallback
        "Host" => '\u{f108}',                             // fa-desktop
        "Kernel" => '\u{f31a}',                           // linux-tux (the Linux mascot)
        "Uptime" => '\u{f017}',                           // fa-clock-o
        "Packages" => '\u{f1b2}',                         // fa-cube
        "Shell" => '\u{f120}',                            // fa-terminal
        "Terminal" => terminal_icon(value).unwrap_or('\u{f120}'), // fa-terminal fallback
        "CPU" => '\u{f2db}',                              // fa-microchip
        "GPU" => gpu_vendor_icon(value).unwrap_or('\u{f2db}'), // fa-microchip fallback
        "Memory" => '\u{f035b}', // md-memory (fa-memory is outside the Nerd Font range)
        "Swap" => '\u{f0a0}',    // fa-hdd-o
        "Disk" => '\u{f0a0}',    // fa-hdd-o
        "Battery" => '\u{f240}', // fa-battery-full
        "Locale" => '\u{f0ac}',  // fa-globe
        "Network" => '\u{f1eb}', // fa-wifi
        "Temperature" => '\u{f2c9}', // fa-thermometer-half
        "Audio" => '\u{f028}',   // fa-volume-up
        "Media" => '\u{f001}',   // fa-music
        "Datetime" => '\u{f073}', // fa-calendar
        "Load" => '\u{f0e4}',    // fa-tachometer
        "Processes" => '\u{f0c9}', // fa-list-ul
        "Users" => '\u{f007}',   // fa-user
        "Local IP" => '\u{f225}', // fa-server
        "BIOS" => '\u{f2db}',    // fa-microchip
        "Board" => '\u{f0ad}',   // fa-wrench
        "Init" => '\u{f013}',    // fa-cog
        "Editor" => '\u{f044}',  // fa-pencil
        "Brightness" => '\u{f185}', // fa-sun-o
        "Chassis" => '\u{f109}', // fa-laptop
        "Power" => '\u{f1e6}',   // fa-plug
        "Bluetooth" => '\u{f293}', // fa-bluetooth-b
        "Disk I/O" => '\u{f0a0}', // fa-hdd-o
        "Net I/O" => '\u{f0e8}', // fa-exchange
        "OpenGL" => '\u{f1b2}',  // fa-cube
        "Weather" => '\u{f0c2}', // fa-cloud
        "Public IP" => '\u{f0ac}', // fa-globe
        "Display" => '\u{f108}', // fa-desktop
        "Colorscheme" => '\u{f1fc}', // fa-paint-brush (f53f is outside the Nerd Font range)
        // rice / hyprland
        "Hyprland" => '\u{f108}',   // fa-desktop
        "Hyprctl" => '\u{f120}',    // fa-terminal
        "Workspace" => '\u{f009}',  // fa-th-large
        "Workspaces" => '\u{f009}', // fa-th-large
        "Clients" => '\u{f0c0}',    // fa-users
        "Focused" => '\u{f140}',    // fa-bullseye
        "Session" => '\u{f0c0}',    // fa-users
        "Window" => '\u{f2d0}',     // fa-window-maximize
        "Monitors" => '\u{f108}',   // fa-desktop
        "Theme" => '\u{f1fc}',      // fa-paint-brush
        // theme's own rows when compact mode is off
        "GTK" => '\u{f1fc}',       // fa-paint-brush
        "Icons" => '\u{f00a}',     // fa-th
        "Cursor" => '\u{f245}',    // fa-mouse-pointer
        "Font" => '\u{f031}',      // fa-font
        "Wallpaper" => '\u{f03e}', // fa-image
        "Ecosystem" => '\u{f1b3}', // fa-cubes
        "Input" => '\u{f11c}',     // fa-keyboard-o
        "Binds" => '\u{f11c}',     // fa-keyboard-o
        _ => return None,
    };
    Some(glyph)
}

/// The `linux-*` glyphs Nerd Fonts copied from Font Logos, keyed by the freedesktop
/// `NAME` / `PRETTY_NAME` string (`Arch Linux`, `Debian GNU/Linux`).
///
/// Matched as lowercase substrings, most specific first: `arch` would swallow
/// ArchLabs and Archcraft if it came before them, and `leap` belongs to
/// openSUSE only after `opensuse` has had its turn.
fn distro_icon(value: &str) -> Option<char> {
    let name = value.to_ascii_lowercase();
    if name.contains("windows") {
        return Some('\u{f17a}'); // fa-windows
    }
    if name.contains("freebsd") {
        return Some('\u{f28f}'); // fa-freebsd
    }
    if name.contains("macos") || name.contains("darwin") {
        return Some('\u{f179}'); // fa-apple
    }
    const DISTROS: &[(&str, char)] = &[
        ("archlabs", '\u{f31e}'),
        ("archcraft", '\u{f345}'),
        ("arcolinux", '\u{f346}'),
        ("cachyos", '\u{f385}'),
        ("endeavour", '\u{f322}'),
        ("garuda", '\u{f337}'),
        ("manjaro", '\u{f312}'),
        ("artix", '\u{f31f}'),
        ("arch", '\u{f303}'),
        ("debian", '\u{f306}'),
        ("devuan", '\u{f307}'),
        ("kubuntu", '\u{f333}'),
        ("ubuntu", '\u{f31b}'),
        ("mint", '\u{f30e}'),
        ("elementary", '\u{f309}'),
        ("pop!_os", '\u{f32a}'),
        ("pop os", '\u{f32a}'),
        ("pop_os", '\u{f32a}'),
        ("kali", '\u{f327}'),
        ("parrot", '\u{f329}'),
        ("tails", '\u{f343}'),
        ("opensuse", '\u{f314}'),
        ("tumbleweed", '\u{f37d}'),
        ("leap", '\u{f37e}'),
        ("suse", '\u{f314}'),
        ("fedora", '\u{f30a}'),
        ("nobara", '\u{f380}'),
        ("nixos", '\u{f313}'),
        ("gentoo", '\u{f30d}'),
        ("alpine", '\u{f300}'),
        ("centos", '\u{f304}'),
        ("rocky", '\u{f32b}'),
        ("almalinux", '\u{f31d}'),
        ("void", '\u{f32e}'),
        ("zorin", '\u{f32f}'),
        ("deepin", '\u{f321}'),
        ("slackware", '\u{f318}'),
        ("mx linux", '\u{f33f}'),
        ("mxlinux", '\u{f33f}'),
        ("solus", '\u{f32d}'),
        ("raspbian", '\u{f315}'),
        ("raspberry", '\u{f315}'),
        ("kde neon", '\u{f331}'),
        ("red hat", '\u{f316}'),
        ("redhat", '\u{f316}'),
        ("qubes", '\u{f342}'),
        ("parabola", '\u{f340}'),
    ];
    if let Some((_, glyph)) = DISTROS.iter().find(|(needle, _)| name.contains(needle)) {
        return Some(*glyph);
    }
    // Some Linux we have no logo for: the penguin still says "Linux".
    name.contains("linux").then_some('\u{f31a}')
}

/// Nerd Fonts does not carry NVIDIA, AMD or Intel wordmarks, so the GPU row
/// wears a boxed initial (N / A / I) instead of a logo. Apple has a real glyph.
fn gpu_vendor_icon(value: &str) -> Option<char> {
    let name = value.to_ascii_lowercase();
    if name.contains("nvidia") {
        return Some('\u{f0b15}'); // md-alpha_n_box
    }
    if name.contains("amd") || name.contains("radeon") {
        return Some('\u{f0b08}'); // md-alpha_a_box
    }
    if name.contains("intel") {
        return Some('\u{f0b10}'); // md-alpha_i_box
    }
    if name.contains("apple") {
        return Some('\u{f179}'); // fa-apple
    }
    None
}

/// Terminal emulators rarely have a logo in Nerd Fonts — there is no kitty,
/// alacritty, wezterm or konsole glyph — so this maps the ones with a fitting
/// glyph and lets the rest keep the plain terminal prompt.
fn terminal_icon(value: &str) -> Option<char> {
    let name = value.to_ascii_lowercase();
    if name.contains("kitty") {
        return Some('\u{f011b}'); // md-cat: kitty's mascot
    }
    if name.contains("ghostty") {
        return Some('\u{f02a0}'); // md-ghost
    }
    if name.contains("foot") {
        return Some('\u{e241}'); // fae-footprint
    }
    if name.contains("gnome") {
        return Some('\u{f361}'); // linux-gnome
    }
    if name.contains("konsole") || name.contains("kde") {
        return Some('\u{f332}'); // linux-kde_plasma
    }
    if name.contains("windows") {
        return Some('\u{f17a}'); // fa-windows
    }
    None
}

#[cfg(test)]
mod tests {
    use super::icon_for;

    #[test]
    fn common_rows_have_icons() {
        for key in [
            "OS",
            "Host",
            "Kernel",
            "Uptime",
            "Packages",
            "Shell",
            "Terminal",
            "CPU",
            "GPU",
            "Memory",
            "Swap",
            "Disk",
            "Battery",
            "Chassis",
            "Power",
            "Bluetooth",
            "Disk I/O",
            "Net I/O",
            "OpenGL",
            "Network",
            "Temperature",
            "Audio",
            "Media",
            "Datetime",
            "Hyprland",
            "Workspace",
            "Window",
            "Monitors",
            "Theme",
            "GTK",
            "Icons",
            "Cursor",
            "Font",
            "Wallpaper",
            "Ecosystem",
            "Input",
        ] {
            assert!(icon_for(key, "").is_some(), "no icon mapped for {key}");
        }
    }

    #[test]
    fn icons_come_from_the_private_use_area() {
        // A real Nerd Font glyph lives in the PUA; an ASCII fallback would mean
        // a silently broken mapping. Nerd Font 3.x moved the Material Design
        // set to plane 15 (U+F0000..U+FFFFD), so both PUA blocks count.
        for key in ["OS", "CPU", "Memory", "Workspace"] {
            let icon = icon_for(key, "").unwrap();
            let in_bmp_pua = ('\u{e000}'..='\u{f8ff}').contains(&icon);
            let in_plane15_pua = ('\u{f0000}'..='\u{ffffd}').contains(&icon);
            assert!(
                in_bmp_pua || in_plane15_pua,
                "{key} icon {icon:?} is outside the Nerd Font PUA"
            );
        }
    }

    #[test]
    fn parenthesised_keys_match_their_prefix() {
        assert!(icon_for("Disk (/)", "").is_some());
        assert!(icon_for("Battery (L23M4PK5)", "").is_some());
    }

    #[test]
    fn unknown_keys_have_no_icon() {
        assert!(icon_for("Nonsense", "").is_none());
    }

    #[test]
    fn os_icon_follows_the_distro() {
        assert_eq!(icon_for("OS", "Arch Linux"), Some('\u{f303}'));
        assert_eq!(icon_for("OS", "Debian GNU/Linux"), Some('\u{f306}'));
        assert_eq!(icon_for("OS", "Ubuntu 24.04 LTS"), Some('\u{f31b}'));
        assert_eq!(icon_for("OS", "Fedora Linux 42"), Some('\u{f30a}'));
        assert_eq!(icon_for("OS", "Linux Mint 22"), Some('\u{f30e}'));
        assert_eq!(icon_for("OS", "NixOS 25.05"), Some('\u{f313}'));
        assert_eq!(icon_for("OS", "ArchLabs Linux"), Some('\u{f31e}'));
        assert_eq!(icon_for("OS", "Windows 11 Pro"), Some('\u{f17a}'));
        // A Linux we have no logo for still gets the penguin…
        assert_eq!(icon_for("OS", "Some Unknown Linux"), Some('\u{f31a}'));
        // …and a non-Linux name we do not know falls back to the plain OS glyph.
        assert_eq!(icon_for("OS", "Some Other OS"), Some('\u{f17c}'));
    }

    #[test]
    fn kernel_wears_the_penguin() {
        assert_eq!(icon_for("Kernel", "7.3.9-arch1-1"), Some('\u{f31a}'));
    }

    #[test]
    fn terminal_icon_follows_the_emulator() {
        assert_eq!(icon_for("Terminal", "kitty"), Some('\u{f011b}'));
        assert_eq!(icon_for("Terminal", "ghostty"), Some('\u{f02a0}'));
        assert_eq!(icon_for("Terminal", "foot"), Some('\u{e241}'));
        assert_eq!(icon_for("Terminal", "konsole"), Some('\u{f332}'));
        // Terminals with no fitting glyph keep the prompt.
        assert_eq!(icon_for("Terminal", "xterm-256color"), Some('\u{f120}'));
        assert_eq!(icon_for("Terminal", "alacritty"), Some('\u{f120}'));
    }

    #[test]
    fn gpu_icon_follows_the_vendor() {
        assert_eq!(icon_for("GPU", "NVIDIA RTX 4060 (8 GB)"), Some('\u{f0b15}'));
        assert_eq!(icon_for("GPU", "AMD Radeon RX 7800 XT"), Some('\u{f0b08}'));
        assert_eq!(icon_for("GPU", "Intel Arc Graphics"), Some('\u{f0b10}'));
        assert_eq!(icon_for("GPU", "Apple M4"), Some('\u{f179}'));
        assert_eq!(icon_for("GPU", "Mystery Accelerator"), Some('\u{f2db}'));
    }
}
