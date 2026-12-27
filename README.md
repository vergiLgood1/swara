<p align="center">
  <img src="assets/swara.svg" alt="Swara logo" width="112" height="112" />
</p>

<h1 align="center">Swara</h1>

<p align="center">
  <strong>Native Linux audio control for PipeWire, Caelestia Shell, and Hyprland.</strong>
</p>

<p align="center">
  <a href="https://github.com/vergiLgood1/swara/actions/workflows/ci.yml">
    <img alt="CI status" src="https://github.com/vergiLgood1/swara/actions/workflows/ci.yml/badge.svg?branch=main" />
  </a>
  <a href="https://github.com/vergiLgood1/swara/actions/workflows/release.yml">
    <img alt="Release workflow" src="https://github.com/vergiLgood1/swara/actions/workflows/release.yml/badge.svg" />
  </a>
  <a href="https://github.com/vergiLgood1/swara/releases/latest">
    <img alt="Latest release" src="https://img.shields.io/github/v/release/vergiLgood1/swara?style=flat-square" />
  </a>
  <a href="LICENSE-MIT">
    <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square" />
  </a>
  <img alt="Rust 1.85+" src="https://img.shields.io/badge/rust-1.85%2B-orange?style=flat-square" />
  <img alt="Platform: Linux" src="https://img.shields.io/badge/platform-Linux-blue?style=flat-square" />
</p>

<p align="center">
  <img src="assets/screenshots/playback.png" alt="Swara Playback tab showing output devices and an application stream" width="100%" />
</p>

Swara is a native Linux audio control application written in Rust with GPUI.
Inspired by `pavucontrol`, it provides a focused mixer for PipeWire's PulseAudio
compatibility server (`pipewire-pulse`) with a lightweight interface designed to
sit alongside Caelestia Shell and Hyprland.

## Features

- **Playback mixer** — control output device volume, mute state, the default
  output device, and per-application stream volume, mute, and routing.
- **Recording controls** — adjust input device volume and mute state.
- **Per-channel volume** — control left/right (or individual channel) levels
  separately on multi-channel output and input devices.
- **Unified device view** — inspect all known output and input devices plus
  sound cards and Bluetooth profiles, and switch active card/Bluetooth
  profiles in place. Unavailable card profiles are hidden.
- **10-band equalizer and effects** — tune 10 EQ bands, bass boost, and clarity
  processing through a PipeWire filter chain, with one-click **Flat**,
  **Gaming**, **Music**, **Voice**, and **Movie** audio profiles.
- **Spectrum visualizer** — live FFT spectrum of the default output monitor,
  rendered while the DSP & EQ tab is open.
- **Device and stream history** — browse previously seen devices and
  application streams, persisted across restarts.
- **Persistent preferences** — active profile, equalizer/effects state,
  theme mode, accent, preferred output/input devices, and integration toggles
  are saved under `~/.config/swara/`. Reset saved device memory or all settings
  from the Settings tab or with `swara reset devices` / `swara reset all`.
  Reset returns the default speaker and microphone to the machine's built-in
  audio.
- **Tray and CLI control** — system tray icon with quick actions plus a
  `swara` CLI/IPC client for Hyprland and Caelestia Shell integration.
- **Live updates** — PulseAudio subscription events refresh devices, streams,
  defaults, and routing automatically, including hotplug and stream lifecycle
  changes.
- **Resilient connection** — a loading state, an unavailable-server state, and
  an error banner with **Retry** keep the app usable across audio server
  restarts; the event listener reconnects in the background.
- **Keyboard-first navigation** — switch tabs, cycle views, refresh audio
  state, and quit without leaving the keyboard.
- **Dynamic Caelestia theme** — follows the active Caelestia Shell colour
  scheme and refreshes automatically when it changes. The built-in Swara dark
  palette with accent swatches (Violet, Teal, Rose, Sky) remains available in
  Settings; the interface also adapts to light Caelestia schemes.
- **Desktop ready** — ships with a `.desktop` entry, scalable SVG icon, and
  `StartupWMClass=swara` matching the Wayland `app_id`.

## Screenshots

Playback is shown above. Expand below for Recording, Devices, and Settings.

