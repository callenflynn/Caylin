#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
BIN_DIR="${CAYLIN_BIN_DIR:-$HOME/.local/bin}"
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
CAYLIN_CONFIG_DIR="$CONFIG_HOME/caylin"
HYPR_CONFIG="$CONFIG_HOME/hypr/hyprland.lua"
PATH_MARKER="# Caylin adds its user-local binary directory"
HYPR_MARKER="-- this is necessary for caylin"
HYPR_BLOCK="local caylin_path = os.getenv(\"HOME\") .. \"/.config/caylin/hyprland.lua\"
local caylin_config = loadfile(caylin_path)
if caylin_config then
    caylin_config()
else
    print(\"Caylin: could not load \" .. caylin_path)
end"

printf 'Building Caylin...\n'
cd "$ROOT_DIR"
if command -v rustup >/dev/null 2>&1; then
    rustup toolchain install stable --profile minimal
    cargo +stable build --release
else
    cargo build --release
fi

mkdir -p "$BIN_DIR" "$CAYLIN_CONFIG_DIR"
install -m 0755 "$ROOT_DIR/target/release/caylin" "$BIN_DIR/caylin"
install -m 0644 "$ROOT_DIR/hyprland/caylin.lua" "$CAYLIN_CONFIG_DIR/hyprland.lua"
if [ -e "$CAYLIN_CONFIG_DIR/caylin.lua" ]; then
    printf 'Settings already exist: %s\n' "$CAYLIN_CONFIG_DIR/caylin.lua"
else
    install -m 0644 "$ROOT_DIR/config/caylin.lua" "$CAYLIN_CONFIG_DIR/caylin.lua"
    printf 'Installed settings: %s\n' "$CAYLIN_CONFIG_DIR/caylin.lua"
fi
printf 'Installed: %s\n' "$BIN_DIR/caylin"
printf 'Installed Hyprland module: %s\n' "$CAYLIN_CONFIG_DIR/hyprland.lua"

shell_name="$(basename "${SHELL:-sh}")"
case "$shell_name" in
    zsh) shell_rc="${ZDOTDIR:-$HOME}/.zshrc" ;;
    bash) shell_rc="${BASH_ENV:-$HOME/.bashrc}" ;;
    fish) shell_rc="${XDG_CONFIG_HOME:-$HOME/.config}/fish/config.fish" ;;
    *) shell_rc="" ;;
esac

if [ -n "$shell_rc" ]; then
    mkdir -p "$(dirname "$shell_rc")"
    touch "$shell_rc"
    if ! grep -Fq "$BIN_DIR" "$shell_rc" 2>/dev/null; then
        {
            printf '\n%s\n' "$PATH_MARKER"
            if [ "$shell_name" = fish ]; then
                printf 'fish_add_path "%s"\n' "$BIN_DIR"
            else
                printf 'export PATH="%s:$PATH"\n' "$BIN_DIR"
            fi
        } >> "$shell_rc"
        printf 'Added %s to %s\n' "$BIN_DIR" "$shell_rc"
    else
        printf 'PATH already configured in %s\n' "$shell_rc"
    fi
else
    printf 'Add this directory to your shell PATH: %s\n' "$BIN_DIR"
fi

if [ -f "$HYPR_CONFIG" ]; then
    if grep -Fq "$HYPR_MARKER" "$HYPR_CONFIG"; then
        printf 'Hyprland already contains the Caylin integration marker.\n'
    else
        {
            printf '\n\n%s\n' "$HYPR_MARKER"
            printf '%s\n' "$HYPR_BLOCK"
        } >> "$HYPR_CONFIG"
        printf 'Added Caylin to %s\n' "$HYPR_CONFIG"
    fi
else
    printf 'Hyprland Lua config not found; install it later with: %s\n' "$HYPR_CONFIG"
fi

printf '\nCaylin is installed. Open a new shell or run:\n  export PATH="%s:$PATH"\n  caylin\n' "$BIN_DIR"
