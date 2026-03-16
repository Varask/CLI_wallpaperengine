# CLI_wallpaperengine

CLI Rust tool to manage and control animated wallpapers via `linux-wallpaperengine`.

## Project Goal

Provide a terminal interface to browse, apply, and manage Wallpaper Engine wallpapers on Linux using `linux-wallpaperengine` as the backend.

## Tech Stack

- **Language**: Rust (edition 2024)
- **Build**: `cargo build` / `cargo run`
- **Backend**: `linux-wallpaperengine` binary (must be installed separately)
- **Platform**: Linux (Arch Linux, Hyprland WM)

## Project Structure

```
CLI_wallpaperengine/
├── CLAUDE.md
├── Cargo.toml
├── Cargo.lock
└── src/
    └── main.rs
```

## Build & Run

```bash
# Build
cargo build

# Build release
cargo build --release

# Run
cargo run -- [args]

# Run tests
cargo test
```

## Development Guidelines

- Keep the CLI interface simple and composable (Unix philosophy)
- Prefer `clap` for argument parsing
- Use `std::process::Command` to spawn `linux-wallpaperengine`
- Handle errors explicitly with `anyhow` or `thiserror`
- No unwrap() in production paths — propagate errors properly

## linux-wallpaperengine Integration

The binary wraps calls to `linux-wallpaperengine`. Expected usage:

```bash
linux-wallpaperengine --screen-root <SCREEN> <WALLPAPER_ID_OR_PATH>
```

Wallpapers are typically stored in the Steam Workshop directory:
`~/.steam/steam/steamapps/workshop/content/431960/`

## Key Dependencies to Add (as needed)

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
anyhow = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

## Git

- Branch: `master`
- Commit messages: short imperative (e.g. `add wallpaper list command`)
