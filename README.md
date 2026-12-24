# Swara

Native Linux audio control application written in Rust with GPUI. Swara is
inspired by pavucontrol and designed for Caelestia Shell and Hyprland.

> Status: Phase 5. The GPUI UI is backed by a pure-Rust PulseAudio
> protocol client over `pipewire-pulse`, with background workers, live device,
> stream, and routing updates, keyboard shortcuts, and desktop integration.

## Goals

- Manage output and input audio devices.
- Control volume and mute state per device and per application stream.
- Route application streams to a different output device.
- Reflect device and stream changes in real time.
- Keep the interface lightweight, modern, and consistent with Caelestia Shell.

## Planned Stack

| Layer            | Technology                                  |
| ---------------- | ------------------------------------------- |
| Language         | Rust                                        |
| UI               | GPUI                                        |
| Audio server     | PipeWire                                    |
| Audio interface  | PulseAudio protocol via `pipewire-pulse`    |
| Async runtime    | GPUI executor, std threads, `async-channel`  |
| Serialization    | Serde                                       |
| Logging          | tracing                                     |
| Build            | Cargo                                       |

## Documentation

- [Product Requirements](docs/PRD.md) — scope, UI direction, architecture, roadmap.
- [Agent Guidelines](AGENTS.md) — engineering and contribution rules.
- [Changelog](CHANGELOG.md) — notable changes by release.

## Prerequisites

- Linux with a Wayland or X11 session and a Vulkan-capable GPU driver.
- Stable Rust toolchain with `rustfmt` and `clippy` (install via rustup).
- GPUI build dependencies. On Debian/Ubuntu:

```bash
sudo apt-get install -y \
  libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libx11-dev libxcb1-dev libxcb-xkb-dev libxcb-render0-dev \
  libxcb-shape0-dev libxcb-xfixes0-dev libfontconfig1-dev \
  libfreetype6-dev libvulkan-dev libegl1-mesa-dev pkg-config
```

- PipeWire and the `pipewire-pulse` compatibility server. On systems using
  user services, confirm both are active (`systemctl --user status pipewire
  pipewire-pulse`).

## Build and Run

```bash
cargo build
cargo run
```

`cargo run` opens the Swara GPUI window and connects to the real audio server
through `pipewire-pulse`. It lists output devices, input devices, and playback
streams, and applies volume, mute, default-device, and stream-routing changes
directly to PipeWire/PulseAudio. Audio backend work runs on a worker thread, and
PulseAudio subscription events refresh the UI automatically when devices,
streams, defaults, or routing change. If the connection fails, the error banner
shows a **Retry** action that reconnects and reloads the snapshot while the
event listener retries in the background.

### Keyboard shortcuts

| Action                | Shortcut                                   |
| --------------------- | ------------------------------------------ |
| Switch tab            | `Ctrl+1` Playback, `Ctrl+2` Recording, `Ctrl+3` Devices, `Ctrl+4` Settings |
| Cycle tabs            | `Ctrl+Tab`, `Ctrl+Shift+Tab`               |
| Refresh audio state   | `Ctrl+R` or `F5`                           |
| Quit                  | `Ctrl+Q`                                   |

Shortcuts apply while the Swara window is focused.

## Desktop Integration

Install Swara for the current user together with its desktop entry and
scalable icon:

```bash
cargo build --release
install -Dm755 target/release/swara ~/.local/bin/swara
install -Dm644 assets/swara.desktop ~/.local/share/applications/swara.desktop
install -Dm644 assets/swara.svg ~/.local/share/icons/hicolor/scalable/apps/swara.svg
update-desktop-database ~/.local/share/applications
gtk-update-icon-cache -f -t ~/.local/share/icons/hicolor
```

Ensure `~/.local/bin` is on `PATH`, then launch Swara from Caelestia Shell or
another application launcher, or run `gtk-launch swara`. The entry uses
`StartupWMClass=swara`, matching the Wayland `app_id` set by Swara. No root
privileges are required. Validate changes to the desktop entry with
`desktop-file-validate assets/swara.desktop`.

## Development Checks

CI runs formatting, linting, tests, and builds for every push and pull
request. Run the same checks locally:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo build --workspace --locked
```

## Troubleshooting

- **Build fails on Linux libraries:** install the GPUI development packages
  listed in [Prerequisites](#prerequisites), then rerun `cargo build`.
- **Window fails to open:** confirm `WAYLAND_DISPLAY` or `DISPLAY` is set and
  the Vulkan driver works (`vulkaninfo --summary`).
- **Audio backend unavailable:** confirm PipeWire and `pipewire-pulse` are
  running (`systemctl --user status pipewire pipewire-pulse`) and that
  `PULSE_SERVER` or `XDG_RUNTIME_DIR` points at the active PulseAudio socket.
  Start the server, then press **Retry** in the error banner.
- **No audio devices listed:** confirm `pactl info` and `pactl list short
  sinks` succeed in the same environment where Swara runs. Devices added later
  refresh automatically; press **Retry** after an audio server restart.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before
opening a pull request, and follow the
[Code of Conduct](CODE_OF_CONDUCT.md).

Report security vulnerabilities privately as described in
[SECURITY.md](SECURITY.md).

## License

Swara is dual-licensed under your choice of:

- [MIT License](LICENSE-MIT)
- [Apache License 2.0](LICENSE-APACHE)

## Roadmap

See [docs/PRD.md](docs/PRD.md) for phases, requirements, and acceptance
criteria.
