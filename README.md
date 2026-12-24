# Swara

Native Linux audio control application written in Rust with GPUI. Swara is
inspired by pavucontrol and designed for Caelestia Shell and Hyprland.

> Status: planning. The repository currently contains documentation and
> project tooling only. Source code arrives with Phase 1 of the roadmap.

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

- Linux with PipeWire and the `pipewire-pulse` compatibility server.
- Stable Rust toolchain with `rustfmt` and `clippy` (install via rustup).

## Build and Run

Planned commands once the Cargo project is scaffolded in Phase 1:

```bash
cargo build
cargo run
```

The app is expected to be added as a desktop entry for Caelestia Shell /
Hyprland in Phase 5.

## Development Checks

CI runs formatting, linting, tests, and builds for every push and pull
request. Run the same checks locally:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build --workspace
```

Builds are guarded while `Cargo.toml` does not exist yet: CI reports success
without running Rust steps until Phase 1 lands.

## Troubleshooting

- **No audio devices listed:** confirm PipeWire and `pipewire-pulse` are
  running (`systemctl --user status pipewire pipewire-pulse`).
- **Build fails on Linux libraries:** ensure required system packages for
  GPUI and the selected audio client are installed, then rerun
  `cargo build`.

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
