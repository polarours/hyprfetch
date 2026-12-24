<div align="center">
  <!-- exact-text SVG wordmark, not a generated image -->
  <h1 style="margin:0;border:0;font-size:0;">
    <img src="assets/hyprfetch-wordmark.svg" alt="hyprfetch" width="420" />
  </h1>

  <p><em>A Hyprland-native fetch utility — live session state, rice-aware details, terminal presentation.</em></p>

  <p>
    <a href="https://github.com/polarours/hyprfetch/actions"><img src="https://img.shields.io/github/actions/workflow/status/polarours/hyprfetch/ci.yml?branch=master&label=CI&style=flat-square" alt="CI" /></a>
    <a href="https://github.com/polarours/hyprfetch/releases"><img src="https://img.shields.io/github/v/release/polarours/hyprfetch?style=flat-square" alt="Release" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/github/license/polarours/hyprfetch?style=flat-square" alt="License" /></a>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.85%2B-orange?style=flat-square&logo=rust" alt="Rust" /></a>
    <img src="https://img.shields.io/badge/platform-Linux%20%7C%20Hyprland-blue?style=flat-square" alt="Platform" />
  </p>

  <p>
    <a href="https://polarours.github.io/hyprfetch/"><strong>Website</strong></a> &middot;
    <a href="#install"><strong>Install</strong></a> &middot;
    <a href="#quick-start"><strong>Quick Start</strong></a> &middot;
    <a href="#features"><strong>Features</strong></a> &middot;
    <a href="#configuration"><strong>Configuration</strong></a> &middot;
    <a href="#themes-and-logos"><strong>Themes &amp; Logos</strong></a> &middot;
    <a href="#development"><strong>Development</strong></a>
  </p>

  <!-- real screen recording of the reveal animation, captured from the binary in a PTY -->
  <a href="assets/screenshots/preview.png" title="Open the full-resolution still">
    <img src="assets/screenshots/demo.gif" alt="Animated hyprfetch: a highlight sweeps down the Arch logo and the title rule runs as a marquee" width="100%" />
  </a>
  <p><sub>The reveal above is a real recording. Click for a full-resolution still.</sub></p>
</div>

