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
    local title="  wpe uninstaller  "
    local w=${#title}
    local bar; bar=$(printf '─%.0s' $(seq 1 $w))
    echo
    echo -e "  ${R}╭${bar}╮${N}"
    echo -e "  ${R}│${W}${title}${R}│${N}"
    echo -e "  ${R}╰${bar}╯${N}"
    echo
}

step() { printf "  ${INFO} ${D}%-40s${N}" "$1 ..."; }
ok()   { echo -e " ${OK}  ${D}$*${N}"; }
skip() { echo -e " ${D}skipped${N}"; }
fail() { echo -e " ${ERR}  ${R}$*${N}"; exit 1; }
warn() { echo -e "\n  ${WARN}  ${Y}$*${N}\n"; }

prompt() {
    local msg=$1
    echo
    echo -e "  ${R}┌─ ${W}${msg}${R} ─$(printf '─%.0s' $(seq 1 $((35 - ${#msg}))))┐${N}"
    printf   "  ${R}│${N}  Remove ${C}wpe restore${N} from Hyprland config? ${Y}[y/N]${N} ${R}│${N}\n"
    echo -e  "  ${R}└$(printf '─%.0s' $(seq 1 $((45 - ${#msg}))))┘${N}"
    printf   "  ${W}›${N} "
    read -r reply
}

# ── Main ──────────────────────────────────────────────────────────────────────
header

# 1. Remove binary
step "Removing $INSTALL_DIR/$BINARY"
if [ -f "$INSTALL_DIR/$BINARY" ]; then
    rm "$INSTALL_DIR/$BINARY" \
        && ok "removed" \
        || fail "Could not remove binary"
else
    skip
fi

# 2. Remove Hyprland autostart
if [ -f "$HYPR_CONF" ] && grep -qF "$AUTOSTART_LINE" "$HYPR_CONF"; then
    prompt "Hyprland autostart"
    if [[ "$reply" =~ ^[Yy]$ ]]; then
        echo
        step "Cleaning $HYPR_CONF"
        grep -v -F "$AUTOSTART_LINE" "$HYPR_CONF" \
            | grep -v "# wpe: restore wallpapers on login" \
            > "$HYPR_CONF.tmp" \
            && mv "$HYPR_CONF.tmp" "$HYPR_CONF" \
            && ok "removed" \
            || fail "Could not edit $HYPR_CONF"
    else
        echo
        step "Hyprland autostart"
        skip
    fi
fi

# 3. State file hint
STATE_FILE="$HOME/.local/share/wpe/state.json"
if [ -f "$STATE_FILE" ]; then
    warn "Saved state not removed: $STATE_FILE"
    printf "  ${D}  Delete manually if no longer needed.${N}\n\n"
fi

# 4. Done
echo
echo -e "  ${R}╭────────────────────────────────────────╮${N}"
echo -e "  ${R}│${N}  ${W}wpe has been uninstalled.${N}              ${R}│${N}"
echo -e "  ${R}╰────────────────────────────────────────╯${N}"
echo
