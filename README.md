# wpe

> CLI wrapper for [linux-wallpaperengine](https://github.com/Almamu/linux-wallpaperengine) with a terminal UI to visualize your monitor layout and wallpaper configuration.

![Rust](https://img.shields.io/badge/Rust-edition_2024-orange?logo=rust)
![Platform](https://img.shields.io/badge/platform-Linux%20%2F%20Hyprland-blue)
![License](https://img.shields.io/badge/license-MIT-green)

---

## Features

- Apply Wallpaper Engine wallpapers to any screen with a single command
- Persist wallpaper configuration per-screen in a local state file
- Restore all wallpapers on login (Hyprland autostart support)
- Interactive TUI showing your monitor layout and active wallpaper per screen
- Full pass-through of `linux-wallpaperengine` options (fps, scaling, audio, parallax, properties…)

---

## Requirements

| Dependency | Notes |
|---|---|
| [linux-wallpaperengine](https://github.com/Almamu/linux-wallpaperengine) | Must be installed and in `$PATH` |
| Rust 1.93+ | For building from source |
| Hyprland | Required for `wpe ui` (uses `hyprctl monitors`) |
| Steam Workshop wallpapers | Stored in `~/.steam/steam/steamapps/workshop/content/431960/` |

---

## Installation

```bash
git clone https://github.com/Varask/CLI_wallpaperengine.git
cd CLI_wallpaperengine
./install.sh
```

The installer will:
1. Build the release binary with `cargo build --release`
2. Copy it to `~/.local/bin/wpe`
3. Optionally add `exec-once = wpe restore` to your Hyprland config for wallpaper persistence

Make sure `~/.local/bin` is in your `$PATH`:

```bash
# Add to ~/.bashrc or ~/.zshrc if needed
export PATH="$HOME/.local/bin:$PATH"
```

To uninstall:

```bash
./uninstall.sh
```

---

## Usage

```
wpe <COMMAND> [OPTIONS]
```

### `wpe apply` — Apply a wallpaper

```bash
wpe apply <WORKSHOP_ID_OR_PATH> [OPTIONS]
```

**Examples:**

```bash
# Apply by Steam Workshop ID
wpe apply 1845706469

# Target a specific screen
wpe apply 1845706469 --screen DP-1

# With display and audio options
wpe apply 1845706469 --screen DP-1 --fps 30 --scaling fill --silent

# Multiple screens
wpe apply 1845706469 --screen DP-1
wpe apply 2345678901 --screen HDMI-1

# Apply from a local folder path
wpe apply /path/to/wallpaper/folder --screen DP-1

# List customizable properties of a wallpaper
wpe apply 1845706469 --list-props

# Override a property
wpe apply 1845706469 --screen DP-1 --set-prop speed=0.5 --set-prop color=ff0000
```

> When `--screen` is provided, the configuration is saved to `~/.local/share/wpe/state.json` for use with `wpe restore`.

---

### `wpe restore` — Restore saved wallpapers

```bash
wpe restore [--delay <SECONDS>]
```

Re-applies all wallpapers saved in state, spawning `linux-wallpaperengine` in the background for each screen.

**Options:**

| Flag | Default | Description |
|---|---|---|
| `-d, --delay <N>` | `0` | Wait N seconds before restoring (useful for slow compositor startup) |

**Examples:**

```bash
# Restore immediately
wpe restore

# Wait 3 seconds before restoring (Hyprland autostart)
wpe restore --delay 3
```

The installer can automatically add the following line to `~/.config/hypr/hyprland.conf`:

```
exec-once = wpe restore
```

---

### `wpe ui` — Monitor layout TUI

```bash
wpe ui
```

Opens an interactive terminal interface displaying:
- A visual map of your monitors (name, position, resolution, refresh rate)
- Per-monitor wallpaper configuration read from state

**Navigation:**

| Key | Action |
|---|---|
| `←` / `h` | Previous monitor |
| `→` / `l` | Next monitor |
| `q` / `Esc` | Quit |

---

## Options reference — `wpe apply`

### Display

| Flag | Description |
|---|---|
| `--screen <NAME>` | Target screen (e.g. `DP-1`, `HDMI-1`). Saves config to state when set. |
| `--fps <N>` | Frame rate limit |
| `--window <XxYxWxH>` | Run in windowed mode (e.g. `0x0x1920x1080`) |
| `--scaling <MODE>` | `stretch` / `fit` / `fill` / `default` |
| `--clamping <MODE>` | `clamp` / `border` / `repeat` |

### Audio

| Flag | Description |
|---|---|
| `--silent` | Mute wallpaper audio |
| `--volume <N>` | Volume level (0–128) |
| `--no-automute` | Don't mute when other apps play audio |
| `--no-audio-processing` | Disable audio-reactive features |

### Interaction

| Flag | Description |
|---|---|
| `--no-mouse` | Disable mouse interaction |
| `--no-parallax` | Disable parallax effect |

### Fullscreen pause

| Flag | Description |
|---|---|
| `--no-fullscreen-pause` | Don't pause on fullscreen |
| `--fullscreen-pause-only-active` | (Wayland) Pause only when fullscreen window is active |
| `--fullscreen-pause-ignore-appid <ID>` | (Wayland) Ignore fullscreen windows with this `app_id` |

### Properties

| Flag | Description |
|---|---|
| `--list-props` | List customizable properties of the wallpaper, then exit |
| `--set-prop <NAME=VALUE>` | Override a property (repeatable) |

### Misc

| Flag | Description |
|---|---|
| `--assets-dir <PATH>` | Custom assets directory |
| `--screenshot <FILE>` | Save a screenshot (PNG / JPEG / BMP) |

---

## State file

Configurations are persisted in `~/.local/share/wpe/state.json` (one entry per screen name).

```json
{
  "DP-1": {
    "wallpaper": "1845706469",
    "fps": 30,
    "silent": false,
    "volume": null,
    "scaling": "fill",
    "clamping": null,
    "no_mouse": false,
    "no_parallax": false,
    "no_fullscreen_pause": false,
    "no_audio_processing": false,
    "no_automute": false
  },
  "HDMI-1": {
    "wallpaper": "2345678901",
    "fps": null,
    "silent": true,
    "volume": null,
    "scaling": null,
    "clamping": null,
    "no_mouse": false,
    "no_parallax": false,
    "no_fullscreen_pause": false,
    "no_audio_processing": false,
    "no_automute": false
  }
}
```

> The state file is created automatically on first `wpe apply --screen ...`. You can edit it manually.

---

## Project structure

```
wpe/
├── src/
│   ├── main.rs          # CLI entry point and subcommand dispatch
│   ├── apply.rs         # wpe apply — builds and spawns linux-wallpaperengine
│   ├── monitors.rs      # Reads monitor list via hyprctl monitors -j
│   ├── state.rs         # Load/save state.json
│   ├── ui.rs            # Ratatui TUI (monitor layout + wallpaper info)
│   └── wallpapers.rs    # Lists installed wallpapers from Steam Workshop dir
├── install.sh
├── uninstall.sh
├── Cargo.toml
└── README.md
```

---

## Build from source

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run directly
cargo run -- apply 1845706469 --screen DP-1
```

---

## Dependencies

| Crate | Purpose |
|---|---|
| `clap` | Argument parsing (derive API) |
| `anyhow` | Error handling |
| `serde` / `serde_json` | State file serialization |
| `ratatui` | Terminal UI |
| `crossterm` | Cross-platform terminal backend |
