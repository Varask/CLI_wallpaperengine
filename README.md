# wpe

CLI wrapper for [linux-wallpaperengine](https://github.com/Almamu/linux-wallpaperengine) with a terminal UI to visualize your monitor layout and wallpaper configuration.

## Requirements

- [linux-wallpaperengine](https://github.com/Almamu/linux-wallpaperengine) installed and in `$PATH`
- Hyprland (for `wpe ui` — uses `hyprctl monitors`)
- Rust 1.93+

## Installation

```bash
./install.sh
```

The script:
1. Builds the release binary with `cargo build --release`
2. Installs it to `~/.local/bin/wpe`
3. Optionally adds `exec-once = wpe restore` to your Hyprland config for wallpaper persistence across sessions

To uninstall:

```bash
./uninstall.sh
```

## Usage

### Apply a wallpaper

```bash
wpe apply <WORKSHOP_ID_OR_PATH> [OPTIONS]
```

```bash
# Basic
wpe apply 1845706469

# Target a specific screen
wpe apply 1845706469 --screen DP-1

# With options
wpe apply 1845706469 --screen DP-1 --fps 30 --silent --scaling fill

# Multiple screens — run once per screen
wpe apply 1845706469 --screen DP-1
wpe apply 2345678901 --screen HDMI-1
```

Each `wpe apply ... --screen <name>` call saves the configuration to `~/.local/share/wpe/state.json`.

### Restore wallpapers (session persistence)

```bash
wpe restore
```

Re-applies all wallpapers saved in state, spawning `linux-wallpaperengine` in the background for each screen. Intended for autostart — the installer can add it to Hyprland automatically.

### Monitor UI

```bash
wpe ui
```

Displays a TUI with:
- A visual map of your monitors (position, resolution, refresh rate)
- Per-monitor wallpaper configuration read from state

Navigation: `← →` or `h/l` to switch monitor, `q` / `Esc` to quit.

## Options

### `wpe apply`

| Flag | Description |
|------|-------------|
| `--screen <NAME>` | Target screen (e.g. `DP-1`, `HDMI-1`) |
| `--fps <N>` | Frame rate limit |
| `--window <XxYxWxH>` | Run in windowed mode (e.g. `0x0x1920x1080`) |
| `--scaling <MODE>` | `stretch` / `fit` / `fill` / `default` |
| `--clamping <MODE>` | `clamp` / `border` / `repeat` |
| `--silent` | Mute audio |
| `--volume <N>` | Volume level (0–128) |
| `--no-automute` | Don't mute when other apps play audio |
| `--no-audio-processing` | Disable audio-reactive features |
| `--no-mouse` | Disable mouse interaction |
| `--no-parallax` | Disable parallax effect |
| `--no-fullscreen-pause` | Don't pause on fullscreen |
| `--fullscreen-pause-only-active` | (Wayland) Pause only when fullscreen window is active |
| `--fullscreen-pause-ignore-appid <ID>` | (Wayland) Ignore fullscreen windows with this app_id |
| `--list-props` | List customizable properties of the wallpaper |
| `--set-prop <NAME=VALUE>` | Override a property (repeatable) |
| `--assets-dir <PATH>` | Custom assets directory |
| `--screenshot <FILE>` | Save a screenshot (PNG / JPEG / BMP) |

## State

Configurations are persisted in `~/.local/share/wpe/state.json` (one entry per screen name). Example:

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
  }
}
```