<details>
<summary>More screenshots</summary>
<br />
<p align="center">
  <img src="assets/screenshots/recording.png" alt="Swara Recording tab showing input devices" width="100%" />
</p>
<p align="center">
  <img src="assets/screenshots/devices.png" alt="Swara Devices tab listing outputs and inputs" width="100%" />
</p>
<p align="center">
  <img src="assets/screenshots/settings.png" alt="Swara Settings tab with appearance, connection, and shortcuts" width="100%" />
</p>
</details>

## Installation

### Prebuilt release

Download the latest Linux archive and its checksum from the
[releases page](https://github.com/vergiLgood1/swara/releases/latest), then
install the binary, desktop entry, and icon for the current user:

```bash
VERSION=v0.1.0
curl -LO "https://github.com/vergiLgood1/swara/releases/download/${VERSION}/swara-${VERSION}-x86_64-unknown-linux-gnu.tar.gz"
curl -LO "https://github.com/vergiLgood1/swara/releases/download/${VERSION}/swara-${VERSION}-x86_64-unknown-linux-gnu.tar.gz.sha256"
sha256sum -c "swara-${VERSION}-x86_64-unknown-linux-gnu.tar.gz.sha256"
tar -xzf "swara-${VERSION}-x86_64-unknown-linux-gnu.tar.gz"
cd "swara-${VERSION}-x86_64-unknown-linux-gnu"
install -Dm755 swara ~/.local/bin/swara
install -Dm644 swara.desktop ~/.local/share/applications/swara.desktop
install -Dm644 swara.svg ~/.local/share/icons/hicolor/scalable/apps/swara.svg
update-desktop-database ~/.local/share/applications
gtk-update-icon-cache -f -t ~/.local/share/icons/hicolor
```

Ensure `~/.local/bin` is on `PATH`, then launch Swara from Caelestia Shell, an
application launcher, or with `gtk-launch swara`. No root privileges are
required.

### Build from source

#### Prerequisites

- Linux with a Wayland or X11 session and a Vulkan-capable GPU driver.
- Stable Rust toolchain (`1.85+`) with `rustfmt` and `clippy` via
  [rustup](https://rustup.rs).
- GPUI build dependencies. On Debian/Ubuntu:

```bash
sudo apt-get install -y \
  libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libx11-dev libxcb1-dev libxcb-xkb-dev libxcb-render0-dev \
  libxcb-shape0-dev libxcb-xfixes0-dev libfontconfig1-dev \
  libfreetype6-dev libvulkan-dev libegl1-mesa-dev pkg-config
```

- PipeWire and the `pipewire-pulse` compatibility server. On systems using user
  services, confirm both are active:

```bash
systemctl --user status pipewire pipewire-pulse
```

#### Build and install

```bash
git clone https://github.com/vergiLgood1/swara.git
cd swara
cargo build --release --locked
install -Dm755 target/release/swara ~/.local/bin/swara
install -Dm644 assets/swara.desktop ~/.local/share/applications/swara.desktop
install -Dm644 assets/swara.svg ~/.local/share/icons/hicolor/scalable/apps/swara.svg
update-desktop-database ~/.local/share/applications
gtk-update-icon-cache -f -t ~/.local/share/icons/hicolor
```

For development, run `cargo run`. It opens the Swara window and connects to the
real audio server through `pipewire-pulse`. Audio backend operations run on a
worker thread, while PulseAudio subscription events refresh the UI
automatically. Validate desktop entry changes with:

```bash
desktop-file-validate assets/swara.desktop
```

## Usage

Swara opens on the **Playback** tab. Use the sidebar or keyboard shortcuts to
switch between Playback, Recording, Devices, DSP & EQ, History, and Settings.
Volume sliders, mute buttons, default-device buttons, stream routing chips,
and card profile selectors apply changes directly to PipeWire/PulseAudio.

The **DSP & EQ** tab edits the 10-band equalizer, bass boost, clarity, and
audio profile presets. Non-flat equalizer/effects settings start a standalone
PipeWire filter chain (`pipewire -c ~/.config/swara/filter-chain.conf`) and
route playback streams through the `swara_dsp_input` sink. Bypassing DSP stops
the filter chain and moves streams back to the default output.

### CLI and desktop integration

Control a running Swara instance from a terminal, launcher, or your own
Hyprland/Caelestia Lua bind:

```bash
swara status
swara show
swara mute
swara volume up
swara profile set music
swara dsp on
swara reset devices
```

Swara ships no automatic Hyprland binds, so it does not conflict with
Caelestia's media-key or window-management bindings.

See [Caelestia Shell and Hyprland integration](docs/CAELESTIA.md) for manual
bind syntax, the optional quick-action script, and Caelestia notes.

### Keyboard shortcuts

| Action              | Shortcut                                                                                                  |
| ------------------- | --------------------------------------------------------------------------------------------------------- |
| Switch tab          | `Ctrl+1` Playback, `Ctrl+2` Recording, `Ctrl+3` Devices, `Ctrl+4` DSP & EQ, `Ctrl+5` History, `Ctrl+6` Settings |
| Cycle tabs          | `Ctrl+Tab`, `Ctrl+Shift+Tab`                                                                              |
| Refresh audio state | `Ctrl+R` or `F5`                                                                                          |
| Quit                | `Ctrl+Q`                                                                                                  |

Shortcuts apply while the Swara window is focused.

## Tech Stack

| Layer           | Technology                                        |
| --------------- | ------------------------------------------------- |
| Language        | Rust 1.85+ (edition 2024)                         |
| UI              | GPUI                                              |
| Audio server    | PipeWire + `libpipewire-module-filter-chain`      |
| Audio interface | PulseAudio protocol via `pipewire-pulse`          |
| DSP / FFT       | PipeWire filter chain, `rustfft`                  |
| Desktop         | System tray (`ksni`), Unix IPC, Caelestia/Hyprland CLI |
| Concurrency     | GPUI executor, worker/event threads, `async-channel` |
| Serialization   | Serde + JSON under `~/.config/swara/`             |
| Build           | Cargo                                             |

### Project structure

```text
src/
├── audio/       domain models, backend trait, mock backend, PulseAudio client,
│                event listener, and background audio service
├── config/      preferences, device/stream history, and JSON config store
├── dsp/         equalizer/effects models, audio profiles, filter-chain manager,
│                and FFT spectrum visualizer
├── integration/ Unix-socket IPC/CLI server and system tray
├── state/       AudioState with optimistic updates and error tracking
├── ui/          GPUI views, reusable components, shell, and theme tokens
├── app.rs       root view, actions, persistence, DSP/tray/IPC wiring
└── main.rs      GUI entry point and CLI command dispatch
scripts/         Caelestia Shell quick-action helper
```

Swara uses a pure-Rust PulseAudio protocol client over `pipewire-pulse`;
changes are dispatched to a background worker and reflected through snapshots
delivered to the GPUI thread.

## Development Checks

CI runs formatting, linting, tests, and builds for every push and pull request.
Run the same checks locally:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo build --workspace --locked
```

## Documentation

- [Product Requirements](docs/PRD.md) — scope, UI direction, architecture, and roadmap.
- [Caelestia & Hyprland Integration](docs/CAELESTIA.md) — tray, CLI IPC, manual bind notes, and quick-action helper.
- [Changelog](CHANGELOG.md) — notable changes by release.
- [Contributing Guide](CONTRIBUTING.md) — development workflow and expectations.
- [Code of Conduct](CODE_OF_CONDUCT.md) — community standards.
- [Security Policy](SECURITY.md) — private vulnerability reporting.
- [Agent Guidelines](AGENTS.md) — repository engineering conventions.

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
- **Application icon missing in launcher:** confirm the icon was installed to
  `~/.local/share/icons/hicolor/scalable/apps/swara.svg` and that the desktop
  database and icon cache were refreshed.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before
opening a pull request, and follow the [Code of Conduct](CODE_OF_CONDUCT.md).

Report security vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## License

Swara is dual-licensed under your choice of:

- [MIT License](LICENSE-MIT)
- [Apache License 2.0](LICENSE-APACHE)

## Roadmap

See [docs/PRD.md](docs/PRD.md) for phases, requirements, and acceptance
criteria.