> [!IMPORTANT]
> **hyprfetch 0.2.6 is an early, testing-stage release — not yet a stable version.**
> It is published on GitHub for feedback and real-world use, but the config format,
> module IDs and output layout may still change between releases. Please report bugs
> and rough edges through [GitHub Issues](https://github.com/polarours/hyprfetch/issues).
> Pin a specific version if you depend on its exact output.

---

## Why hyprfetch

- **Live compositor state, not just hardware.** Workspaces, clients, focused output, active window, monitors, keybinds and layer-shell surfaces are first-class rows, not an afterthought.
- **Made for rice screenshots.** It knows your GTK theme, icons, cursor, font, wallpaper backend and the daemons that make the desktop work, and draws them in a palette that matches.
- **Fast, focused and honest.** About 90 ms for the default render, 33 ms with `--fast`; unavailable modules stay out of the output instead of being faked. One binary, no runtime dependencies beyond the tools it probes.

## Features

### System

- OS, host, kernel, uptime, packages, shell, terminal, locale, date &amp; time
- CPU with realtime usage, GPU with VRAM and utilization, memory, swap, disk with selectable mount points, battery, temperature
- Network interface with IP, WiFi SSID, signal and link speed; PipeWire/PulseAudio sink with volume; MPRIS media players
- Local IP, load average (1/5/15 min), process count and logged-in users — all cheap local reads, no network calls
- BIOS and mainboard from DMI, the init system that owns PID 1, `$VISUAL`/`$EDITOR`, and backlight brightness
- `display` (resolution and refresh rate, Hyprland first then DRM); `weather` and `publicip` are opt-in only — they make a network request, so they never run unless you ask
- `chassis` (SMBIOS type) and `poweradapter` (whether wall power is connected) are available but not in the default set; `bluetooth`, `diskio` and `netio` are opt-in because they run a command or sample `/proc` over a 150 ms window
- `--redact` rewrites the identifying values — account name, hostname, private IPs, Wi-Fi SSID, hardware serials — before anything is printed, so a screenshot can go public without leaking them

### Hyprland session

- Compositor version, health summary (sockets, wallpaper, bar, notifications, idle, lock, portal, polkit agent), runtime instances and current splash
- Active workspace, focused monitor, session summary, workspace list and history (with per-row window counts and fullscreen state), active window, cursor position, monitor summary
- Config health, workspace rules, keybinds, global shortcuts, workspace layouts, layer-shell surfaces
- Input summary with per-device pointer speed and scroll factors; hypr-rice settings (layout, gaps, border, rounding, blur, animations)

### Rice &amp; ecosystem

- GTK theme, icon theme, cursor theme, font and wallpaper backend
- Ecosystem detection across twenty daemon categories: wallpaper, bar, launcher, notification, clipboard, screenshot, idle, lock, portal, polkit, tray, colour picker, network (NetworkManager/iwd/ConnMan/systemd-networkd), audio (PipeWire/PulseAudio), bluetooth, greeter (SDDM/GDM/LightDM/ly/greetd), IME (fcitx5/ibus), night light (gammastep/wlsunset/hyprsunset/redshift), power (power-profiles/tuned) and automount (udisks)
- 18 built-in palettes and a 430-preset logo catalogue (see [Themes and logos](#themes-and-logos))

### Output &amp; presentation

- Styled split layout with the running distro's own logo shown as drawn, a session title, optional color bars and — with `--meters` — arcade energy meters (`▰▰▰▰▰▱▱▱▱▱▱▱▱▱`: lit cells for the load, hollow cells for the remainder)
- Arcade button labels: keys render as upper-case `[CPU]`, `[MEMORY]`, `[KERNEL]` tags, padded so every value starts in the same column
- Nerd Font glyphs sit in front of every label by default (` CPU`, ` MEMORY`), and several follow the row: OS wears the distro's logo (Arch, Debian, …), Kernel the Linux penguin, GPU the vendor badge (boxed N / A / I for NVIDIA / AMD / Intel), Terminal the emulator's mark (kitty's cat, ghostty's ghost, …). Inside kitty, `--icon-images` / `icon_images = true` swaps the glyph for kitty's own logo image via the graphics protocol; `--no-icons` / `icons = false` turns the glyphs off for terminals whose font lacks the private-use glyphs
- `--logo-image shot.png` draws a real PNG as the logo through the kitty graphics protocol, sized to fill the height of the info block and placed beside it; it falls back to the text logo on terminals without the protocol
- The percentage in a value (`53%`) is picked out in the load colour — green under 60%, amber under 85%, red at or above it — while sizes stay in the value tone, so one figure carries the warning
- Width-aware layout fallback: a narrower logo, then denser text layouts on narrow terminals, with core system and Hyprland rows prioritized over auxiliary ones
- Four reveal animations, `--watch` refresh, plain/minimal/JSON/diagnostics modes, configurable module order, user-defined labels and command plugins

## Install

```bash
cargo install --path . --locked
```

Or install an already built release binary:

```bash
cargo build --release --locked
install -Dm755 target/release/hyprfetch ~/.local/bin/hyprfetch
```

Arch users can build the packaging template in `contrib/PKGBUILD`:

```bash
cd contrib
makepkg -si
```

## Quick Start

```bash
hyprfetch                       # default output
hyprfetch --preset rice         # rice-screenshot preset
hyprfetch --preset minimal      # short core rows
hyprfetch --preset all          # every default module
hyprfetch --fast                # near-instant render (~33 ms)
hyprfetch --no-icons            # plain labels, for fonts without Nerd Font glyphs
hyprfetch --meters              # draw the usage bars after CPU/GPU/memory/swap
hyprfetch --icon-images         # kitty only: draw kitty's own logo in the TERMINAL row
hyprfetch --redact              # scrub account, host, IPs, SSID and serials before a screenshot
hyprfetch --live                # animate in place until Ctrl+C (owns the screen)
hyprfetch --logo-image me.png   # draw a PNG logo (kitty / ghostty / WezTerm)
hyprfetch --share               # rice-screenshot preset
hyprfetch --plain               # no styling
hyprfetch --style minimal       # key:value rows only
hyprfetch --watch --watch-interval 1
hyprfetch --init-config         # write a starter config
hyprfetch --print-config        # preview the default config
```

Presets select a ready-made module set and look (`rice` uses the split layout with
color bars, `minimal` uses the minimal style). Explicit flags such as `--modules` or
`--theme` still override a preset.

For a shareable look that leaves behavior alone, put only an `[appearance]` table in a
separate file and load it with `--theme-file`:

```toml
# ~/.config/hyprfetch/themes/my-rice.toml
[appearance]
palette = "catppuccin"
style = "minimal"
color_bars = false
separator = " | "
```

```bash
hyprfetch --theme-file ~/.config/hyprfetch/themes/my-rice.toml
```

A theme file changes only the appearance; the module set and per-module options come
from your config, so you can share the look without sharing your setup.

The screenshot at the top of this README shows the default output: 17 rows in four groups — identity, hardware, Hyprland and the GTK theme — beside the running distro's own logo, shown as its artwork was drawn (the density of `o`, `+` and `s` is what shades it). The percentages carry the load colour; the `▰▰▱▱…` usage bars are one `--meters` away. `--logo hypr-pixel` swaps in a `HYPRFETCH` wordmark if you prefer.

`--fast` keeps every module row but omits values that need a sampling window or an external command: CPU usage and bar, GPU usage and VRAM, audio device and volume, WiFi details and media players. Normal mode is unchanged; the same behavior is available as `fast = true` in the config.

Pick modules, logo, palette and colors explicitly:

```bash
hyprfetch --modules os,kernel,uptime,hyprland,hypr-workspaces,theme,wallpaper,hypr-ecosystem
hyprfetch --logo minimal --theme catppuccin --color never
hyprfetch --logo-file ~/my-ascii-art.txt   # use your own ASCII logo
hyprfetch --theme arcade --retro        # 80s arcade CRT look
hyprfetch --no-config
hyprfetch --json
hyprfetch --diagnostics   # module status summary
hyprfetch --doctor        # explain why modules failed and how to fix them
hyprfetch --list-modules

`--doctor` classifies each failing module's message (missing environment variable, unreachable
socket, absent optional tool, health hint) and prints an actionable fix, plus general tips.

hyprfetch --list-logos
hyprfetch --list-themes
```

### Animation

The reveal is on by default; it only runs on a real terminal, and the finished frame is byte-identical to the static output, so screenshots are unaffected. Piped output, `--json`, `--plain` and `--diagnostics` never animate, and `--watch` animates only its first frame. The whole reveal lands in under 200 ms, so the output appears almost instantly.

| Style | What you see |
|---|---|
| `split` (default) | the logo grows first, then the session rows light up behind it |
| `wave` | the logo cells light up as a wave sweeping from the left edge, then the rows appear |
| `lines` | one line after another, a plain printing-press feel |
| `static` | no animation at all, and no spinner either |

Choose with `--animation <style>` or `animation = "..."` in the config file.

## Configuration

The config lives at `~/.config/hyprfetch/config.toml`, or `$XDG_CONFIG_HOME/hyprfetch/config.toml`. Module options are set next to the module they belong to; CLI module selection keeps the options configured in the file.

```toml
version = 1

# How the output is animated: "split" (the logo skeleton grows first, then
# the session rows light up), "lines" (one row after another), "wave" (the
# logo lights up column by column) or "static" for no animation.
animation = "split"

# Arcade styling is on by default; disable with --no-retro.
retro = true

# Nerd Font glyphs in front of every label. On by default; turn it off with
# icons = false or --no-icons if the terminal font lacks the private-use glyphs.
icons = true

# Draw kitty's own logo (assets/icons/kitty.png) as a small inline image in the
# TERMINAL row when running inside kitty, using the kitty graphics protocol.
# Off by default: the Nerd Font glyph is used everywhere else and in
# --color never output. Turn it on with icon_images = true or --icon-images.
icon_images = false

# Draw a PNG as the logo and place the rows beside it. Needs the kitty graphics
# protocol (kitty, ghostty, WezTerm); elsewhere the text logo is used. Setting
# this turns the arcade view off, because a picture and a HUD cannot share the
# same space.
# logo_image = "~/pictures/logo.png"
# Maximum width in cells; 0 derives it from the number of rows.
# logo_image_cols = 0

[appearance]
style = "split"
palette = "arcade"
color = "auto"
plain = false
color_bars = true
# Draw the `▰▰▱▱…` usage bar after CPU/GPU/memory/swap rows.
meters = false
padding = 1
separator = "  "

[logo]
preset = "auto"

[[modules]]
name = "os"

[[modules]]
name = "kernel"

[[modules]]
name = "uptime"

[[modules]]
name = "shell"

[[modules]]
name = "terminal"

[[modules]]
name = "cpu"

[[modules]]
name = "gpu"

[[modules]]
name = "memory"

[[modules]]
name = "swap"

[[modules]]
name = "disk"

[[modules]]
name = "battery"

[[modules]]
name = "hyprland"

[[modules]]
name = "theme"

# Command plugins are optional. Uncomment and customize when needed.
# [[plugins]]
# name = "music"
# command = "printf"
# args = ["Track=Lo-fi radio\n"]
# timeout_ms = 1000
```

The disk module reports the root file system by default; list the mount points you care about to report more:

```toml
[[modules]]
name = "disk"
mounts = ["/", "/home", "/boot"]
```

Any module can reshape its value with a `format` template. Placeholders are read from
the module's JSON data (see `hyprfetch --json`), and a numeric field accepts `:.N`
to round to N decimals:

```toml
[[modules]]
name = "os"
format = "distro: {name}"

[[modules]]
name = "cpu"
format = "{model} [{usage_percent:.0}%]"
```

Unknown placeholders stay visible rather than being silently blanked, and a module's
usage meter is kept when the value is reformatted.

The Hyprland modules can list their details instead of only counting them:

```toml
[[modules]]
name = "hypr-devices"
devices = true

[[modules]]
name = "hypr-binds"
list = true

[[modules]]
name = "hypr-layers"
list = true

[[modules]]
name = "hypr-rules"
list = true

[[modules]]
name = "hypr-shortcuts"
list = true

[[modules]]
name = "hypr-layouts"
list = true
```

The listed rows name the window, binding, surface, rule, shortcut or workspace they belong to, so a rice screenshot shows the setup instead of a count of it.

### Command plugins

Plugins add custom rows without recompiling. Each plugin runs a command and reads stdout:

- A single plain line becomes one row using `label` or `name`.
- `Key<TAB>Value` lines become explicit rows.
- `Key=Value` lines also become explicit rows.

```toml
[[plugins]]
name = "music"
command = "sh"
args = ["-c", "printf 'Track\t%s\n' \"Lo-fi radio\""]
timeout_ms = 1000
```

A plugin that fails or times out keeps its reason in the output, so a broken plugin is never mistaken for one that produced no rows.

## Defaults

The shipped default is a curated 13-module set — identity, hardware, memory
and swap, storage, battery, the Hyprland headline and the GTK theme and font —
which lands at 22 lines, blank lines between the four groups: the length of a
screenshot. Everything else is diagnostics and is one flag away:

```bash
hyprfetch --preset all       # every module
hyprfetch --preset minimal   # 7 modules, 11 rows
hyprfetch -m os,cpu,gpu,hypr-rules,hypr-binds   # pick your own
```

## Module IDs

| Group | Modules |
|---|---|
| System | `os`, `host`, `bios`, `board`, `chassis`, `kernel`, `initsystem`, `uptime`, `packages`, `shell`, `editor`, `terminal`, `cpu`, `gpu`, `memory`, `swap`, `disk`, `battery`, `poweradapter`, `brightness`, `locale`, `network`, `localip`, `publicip`, `loadavg`, `processes`, `users`, `bluetooth`, `diskio`, `netio`, `opengl`, `weather`, `display`, `temperature`, `audio`, `media`, `datetime`, `colorscheme` |
| Hyprland | `hyprland`, `hypr-health`, `hypr-instances`, `hypr-splash`, `hypr-workspaces`, `hypr-monitors`, `hypr-active-window`, `hypr-cursor`, `hypr-workspace-history`, `hypr-config`, `hypr-rules`, `hypr-devices`, `hypr-binds`, `hypr-shortcuts`, `hypr-layouts`, `hypr-layers`, `hypr-ecosystem` |
| Rice | `theme`, `wallpaper`, `hypr-rice` |

`hypr-rice` is available but not part of the default module order: it costs several extra `hyprctl getoption` calls, so add it to the config when you want those rows.

## Themes and logos

### Palettes

18 themes ship in the binary, inspired by palettes collected in projects like [kitty-themes](https://github.com/dexpota/kitty-themes):

```
hypr  mono  catppuccin  dracula  gruvbox  gruvbox-light  nord  one-dark
solarized-dark  solarized-light  rose-pine  ayu  everforest  kanagawa
monokai  material  github  arcade
```

Pick one with `--theme gruvbox`, list them with `--list-themes`, or set `palette = "gruvbox"` in the config. Each theme sets the key colors, title, rule, logo tones and color bars. Values use a bright near-white tone derived from the theme's foreground (dark themes brighten, light themes darken) so they stay readable next to the colored keys.

<table>
  <tr>
    <td align="center"><strong>hypr</strong><br /><a href="assets/screenshots/theme-hypr.png"><img src="assets/screenshots/theme-hypr.png" alt="hypr theme" width="100%" /></a></td>
    <td align="center"><strong>catppuccin</strong><br /><a href="assets/screenshots/theme-catppuccin.png"><img src="assets/screenshots/theme-catppuccin.png" alt="catppuccin theme" width="100%" /></a></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><strong>gruvbox</strong><br /><a href="assets/screenshots/theme-gruvbox.png"><img src="assets/screenshots/theme-gruvbox.png" alt="gruvbox theme" width="55%" /></a></td>
  </tr>
</table>

### Arcade / CRT look

The default look is an ice-blue coin-op style: the `arcade` palette uses electric cyan
`#35d6ff`, aqua `#22f5c8` and ice white `#d6ecff` on a near-black navy `#08101e` screen
(amber `#ffb86b` and red `#ff5f6d` only for load warnings). `retro` adds the bracketed
`[LABEL]` tags, the hairline `─` rule under the title and the arcade title rule, while
keeping the normal logo-left / rows-right fetch layout. The `▰▰▱▱…` usage meters are
opt-in with `--meters` (or `meters = true`).

```bash
hyprfetch --no-retro            # plain fetch look without the arcade touches
hyprfetch --theme catppuccin    # keep the arcade layout, change the palette
```

In the config, `retro = false` and `palette = "hypr"` restore the old defaults.

### Logo catalogue

`hyprfetch` ships 430 presets in `assets/logos/`. `os-release` auto-detection checks `VARIANT`, then `ID`, then `NAME`, then `ID_LIKE`, then the platform family, so unsupported derivatives usually land on a sensible family logo instead of a generic fallback. The default is `auto`: the running distro's own logo, always. `hypr-pixel` is an optional solid-block `HYPRFETCH` wordmark in the 80s arcade style, `minimal` renders an alternate wordmark, `none` hides the logo, and `--list-logos` is authoritative.

<details>
<summary><strong>Bundled logo families</strong> (click to expand)</summary>

- **Arch family**: `arch`, `arcolinux`, `archcraft`, `archlabs`, `archbox`, `archstrike`, `arkane`, `arselinux`, `blackarch`, `hyperbola`, `steamos`, `steamdeck`, `chimera`, `biglinux`, `manjaro`, `garuda`, `cachyos`, `endeavouros`, `artix`, `asahi`, `crux`, `aoscos`, `astos`, `aster`, `blackpanther`, `blag`, `bunsenlabs`, `calinixos`, `cleanjaro`, `condres`, `cutefishos`, `dracos`, `elbrus`, `elive`, `evolutionos`, `grombyang`, `gxde`, `hardclanz`, `iglunix`, `instantos`, `januslinux`, `kaisen`, `kogaion`, `massos`, `midos`, `obarun`, `orchid`, `oreon`, `parsix`, `radix`, `ravynos`, `regata`, `secureblue`, `xinux`
- **Fedora and RHEL family**: `fedora`, `rocky`, `almalinux`, `centos`, `oracle`, `silverblue`, `kinoite`, `sericea`, `coreos`, `nobara`
- **Debian family**: `debian`, `devuan`, `kali`, `parrot`, `raspbian`, `mx`, `antix`, `dietpi`, `deepin`, `q4os`, `proxmox`, `truenas`, `emmabuntus`, `lilidog`, `locos`, `tails`, `trisquel`, `sparky`, `siduction`, `parabola`, `pardus`, `pclinuxos`, `openmamba`, `pearos`, `lmde`, `slackel`, `slitaz`, `sulin`, `linspire`, `bodhi`, `blankon`
- **Ubuntu family**: `ubuntu`, `pop`, `elementary`, `zorin`, `linuxmint`, `tuxedo`, `vanilla`, `peppermint`, `linuxlite`, `lliurex`, plus the `kubuntu`, `xubuntu`, `lubuntu`, `ubuntu-studio`, `ubuntu-cinnamon`, `ubuntu-budgie`, `ubuntu-mate`, `ubuntu-unity`, `ubuntu-kylin`, `ubuntu-sway`, `ubuntu-touch` and `ubuntu-gnome` flavours
- **SUSE family**: `opensuse`, `opensuse-leap`, `opensuse-tumbleweed`, `opensuse-microos`, `opensuse-slowroll`
- **Gentoo family**: `gentoo`, `funtoo`, `calculate`, `redcore`, `pentoo`
- **Other Linux**: `nixos`, `guix`, `void`, `alpine`, `postmarketos`, `solus`, `chakra`, `pureos`, `openmandriva`, `openeuler`, `antergos`, `kaos`, `altlinux`, `rosa`, `lunar`, `source-mage`, `slackware`, `mageia`, `mandriva`, `exherbo`, `scientific`, `lfs`, `puppy`, `armbian`, `sabayon`, `korora`, `netrunner`, `porteus`, `skiffos`, `swagarch`, `uwuntu`, `valhalla`, `venom`, `vnux`, `wolfos`, `macaronos`, `maui`, `nuros`, `nurunner`, `laxeros`, `minix`, `msys2`, `nitrux`, `osmc`, `redos`, `salix`, `bitrig`, `endless`, `refracta`, `frugalware`, `snigdhaos`, `univention`, `openstage`
- **Enterprise and appliance**: `clear-linux-os`, `amazon`, `openwrt`, `opnsense`, `haiku`, `qubes`, `openkylin`, `kylin`, `uos`, `astra`, `cbl-mariner`, `android`, `harmonyos`, `sailfish`, `bredos`, `smartos`, `openindiana`, `omnios`, `torizon`, `serpent`, `galliumos`, `grapheneos`, `libreelec`, `pcbsd`
- **BSD and Unix**: `freebsd`, `netbsd`, `openbsd`, `dragonfly`, `ghostbsd`, `midnightbsd`, `nomadbsd`, `bsd`, `solaris`, `zos`, `aix`
- **Niche and community distros**: 170 more presets, from `adelie`, `anarchy`, `athenaos`, `cereus`, `crystal`, `cosmic`, `hamonikr`, `parch` and `pikaos` to `redstar`, `t2`, `templeos` and `yiffos`, plus alternate platforms like `amiga`, `irix`, `os2warp`, `pacbsd`, `pengwin` and `wii_linux`
- **Platform and generic**: `hypr`, `hypr-pixel` (optional wordmark), `linux`, `windows`, `windows-95`, `windows-8`, `windows-11`, `windows-2025`, `macos`

Alternate drawings of covered distros — numbered takes (`arch2`, `artix2`, `macos2`, `void2`, …), older artwork (`fedora_old`, `linuxmint_old`, `ubuntu_old`, …) and retro variants — are wired as name-only presets: they claim no os-release alias, so auto-detection never picks them; select one explicitly with `--logo arch2`.

Distro logos are shown as they were drawn. The artwork comes from fastfetch (see `NOTICE`): its mix of `o`, `+`, `s` and slashes is deliberate shading, so the mark is passed through untouched and only the theme supplies the colour. Art you supply with `--logo-file` is likewise shown cell for cell. The distro logo itself is never replaced by a wordmark unless you ask for one.

`--logo-file <path>` renders your own ASCII artwork cell for cell with the active palette, so a personal logo works without adding it to the catalogue.

</details>

## Data Sources

- `/etc/os-release`, `/proc`, `/sys`, `/proc/stat` for realtime CPU utilization sampled across the collection window
- `nvidia-smi` for NVIDIA GPU utilization; `/sys/class/drm/*/device/gpu_busy_percent` and `gt_perf_status` for AMD and Intel
- `/var/lib/pacman/local`, `/var/lib/dpkg/status`, `rpm -qa`, `/nix/store`, `/opt/homebrew/Cellar` or `/usr/local/Cellar` for package counts
- `/sys/class/power_supply`, `/proc/net/route`, `ip` for network detection, `iw` or `iwconfig` for wireless SSID/signal/speed
- PipeWire/PulseAudio runtime sockets with `wpctl`/`pactl`, and `playerctl` for MPRIS media players
- Environment variables and Hyprland runtime instance directories under `$XDG_RUNTIME_DIR/hypr`; `hyprctl` endpoints such as `splash`, `cursorpos`, `configerrors`, `workspacerules`, `binds`, `globalshortcuts`, `layers` and `getoption`
- GTK settings files under `$XDG_CONFIG_HOME`, and the `date` command for date and time

The binary stays usable outside Hyprland: Hyprland-specific modules degrade to unavailable instead of aborting the run.

## Development

```bash
cargo fmt
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --locked
cargo build --release --locked
```

The release profile enables thin LTO and symbol stripping, producing a compact single binary. A man page lives at `contrib/hyprfetch.1` and ships with releases.

## Packaging

hyprfetch is published on the AUR as [**hyprfetch-git**](https://aur.archlinux.org/packages/hyprfetch-git),
tracking the git `master` branch. Install it with any AUR helper:

```bash
yay -S hyprfetch-git
# or
paru -S hyprfetch-git
```

An Arch packaging template also lives at `contrib/PKGBUILD` for local builds:

```bash
cd contrib
makepkg -si
```

## Roadmap

The earlier open items are done: every usable artwork file is wired into the logo catalogue (430 presets, alternate drawings selectable by name), the ecosystem covers twenty daemon categories with versions, and the workspace history and input modules report their full detail. Only a handful of files stay unwired on purpose: artwork whose stem (`rhel`, `aurora`, `rebornos`, `amazon_linux`, `ultramarine`, `unknown`) is already an os-release alias of a covered distro, the fastfetch logo, and two orphaned `_small` files whose parent drawing does not exist. New ideas are tracked in the changelog's Unreleased section.

## Acknowledgements

The 512 distro artworks under `assets/logos/` come from
[fastfetch](https://github.com/fastfetch-cli/fastfetch) (`src/logo/ascii/`),
which is MIT licensed. They are used unmodified — only the `$1`–`$9` colour
placeholders are stripped when rendering — and each logo was contributed to
that project by its community. hyprfetch adds the palette mapping, the
Hyprland-specific modules and the arcade presentation; the artwork itself is
not ours.

The kitty logo under `assets/icons/` is copied from
[kitty](https://github.com/kovidgoyal/kitty) (`logo/kitty.png`, GPL-3.0) and is
shown inline in kitty's TERMINAL row.

The full attribution and license texts are in [`NOTICE`](NOTICE).


## License

hyprfetch is released under the [GPL-3.0](LICENSE) license.
