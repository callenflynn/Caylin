# Caylin agent instructions

## Product identity

Caylin is a small, native Wayland shell for Hyprland. Its visual identity is quiet, precise, and minimal. The top notch is the primary surface. It should feel intentional even when it shows only one short line of information.

Caylin is not a desktop environment, a full panel, or a collection of unrelated utilities. Every feature must earn its place by being useful, easy to understand, and visually consistent with the small top-center surface.

The product should communicate three qualities:

1. Calm: no visual noise, no excessive decoration, no information overload.
2. Precise: consistent dimensions, spacing, typography, color, and motion.
3. Useful: the notch should expose concise live information and provide a clear path to actions when expanded.

Do not describe or compare Caylin to other named shells, products, operating systems, or commercial interfaces in code comments, generated documentation, prompts, commit messages, or user-facing copy. Describe the intended qualities directly.

## Non-negotiable technology boundaries

Use Rust for the native shell process, GTK4, Wayland layer-shell, Hyprland IPC integration, UI state, rendering behavior, command-line operations, and future interactive surfaces.

Use Lua only for Hyprland configuration and Caylin’s repository-local Hyprland integration. Do not use Lua as the UI implementation language.

Shell scripts are allowed for build, install, packaging, and developer convenience. Shell scripts must be short, readable, POSIX-friendly where practical, and safe to run more than once.

Do not add Quickshell or another shell framework. Do not replace the native Rust layer-shell surface with a web view, Electron, a browser, or a QML runtime.

Prefer the standard library and existing dependencies. Add a dependency only when it removes meaningful complexity or enables a core capability. Explain the reason in the pull request or commit message.

## Repository structure

Keep the repository organized around clear responsibilities:

```text
Caylin/
├── AGENTS.md
├── Cargo.toml
├── Cargo.lock
├── README.md
├── build.sh
├── config/
│   └── caylin.lua          # shipped default template
├── hyprland/
│   └── caylin.lua
└── src/
    ├── main.rs
    ├── config.rs
    ├── hyprland.rs
    ├── installer.rs
    └── ui.rs
```

Keep Rust modules focused:

- `main.rs` bootstraps the process, loads configuration, applies environment defaults, and starts GTK.
- `config.rs` loads and validates user-facing Lua settings.
- `installer.rs` detects and safely updates the user’s Hyprland Lua configuration.
- `hyprland.rs` reads Hyprland state and exposes small typed values to the UI.
- `ui.rs` owns the GTK4 layer-shell window, widget tree, CSS, and main-loop updates.
- `config/caylin.lua` contains the shipped default settings template; user settings belong in `$XDG_CONFIG_HOME/caylin/caylin.lua` or `$HOME/.config/caylin/caylin.lua`.
- `hyprland/caylin.lua` contains the repository-owned Hyprland Lua integration.

Do not put all behavior into `main.rs`. If a file starts accumulating unrelated responsibilities, split it before adding more features.

## Visual direction

### Surface

The default surface is a compact, top-center notch. Its upper edge is flat and its lower corners are rounded so it reads as a surface emerging from the top edge, not as a generic floating GTK capsule.

The layer-shell window behind the notch must be fully transparent. A visible square or white rectangle around the rounded surface is a defect.

Default geometry should remain compact:

- Width: approximately 220–260 logical pixels for the collapsed state.
- Height: approximately 32–38 logical pixels for the collapsed state.
- Top margin: approximately 2–6 logical pixels.
- Lower corner radius: approximately half the collapsed height.
- Horizontal padding: approximately 14–20 logical pixels.
- Border: one subtle pixel, not a bright outline.

Make dimensions configurable through `config/caylin.lua`. Avoid hard-coding visual decisions in multiple Rust files.

### Color

The default palette is near-black and neutral:

- Background: near-black, such as `#090909` or `#0b0b0b`.
- Border: dark gray with very low contrast, such as `#292929`.
- Primary text: soft white, such as `#f2f2f2`.
- Secondary text: muted gray, such as `#9b9b9b`.
- Accent: use sparingly and only to communicate state.

Do not use a white background around the notch. Do not use gradients, glossy effects, heavy shadows, noisy textures, or decorative borders by default.

A color should have a job. If a color does not communicate state, hierarchy, focus, or interaction, remove it.

### Typography

Use one clean sans-serif family available on the system. The collapsed notch should use a compact medium or semibold weight, never an oversized headline weight.

Text must be:

- Short enough to scan instantly.
- Vertically centered.
- High enough contrast to remain legible on a dark surface.
- Stable in width where possible, so the notch does not jump during normal updates.

Use text symbols only when they are broadly available. Do not rely on a private icon font unless the project explicitly adds and documents that font.

### Information density

The collapsed notch should display one primary status line. The first useful status is:

