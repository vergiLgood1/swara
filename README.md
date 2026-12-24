# Swara

Native Linux audio control application written in Rust with GPUI. Swara is
inspired by pavucontrol and designed for Caelestia Shell and Hyprland.

> Status: Phase 2. The GPUI UI mockup is implemented and driven by the
> in-memory mock backend. Real PipeWire/PulseAudio integration lands in
> Phase 3.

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
| Async runtime    | Tokio, if required                          |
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

- PipeWire and the `pipewire-pulse` compatibility server are required once
  Phase 3 replaces the mock backend.

## Build and Run

```bash
cargo build
cargo run
```

`cargo run` opens the Swara GPUI window. Phase 2 uses the in-memory mock
backend: sliders, mute toggles, default device selection, stream routing, and
the accent picker update mock state only and reset when the app exits. Press
`Ctrl+Q` to quit. The app is added as a desktop entry for Caelestia Shell /
Hyprland in Phase 5.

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
- **Audio controls only change the preview:** expected in Phase 2. The UI
  updates the in-memory mock backend, not PipeWire, until Phase 3 lands.
- **No audio devices listed:** once the real backend lands, confirm PipeWire
  and `pipewire-pulse` are running
  (`systemctl --user status pipewire pipewire-pulse`).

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
