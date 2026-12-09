# Caylin

A minimal Hyprland shell, built from scratch without Quickshell.

The first milestone is intentionally tiny: a centered black notch at the top of the screen. Rust owns the real GTK4 layer-shell surface. A small Go helper writes the text shown inside it, so the project has a clean place for future widgets without adding a large framework yet.

## Dependencies

On Arch Linux:

```sh
sudo pacman -S --needed rust gtk4 gtk4-layer-shell
```

On Debian/Ubuntu, install the equivalent development packages:

```sh
sudo apt install cargo rustc libgtk-4-dev libgtk4-layer-shell-dev pkg-config
```

You also need a working Wayland/Hyprland session.

## Run it

From the repository root:

```sh
cargo run --release
```

The notch should appear at the top-center. In another terminal, update its label:

```sh
go run ./cmd/caylinctl -text 'hello'
```

The Rust process polls the small runtime status file, so this remains deliberately simple while the design is still settling.

## Start with Hyprland

Add this to `~/.config/hypr/hyprland.conf`:

```ini
exec-once = /absolute/path/to/Caylin/target/release/caylin
```

Build once first:

```sh
cargo build --release
```

## Design direction

Keep the first version calm and small: black surface, soft radius, one label, no panels, no permanent reserved space. Next sensible additions are a clock, workspace state from Hyprland's IPC, and a config file for colors/width.
