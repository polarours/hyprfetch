use std::path::PathBuf;

use clap::Parser;

use crate::animation::RevealStyle;
use crate::logo::LogoPreset;
use crate::model::{ColorMode, ModuleId, PaletteName, RenderStyle};

#[derive(Debug, Clone, Parser)]
#[command(
    name = "hyprfetch",
    version,
    about = "A Hyprland-native fetch utility",
    disable_help_subcommand = true
)]
pub struct CliArgs {
    /// Path to the config file. Defaults to $XDG_CONFIG_HOME/hyprfetch/config.toml.
    #[arg(short, long)]
    pub config: Option<PathBuf>,
    /// Write the default config to disk (creating the directory) so it can be edited.
    #[arg(long)]
    pub init_config: bool,
    /// Print the resolved config after merging defaults, file and CLI flags, then exit.
    #[arg(long)]
    pub print_config: bool,
    /// Ignore any config file: defaults plus CLI flags only.
    #[arg(long)]
    pub no_config: bool,
    /// Drop colour and decoration; implies --color never.
    #[arg(long)]
    pub plain: bool,
    /// Skip expensive probes (CPU sampling, GPU vendor tools, audio/network/media
    /// commands) for a near-instant render. Module rows stay, with fewer values.
    #[arg(long)]
    pub fast: bool,
    /// Screenshot preset: split layout, colour bars, the Hypr palette and a
    /// curated module set. Explicit flags still win.
    #[arg(long)]
    pub share: bool,
    /// How the output is animated: split (logo skeleton first), lines, wave
    /// (the logo lights up column by column) or static for no animation.
    #[arg(long)]
    pub animation: Option<RevealStyle>,
    /// Redraw on a timer instead of printing once. Pair with --watch-interval.
    #[arg(long)]
    pub watch: bool,
    /// Seconds between redraws with --watch.
    #[arg(long, default_value = "1")]
    pub watch_interval: u64,
    /// Layout: split puts the logo beside the rows, compact stacks them, minimal
    /// keeps only the essentials.
    #[arg(long)]
    pub style: Option<RenderStyle>,
    /// When to emit ANSI colour: auto follows the terminal and NO_COLOR.
    #[arg(long, default_value = "auto")]
    pub color: ColorMode,
    /// Load a built-in preset (all, rice or minimal) before CLI overrides.
    #[arg(long)]
    pub preset: Option<crate::config::Preset>,
    /// Load a standalone theme file ([appearance] table) that sets only the look.
    #[arg(long)]
    pub theme_file: Option<PathBuf>,
    /// Comma-separated module list, overriding whatever the preset selected.
    #[arg(short = 'm', long, value_delimiter = ',')]
    pub modules: Option<Vec<ModuleId>>,
    /// Built-in palette to use. List them with --list-themes.
    #[arg(long)]
    pub theme: Option<PaletteName>,
    /// Logo preset. auto picks the mark for the running distribution.
    #[arg(long)]
    pub logo: Option<LogoPreset>,
    /// Load custom ASCII logo artwork from a file.
    #[arg(long)]
    pub logo_file: Option<PathBuf>,
    /// Draw a PNG as the logo with the kitty graphics protocol (kitty, ghostty,
    /// WezTerm). Implies the plain column layout instead of the arcade view.
    #[arg(long, value_name = "PATH")]
    pub logo_image: Option<PathBuf>,
    /// Maximum width of that image in terminal cells. 0 derives it from the
    /// number of information rows, so the picture fills the text block.
    #[arg(long, value_name = "COLS", default_value_t = 0)]
    pub logo_image_cols: u32,
    /// Emit JSON instead of text, for scripts and status bars.
    #[arg(long)]
    pub json: bool,
    /// Report each module's status and timing instead of the fetch output.
    #[arg(long)]
    pub diagnostics: bool,
    /// Explain why modules failed and how to fix them.
    #[arg(long)]
    pub doctor: bool,
    /// Render with an 80s arcade CRT look (on by default).
    #[arg(long)]
    pub retro: bool,
    /// Disable the default arcade styling.
    #[arg(long)]
    pub no_retro: bool,
    /// Draw a usage meter after CPU, GPU, memory and swap rows.
    #[arg(long)]
    pub meters: bool,
    /// Hide the usage meters (the default).
    #[arg(long)]
    pub no_meters: bool,
    /// Force Nerd Font icons on (they are already the default).
    #[arg(long)]
    pub icons: bool,
    /// Replace identifying values (account name, hostname, IPs, SSID, serials)
    /// before printing. Use it before a screenshot goes public.
    #[arg(long)]
    pub redact: bool,
    /// Keep redrawing after the first frame: the logo carries a highlight that
    /// walks down the artwork. This is already the default in a terminal; the
    /// flag exists so a config with `live = false` can be overridden.
    #[arg(long)]
    pub live: bool,
    /// Print one frame and exit, instead of animating in place.
    #[arg(long)]
    pub no_live: bool,
    /// Frames per second for --live. Above ~12 the probing cost dominates.
    #[arg(long, value_name = "FPS", default_value_t = 6)]
    pub fps: u64,
    /// Turn the icons off: plain [LABEL] tags only, for terminals whose font
    /// lacks the Nerd Font private-use glyphs.
    #[arg(long)]
    pub no_icons: bool,
    /// Draw kitty's own logo in the TERMINAL row with the kitty graphics
    /// protocol (only inside kitty; the Nerd Font glyph is the default).
    #[arg(long)]
    pub icon_images: bool,
    /// Use the Nerd Font glyph in the icon slot instead of an image (default).
    #[arg(long)]
    pub no_icon_images: bool,
    /// List every logo preset the binary knows and exit.
    #[arg(long)]
    pub list_logos: bool,
    /// List every module the binary can report and exit.
    #[arg(long)]
    pub list_modules: bool,
    /// List every built-in palette and exit.
    #[arg(long)]
    pub list_themes: bool,
}