```text
workspace  ·  HH:MM
```

The next useful collapsed states may include:

- Active workspace and focused application.
- Current media title, truncated safely.
- Audio volume or mute state when it changes.
- Notification count when nonzero.
- Battery state on portable devices.

Do not show every status value at once. The notch is not a dashboard in its collapsed state.

## Interaction model

The notch should be passive by default and must not steal keyboard focus. It should not block normal window interaction unless an explicit expanded surface is open.

Future interactions should follow this model:

- Hover may reveal that the notch is interactive, but should not cause constant movement.
- Left click can open a small expanded status surface.
- Middle click should not perform an action unless explicitly configured.
- Right click may open a compact context menu only after the primary interaction is stable.
- Escape closes an expanded surface.
- Clicking outside an expanded surface closes it.
- Keyboard focus is allowed only for an explicitly opened interactive surface.

Every interaction needs a visible result. Avoid invisible click zones and undocumented shortcuts.

The collapsed notch must remain useful even when no expanded surface is open.

## Motion and transitions

Motion must be short, subtle, and purposeful. Prefer opacity and size changes over bouncing, elastic, or decorative animation.

Rules:

- Do not animate on every polling tick.
- Do not animate the clock every minute.
- Do not continuously pulse the notch.
- Do not use motion to compensate for unclear hierarchy.
- Keep transitions short enough that the shell feels immediate.
- Respect reduced-motion preferences if they are available through the chosen toolkit path.

A state change may animate once. A stable state should remain visually still.

## Layer-shell behavior

The notch belongs on the top layer and should be centered horizontally. The default collapsed notch reserves a compact top safe band equal to its height plus a small top gap. This prevents overlap while keeping the lost space small. Subtract Hyprland’s `general:gaps_out` from the requested exclusive zone so the compositor’s outer gap is not stacked on top of the notch reservation. Leave a small configurable safety gap. A floating mode may disable this explicitly through configuration. Layer-shell exclusive zones are edge bands, not island-shaped holes, so do not pretend that a compositor-independent exclusive zone can reserve only the center pixels.

The window must:

- Use GTK4 layer-shell initialization before presentation.
- Use the top layer.
- Request an exclusive zone for the compact safe band by default.
- Anchor to the top edge.
- Avoid keyboard focus while collapsed.
- Use a transparent window background.
- Avoid accidental input capture when collapsed.
- Work on Wayland through Hyprland.

Test the surface on more than one monitor when monitor support is added. Do not assume the first monitor is always the intended target.

## Renderer policy

Caylin defaults to the GTK Cairo renderer because the notch is small and reliability is more important than GPU rendering for the first milestone. This avoids unnecessary Vulkan probing on systems without a usable Vulkan instance.

The renderer must be configurable through Lua, with Cairo remaining the safe default. Set the renderer before GTK application initialization. Respect an explicitly supplied `GSK_RENDERER` environment variable instead of overwriting it.

Do not make Vulkan a required dependency. A missing Vulkan instance must not prevent the basic notch from starting.

## Hyprland Lua integration

Current Hyprland Lua configuration uses the `hl` API. Do not put legacy hyprlang assignments such as this inside a Lua file:

```lua
exec-once = "..."
```

Use the current event and command API instead:

```lua
hl.on("hyprland.start", function()
    hl.exec_cmd("...")
end)
```

The repository-owned integration must remain at:

```text
hyprland/caylin.lua
```

The user’s compositor configuration is normally at:

```text
$XDG_CONFIG_HOME/hypr/hyprland.lua
```

or:

```text
$HOME/.config/hypr/hyprland.lua
```

Caylin may automatically install its integration only when the target Lua file already exists. It must not create a new compositor configuration on its own. It must not modify legacy `hyprland.conf` unless the user explicitly invokes a separate installer for that format.

The automatic installer must:

1. Resolve `XDG_CONFIG_HOME` first.
2. Fall back to `$HOME/.config`.
3. Read the existing Lua file before writing.
4. Detect an existing Caylin integration marker.
5. Avoid duplicate blocks.
6. Migrate the earlier unsafe `loadfile(...)()` line to a safe loader.
7. Remove `hl.config({ autogenerated = true })` when it is clearly the default warning marker.
8. Preserve the rest of the user’s file.
9. Print a concise message when it changes the file.
10. Do nothing when the target file does not exist.
11. Support `CAYLIN_AUTO_INSTALL=0` as an opt-out.

A safe loader must check the result of `loadfile` before calling it. Never write a bare call that can invoke `nil`.

## Configuration policy

Keep the shipped settings template in `config/caylin.lua`, but keep user-edited settings in `$XDG_CONFIG_HOME/caylin/caylin.lua` or `$HOME/.config/caylin/caylin.lua`. Use clear lowercase snake_case keys. Every setting needs a sensible default in Rust.

