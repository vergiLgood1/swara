# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0] - 2026-12-29

### Removed

- Removed the DSP & EQ tab, 10-band equalizer, audio effect presets, audio
  profile commands, spectrum visualizer, and PipeWire filter-chain management
  from the production application. Legacy `equalizer`, `effects`,
  `visualizer_enabled`, and `active_profile` preference keys are ignored when
  loading existing `preferences.json` files.

## [0.2.0] - 2026-12-27

### Added

- Dynamic theme support that follows the active Caelestia Shell colour scheme
  from `~/.local/state/caelestia/scheme.json`, with fallbacks to
  `~/.config/caelestia/scheme/current.lua` and
  `~/.config/hypr/scheme/current.lua`.
- Automatic theme refresh when the Caelestia scheme, mode, or variant changes,
  including dark and light schemes, with the built-in Swara dark palette as a
  fallback.
- Appearance settings to choose between the dynamic Caelestia theme and the
  built-in Swara palette with Violet, Teal, Rose, and Sky accents, plus active
  scheme details.
- DSP & EQ tab with a 10-band equalizer, Flat/Gaming/Music/Voice/Movie audio
  profiles, bass boost, clarity effects, and PipeWire filter-chain routing.
- Live spectrum visualizer for the default output monitor.
- Card and Bluetooth profile switching, per-channel device volume controls,
  and hiding of unavailable devices and profiles.
- Device and stream history with persistent storage in
  `~/.config/swara/history.json` and preferences in
  `~/.config/swara/preferences.json`.
- CLI/IPC control over a Unix socket, system tray icon with quick actions, and
  an optional Caelestia quick-action helper script.
- Reset controls in the UI and CLI (`swara reset devices`, `swara reset all`)
  that clear saved memory and select the built-in speaker and microphone.
- Built-in audio detection that prefers available analog profiles and avoids
  HDMI fallback when resetting defaults.
- New DSP, history, playback, recording, devices, and settings UI components.

### Changed

- Removed automatic Hyprland global key bind export to avoid conflicts with
  Caelestia Shell's media keys and workspace binds; custom binds belong in
  `~/.config/caelestia/hypr-user.lua`.
- Volume and routing controls now follow the active theme accent, including
  dynamic Caelestia primary colors.
- Updated README and Caelestia integration documentation for the new tabs,
  reset behavior, CLI/IPC control, and dynamic theme support.

## [0.1.0] - 2026-12-24

### Added

- Release archives now bundle the desktop entry, scalable icon, README, and
  license files alongside the Linux binary.
- Project README with logo, screenshots, badges, installation instructions,
  keyboard shortcuts, project structure, and troubleshooting.
- Phase 5 polish: loading, unavailable-server, and error states, theme
  tokens aligned with Caelestia, keyboard shortcuts for tabs/refresh/quit,
  Settings connection and shortcut panels, desktop entry, and scalable app
  icon.
- Phase 2 GPUI desktop UI with sidebar navigation for Playback, Recording,
  Devices, and Settings tabs.
- Pure-Rust PulseAudio protocol backend over `pipewire-pulse`: enumerates
  sinks, sources, and playback streams; sets device and stream volume/mute;
  changes default devices; moves streams between outputs.
- Retry action in the audio error banner that reconnects and reloads the
  device/stream snapshot.
- Real-time PulseAudio event subscription over `pipewire-pulse` for sink and
  source hotplug, playback stream lifecycle, default devices, and routing
  changes, with background reconnect and snapshot resync.
- Background audio worker and event listener threads that keep blocking
  backend operations off the GPUI thread; UI commands enqueue work and receive
  snapshots through `async-channel`.
- Custom volume sliders with drag handling, mute toggles, default output
  selection, per-stream routing chips, and accent color picker.
- `AudioState` now stores the latest background snapshot, applies optimistic
  local mutations, and records backend errors for display.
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

- Volume percentages now use PulseAudio's wire fraction directly instead of
  cubic amplitude conversion, so the UI matches `pactl` and writes the expected
  volume values to sinks, sources, and streams.
- `cargo run` now launches the GPUI window and uses the real PulseAudio
  protocol backend on a background worker instead of the in-memory mock.
- Successful `AudioState` mutations update local state directly while the
  worker applies the change and refreshes the snapshot.
- The sidebar connection card now shows the PipeWire/PulseAudio protocol
  status instead of the Phase 2 UI preview label.
- Added `gpui` and `gpui_platform` dependencies with Linux Wayland/X11 support.
- CI installs the Linux development libraries required to build GPUI.

[0.3.0]: https://github.com/vergiLgood1/swara/releases/tag/v0.3.0
[0.2.0]: https://github.com/vergiLgood1/swara/releases/tag/v0.2.0
[0.1.0]: https://github.com/vergiLgood1/swara/releases/tag/v0.1.0
