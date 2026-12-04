# atenuador

English | [Español](README.es.md)

A screen dimmer for Linux and Wayland, controlled from the system tray. It
adds a translucent black overlay that lets pointer events pass through, with
opacity levels from 30 to 80%.

## Requirements

- A Wayland compositor providing `wlr-layer-shell`, `wp_viewporter`,
  `wp_single_pixel_buffer`, and `wl_compositor` version 4. Designed for KDE
  Plasma/KWin; protocol availability depends on the compositor.
- A StatusNotifierItem-compatible tray and a session D-Bus.
- A current Rust toolchain and Cargo. Locked dependencies declare requirements
  up to Rust 1.89; builds have been checked with Rust 1.100.
- A C compiler, `pkg-config`, and Wayland development libraries (`wayland` on
  Arch Linux or `libwayland-dev` on Debian/Ubuntu).

## Build and install

```sh
cargo build --release --locked
install -d "$HOME/.local/bin"
install -m 755 target/release/atenuador "$HOME/.local/bin/atenuador"
```

Alternatively, run `./install.sh` to build in release mode and install into
`~/.local/bin`. Set `DEST_DIR=/path ./install.sh` to choose another destination.
Make sure the destination is on your `PATH`.

## Usage

Run `atenuador` inside your Wayland session:

- Left-click the tray icon to enable or disable dimming.
- Open its context menu to choose 30, 40, 50, 60, 70, or 80% opacity, or quit.
- The overlay starts disabled, with 30% selected.

To start it with Plasma, add the installed executable to your session's
autostart settings. Tray labels are currently in Spanish.

## How it works and limitations

The surface uses the `Overlay` layer, an empty input region, and no keyboard
focus. A single black pixel with alpha is scaled using `wp_viewporter`. The
main loop waits for Wayland and tray events with `poll()`.

This is visual dimming: it does not change the monitor's backlight or guarantee
energy savings. It creates one surface on the output chosen by the compositor;
covering every monitor is not implemented. This version does not support X11.

The application does not implement Internet connections, telemetry, or persistent
settings. Its icon is generated in memory; no external images are bundled.

## License

The project's own code is licensed under the [MIT License](LICENSE).
Dependencies retain their own licenses; see
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