A missing config file must not prevent Caylin from starting. A malformed config file should produce a concise diagnostic and fall back to defaults.

Do not make the user edit Rust to change:

- Width.
- Height.
- Top margin.
- Colors.
- Font size or weight.
- Poll interval.
- The small safe gap beneath the notch.
- Renderer selection.
- Future feature toggles.

Do not store machine-specific absolute paths in the visual config. Repository paths belong in the integration layer or are derived from the user’s environment.

## Status and IPC policy

Prefer Hyprland’s existing IPC and CLI interfaces for the first implementation. Polling a small amount of state at a modest interval is acceptable for the initial notch, but avoid spawning expensive commands for every widget on every tick.

Keep status collection separate from widget rendering. The UI should receive a small typed status value rather than knowing how to call `hyprctl`.

When a command fails:

- Use a stable fallback value.
- Do not crash the shell.
- Do not spam the terminal every polling tick.
- Avoid replacing a valid previous value with a visually disruptive error string.

Future IPC commands should be explicit and documented. Never expose arbitrary shell execution through an unauthenticated or undocumented socket.

## Error handling

Startup errors should be actionable and short. Include the relevant path or dependency name.

The shell should degrade gracefully when:

- `hyprctl` is unavailable.
- The active workspace query fails.
- The user starts Caylin outside Wayland.
- The Lua config is missing or malformed.
- The Hyprland Lua file is missing.
- Vulkan is unavailable.
- The configured font is not installed.
- A runtime status file is unreadable.

Do not hide errors that prevent the shell from starting. Do not flood the user with repeated identical errors.

## Testing requirements

Before committing Rust changes:

```sh
cargo fmt --all
cargo check
```

Before committing Lua changes:

- Check that the file uses current `hl.*` APIs.
- Check that all `loadfile` results are tested before invocation.
- Check that no legacy `exec-once =` assignment appears in Lua.
- Run a Lua syntax checker when available.

Test installation twice. The second run must report that Caylin is already installed or make no file change.

Test migration from the old unsafe block. Confirm that the autogenerated warning marker is removed without changing unrelated lines.

Run `git diff --check` before committing.

If system GTK libraries are unavailable in the development environment, report that limitation clearly. Do not claim a successful full Rust build based only on formatting.

## Build and runtime commands

The canonical installation path is `./install.sh`. It selects the stable Rust toolchain explicitly when `rustup` is present, builds the release binary, installs it to `~/.local/bin` by default, adds that directory to the user shell PATH without duplication, copies the repository-owned Hyprland module to `~/.config/caylin/hyprland.lua`, and adds a safe loader to an existing Hyprland Lua config. It must remain safe to run repeatedly.

Support `CAYLIN_BIN_DIR` for the install destination and `CAYLIN_BIN` for the executable path used by the installed Hyprland module.

The normal development flow is:

```sh
cargo run --release
```

The normal release flow is:

```sh
cargo build --release
./target/release/caylin
```


Do not require `sudo` to run Caylin. Do not run the GTK process as root.

## Debug bundles

Keep `caylin debug screenshot` independent from GTK startup. It must run before creating the application so it can diagnose shell startup and geometry problems.

Write bundles under `$XDG_STATE_HOME/caylin/debug/<timestamp>/`, falling back to `$HOME/.local/state/caylin/debug/<timestamp>/`. Support `CAYLIN_DEBUG_DIR` as an explicit override.

Each bundle should contain a full-screen screenshot when `grim` is available, a main Caylin log, and a screenshot-command log. Capture enough context to diagnose spacing: monitor geometry, active workspace, outer and inner Hyprland gaps, layer data, Wayland display variables, and renderer variables.

The command must print the bundle path and must still create useful logs when `grim` is missing or Hyprland commands fail.

## Commit and change discipline

Keep commits focused. Prefer commit messages such as:

- `feat: add workspace status to notch`
- `fix: make layer window transparent`
- `fix: migrate hyprland lua loader`
- `refactor: split status collection from ui`

Avoid mixing visual redesign, dependency upgrades, and unrelated refactors in one commit.

Do not add generated build outputs, runtime sockets, temporary status files, or user-specific paths to Git.

Preserve the user’s visual direction when implementing new features. If a proposed feature needs a large panel, many icons, bright colors, or constant animation, treat it as an expanded mode rather than changing the collapsed notch.

## Definition of done for a UI change

A UI change is complete only when:

- The collapsed notch remains visually calm.
- The layer-shell window has no visible square background.
- Text remains legible at the configured size.
- The feature has a clear purpose.
- The feature does not steal focus unexpectedly.
- Configuration remains user-editable.
- The implementation is split into the correct module.
- The fallback state is defined.
- The relevant build or formatting checks have run.
- The README is updated when user steps change.
