# Caylin

A minimal Hyprland shell, built from scratch without Quickshell.

The first milestone is intentionally small but useful: a centered notch at the top of the screen showing the active Hyprland workspace and local time. Rust owns the GTK4 layer-shell surface. The layout is split into modules, and the visual settings live in `config/caylin.lua` inside this repository.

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

The notch should appear at the top-center with content like `1  ·  23:08`. It reads `config/caylin.lua` by walking up from the executable, so building inside this repository keeps the configuration next to Caylin.

Edit `config/caylin.lua` to change width, height, colors, spacing, or polling speed. Restart Caylin after changing it.

The optional Go helper still exists for testing a custom label:

```sh
go run ./cmd/caylinctl -text 'hello'
```

The Rust process polls the small runtime status file, so this remains deliberately simple while the design is still settling.

## Start with Hyprland

Add this to the part of your Hyprland startup configuration that runs commands:

```ini
exec-once = /absolute/path/to/Caylin/target/release/caylin
```

Use the path to your own checkout, for example:

```ini
exec-once = env GDK_BACKEND=wayland /home/shell-dev/Caylin/target/release/caylin
```

Build once first:

```sh
cargo build --release
```

## Design direction

Keep the first version calm and small: black surface, soft radius, one useful status line, no panels, and no permanent reserved space. The next sensible additions are click actions, a music/player state, and a small expanded view on hover.
