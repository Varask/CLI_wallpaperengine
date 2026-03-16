#!/usr/bin/env bash
set -eo pipefail

# ── Colors & symbols ─────────────────────────────────────────────────────────
R='\033[0;31m'  G='\033[0;32m'  Y='\033[0;33m'
C='\033[0;36m'  B='\033[1;34m'  W='\033[1;37m'  D='\033[2m'  N='\033[0m'
OK="${G}✓${N}"  ERR="${R}✗${N}"  WARN="${Y}!${N}"  INFO="${C}·${N}"

BINARY="wpe"
INSTALL_DIR="$HOME/.local/bin"
HYPR_CONF="$HOME/.config/hypr/hyprland.conf"
AUTOSTART_LINE="exec-once = wpe restore"

# ── Helpers ───────────────────────────────────────────────────────────────────
header() {
    local title="  wpe installer  "
    local w=${#title}
    local bar; bar=$(printf '─%.0s' $(seq 1 $w))
    echo
    echo -e "  ${B}╭${bar}╮${N}"
    echo -e "  ${B}│${W}${title}${B}│${N}"
    echo -e "  ${B}╰${bar}╯${N}"
    echo
}

step() { printf "  ${INFO} ${D}%-40s${N}" "$1 ..."; }
ok()   { echo -e " ${OK}  ${D}$*${N}"; }
fail() { echo -e " ${ERR}  ${R}$*${N}"; exit 1; }
warn() { echo -e "\n  ${WARN}  ${Y}$*${N}"; }
info() { echo -e "  ${INFO}  ${D}$*${N}"; }

spin() {
    local pid=$1 msg=$2
    local frames=('⠋' '⠙' '⠹' '⠸' '⠼' '⠴' '⠦' '⠧' '⠇' '⠏')
    printf "  ${C}⠋${N}  ${D}%-38s${N}" "$msg ..."
    while kill -0 "$pid" 2>/dev/null; do
        for f in "${frames[@]}"; do
            printf "\r  ${C}%s${N}  ${D}%-38s${N}" "$f" "$msg ..."
            sleep 0.08
        done
    done
    wait "$pid" && printf "\r  ${OK}  ${D}%-38s${N}\n" "$msg" \
                || { printf "\r  ${ERR}  ${R}%-38s${N}\n" "$msg failed"; exit 1; }
}

prompt() {
    local msg=$1
    echo
    echo -e "  ${B}┌─ ${W}${msg}${B} ─$(printf '─%.0s' $(seq 1 $((38 - ${#msg}))))┐${N}"
    printf   "  ${B}│${N}  Add ${C}wpe restore${N} to Hyprland autostart? ${Y}[y/N]${N} ${B}│${N}\n"
    echo -e  "  ${B}└$(printf '─%.0s' $(seq 1 $((42 - ${#msg}))))┘${N}"
    printf   "  ${W}›${N} "
    read -r reply
}

# ── Main ──────────────────────────────────────────────────────────────────────
header

# 1. Build
cargo build --release 2>/dev/null &
spin $! "Building release binary"

# 2. Install binary
step "Installing to $INSTALL_DIR"
mkdir -p "$INSTALL_DIR"
cp "target/release/$BINARY" "$INSTALL_DIR/" \
    && ok "$INSTALL_DIR/$BINARY" \
    || fail "Copy failed"

# 3. PATH check
if ! echo "$PATH" | tr ':' '\n' | grep -qx "$INSTALL_DIR"; then
    warn "$INSTALL_DIR is not in your PATH"
    info "Add to ~/.bashrc or ~/.zshrc:"
    echo
    echo -e "  ${D}  export PATH=\"\$HOME/.local/bin:\$PATH\"${N}"
    echo
fi

# 4. Hyprland autostart
prompt "Hyprland autostart"
if [[ "$reply" =~ ^[Yy]$ ]]; then
    echo
    if [ ! -f "$HYPR_CONF" ]; then
        warn "$HYPR_CONF not found"
        info "Add manually to your Hyprland config:"
        echo -e "\n  ${D}  $AUTOSTART_LINE${N}\n"
    elif grep -qF "$AUTOSTART_LINE" "$HYPR_CONF"; then
        step "Autostart entry"
        ok "already present"
    else
        step "Adding to $HYPR_CONF"
        printf '\n# wpe: restore wallpapers on login\n%s\n' "$AUTOSTART_LINE" >> "$HYPR_CONF" \
            && ok "done" \
            || fail "Could not write to $HYPR_CONF"
    fi
fi

# 5. Done
echo
echo -e "  ${G}╭────────────────────────────────────────╮${N}"
echo -e "  ${G}│${N}  ${W}Installation complete!${N}                 ${G}│${N}"
echo -e "  ${G}│${N}  Run ${C}wpe --help${N} to get started.         ${G}│${N}"
echo -e "  ${G}╰────────────────────────────────────────╯${N}"
echo
