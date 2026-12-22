# CamUtils

A client-side camera utility mod for **Horizon (Minecraft 26.3 in Rust)** built as a sandboxed WebAssembly `.hmod` (`id = "cam_utils"`). It lets you zoom in smoothly with the mouse wheel and detach the camera to fly around without moving your player.

## What It Does

### Zoom
- **Hold or Toggle Zoom:** Press or hold the zoom key (`Z` by default) to zoom in using optical tangent FOV scaling up to `100×`.
- **Scroll Zoom:** Scroll the mouse wheel while zoomed to adjust magnification between your configured min and max bounds, with an option to remember the last scrolled zoom level.
- **Transitions & Turning:** Configure separate zoom-in and zoom-out durations and easing curves (`Instant`, `Linear`, `Ease Out`, `Smooth`, `Sine`), plus a relative turning sensitivity slider (`0%`–`100%`).
- **HUD & Hand Visibility:** Hand/held items and the HUD remain visible while zooming by default, with optional toggles to hide either while zoomed.

### Freecam
- **Detached Camera Flight:** Toggle freecam (`F4` by default) to move the camera independently while your player stays in place and remains rendered.
- **Vanilla Keybind Sync:** Follows your rebound vanilla movement, jump, sneak, and sprint bindings.
- **Flight & Physics Options:** Switch between `Horizontal + Vertical` and `Camera-Relative` flight, adjust base speed (`0.05×`–`8.0×` via settings or mouse wheel), vertical speed scale, sprint multiplier, movement inertia, and noclip (with swept collision checks when noclip is off).
- **Safety Auto-Exit:** Automatically exits freecam if your player takes damage, dies, or leaves the world.

## Default Controls

Rebindable under **Options → Controls → CamUtils**:

| Action | Default Key | Notes |
| --- | --- | --- |
| Zoom | `Z` | Hold or toggle depending on `Zoom Mode`; scroll wheel zooms while active |
| Freecam | `F4` | Toggles freecam; scroll wheel adjusts flight speed while active |
| Toggle Freecam Noclip | `F6` | Toggles wall collision in freecam |
| Reset Freecam Speed | `F7` | Resets freecam speed to `1.00×` |

## Configuration

Available in-game under **Options → Mods → CamUtils**, organized into **Zoom** and **Freecam** sections.

## Installation

1. Download `cam_utils.hmod` from Releases or CI artifacts (or build it from source).
2. Place `cam_utils.hmod` into your Horizon instance's `horizon-mods/` folder.
3. Launch Horizon—this mod is strictly client-side and works in singleplayer and on servers without a server-side install.

## Building from Source

Requires Rust and `cargo-horizon-mod`:

```bash
cargo horizon-mod build --wasm && cargo test
```

The packaged mod is written to `target/horizon-mod/cam_utils.hmod`.

## Credits & Inspiration

Inspired by two classic Minecraft camera mods:
- **[Zoomify](https://modrinth.com/mod/zoomify)** on Modrinth
- **[Freecam](https://modrinth.com/mod/freecam)** on Modrinth

## License

MIT