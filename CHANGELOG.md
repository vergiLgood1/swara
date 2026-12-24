# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Phase 2 GPUI desktop UI with sidebar navigation for Playback, Recording,
  Devices, and Settings tabs.
- Custom volume sliders with drag handling, mute toggles, default output
  selection, per-stream routing chips, and accent color picker.
- `AudioState` store that wraps `AudioBackend`, loads snapshots, refreshes
  after mutations, and records backend errors for display.
- SVG icon assets compiled into the binary through GPUI's `AssetSource`.
- Audio domain models: `AudioDevice`, `AudioStream`, `DeviceKind`, and volume validation.
- `AudioBackend` trait and a deterministic in-memory `MockBackend` with unit tests.
- CLI demo that prints mock devices and playback streams.
- Product requirements and planned architecture in `docs/PRD.md`.
- Open source licensing (MIT OR Apache-2.0), contribution guide, code of conduct,
  and security policy.
- GitHub Actions workflows for CI and tagged releases.
- Dependabot configuration and pull request template.

### Changed

- `cargo run` now launches the GPUI window instead of the Phase 1 CLI demo.
- Added `gpui` and `gpui_platform` dependencies with Linux Wayland/X11 support.
- CI installs the Linux development libraries required to build GPUI.
