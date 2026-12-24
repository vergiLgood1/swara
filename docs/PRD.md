# PRD — Swara

**Native Linux Audio Control · Rust + GPUI**

> A modern, lightweight audio control application inspired by pavucontrol, designed for Caelestia Shell and Hyprland.

## 1. Project Overview

### 1.1 Background

pavucontrol is a GUI application for managing audio on Linux. Its primary features include:

- Individual application volume control.
- Input and output audio management.
- Audio device selection.
- Routing audio streams to specific devices.
- Audio configuration management.

Swara aims to provide a modern, minimal, responsive, and desktop-consistent experience using Rust and GPUI.

### 1.2 Vision

Build a native Linux audio control application that:

- Is lightweight and responsive.
- Has a modern interface.
- Supports PipeWire through the PulseAudio compatibility layer.
- Provides real-time per-application audio management.
- Serves as a learning project for Rust, GPUI, event-driven architecture, and the Linux audio stack.

### 1.3 Target Platforms

| Platform                   | Priority  |
| -------------------------- | --------- |
| Linux + Wayland (Hyprland) | Primary   |
| Linux + X11                | Secondary |
| Windows                    | Future    |
| macOS                      | Future    |

The MVP is Linux-only. The audio backend should be abstracted to avoid excessive platform coupling.

## 2. Product Scope

### 2.1 MVP Features — Must Have

#### Audio Output Management

- Manage speakers, headphones, sinks, and output devices.
- Set output volume and mute state.
- Select the default output device.

#### Audio Input Management

- Manage microphones, sources, and capture devices.
- Set input volume and mute state.

#### Application Volume Mixer

- Display applications currently producing audio.
- Set volume and mute for each application stream.

#### Audio Routing

- Move an application audio stream to another output device.

#### Real-time Audio Monitoring

- Update devices and streams when the audio system changes.

### 2.2 Future Features — Should Have / Could Have

- Audio equalizer.
- Audio spectrum visualizer.
- Audio device profile switching.
- Per-channel volume adjustment (L/R).
- Audio effects and enhancement.
- Persistent preferred device.
- Global keyboard shortcuts.
- System tray integration.
- Caelestia Shell quick-toggle integration.
- Audio profiles (Gaming, Music, Voice, Movie).
- Bluetooth audio profile management.
- Device and stream history.

Equalizer, effects, and spectrum visualization are out of MVP scope because they increase audio-processing complexity.

## 3. User Requirements

### 3.1 User Stories

| ID    | User Story                                                 | Priority |
| ----- | ---------------------------------------------------------- | -------- |
| US-01 | As a user, I want to see all available output devices.     | P0       |
| US-02 | I want to adjust output volume in real time.               | P0       |
| US-03 | I want to mute/unmute output.                              | P0       |
| US-04 | I want to see all input devices.                           | P0       |
| US-05 | I want to adjust microphone volume.                        | P0       |
| US-06 | I want to see applications currently playing audio.        | P0       |
| US-07 | I want to adjust each application's volume individually.   | P0       |
| US-08 | I want to route an application's stream to another device. | P0       |
| US-09 | I want device changes to be detected automatically.        | P0       |
| US-10 | I want to choose the default audio device.                 | P0       |
| US-11 | I want to adjust L/R audio channels.                       | P1       |
| US-12 | I want to configure an equalizer.                          | P2       |
| US-13 | I want to integrate the app with Caelestia Shell.          | P1       |

## 4. UI/UX Design

### 4.1 Design Direction

- Dark-first interface.
- Minimalist, clean, modern.
- Visual language aligned with Caelestia Shell.
- Rounded corners.
- Accent color configurable or aligned with Caelestia theme.
- Smooth volume slider animations.
- Avoid excessive decoration.
- Responsive window sizing.

### 4.2 Main Window Layout

The main window contains:

- Header with application name and settings.
- Output section with device card, default-device status, volume slider, and mute control.
- Applications section with stream cards, application name, current output, volume slider, and mute control.
- Connection status indicator for PipeWire/PulseAudio.

This is a conceptual layout, not an implementation-specific GPUI mockup.

### 4.3 Navigation

| Navigation | Description                            |
| ---------- | -------------------------------------- |
| Playback   | Output devices and application streams |
| Recording  | Input devices and capture streams      |
| Devices    | All audio devices                      |
| Settings   | Theme, behavior, and app configuration |

For the MVP, use simple tabs to reduce implementation complexity and make GPUI learning more manageable.

## 5. Technical Architecture

### 5.1 Technology Stack

| Layer                 | Technology                                        |
| --------------------- | ------------------------------------------------- |
| Programming Language  | Rust                                              |
| UI Framework          | GPUI                                              |
| Audio Server          | PipeWire                                          |
| Audio Compatibility   | PulseAudio                                        |
| Audio Control API     | PulseAudio client library / suitable Rust wrapper |
| Native Audio Metadata | PipeWire API (future)                             |
| Async Runtime         | Tokio, if required                                |
| Serialization         | Serde                                             |
| Logging               | tracing                                           |
| Build System          | Cargo                                             |
| Linux Integration     | XDG Desktop Entry                                 |

### 5.2 Backend Recommendation

For the MVP, use the PulseAudio client protocol through PipeWire's `pipewire-pulse` compatibility server.

Reasons:

- PipeWire commonly provides PulseAudio compatibility.
- The API supports sinks, sources, sink-inputs, and source-outputs.
- It is simpler than directly interacting with the PipeWire graph.
- It suits pavucontrol-like functionality.

A native PipeWire backend can be added later for features requiring deeper graph access.

### 5.3 Architecture Diagram

```mermaid
flowchart TD
    A["GPUI Application"] --> B["UI Components"]
    B --> C["Application State"]
    C --> D["Audio Service"]
    D --> E["Audio Backend Trait"]
    E --> F["PulseAudio Client"]
    F --> G["pipewire-pulse"]
    G --> H["PipeWire Audio Server"]
    H --> I["Audio Devices"]
    H --> J["Application Streams"]
    H --> K["Audio Routing"]

    D --> L["Event Listener"]
    L --> C
```

### 5.4 Modular Architecture

```mermaid
flowchart TD
    A["src/"] --> B["app/"]
    A --> C["ui/"]
    A --> D["audio/"]
    A --> E["state/"]
    A --> F["config/"]

    B --> B1["Application Entry"]
    B --> B2["Window Management"]

    C --> C1["Playback View"]
    C --> C2["Recording View"]
    C --> C3["Device View"]
    C --> C4["Reusable Components"]

    D --> D1["Audio Backend Trait"]
    D --> D2["PulseAudio Backend"]
    D --> D3["Audio Models"]
    D --> D4["Audio Events"]

    E --> E1["Audio State"]
    E --> E2["UI State"]

    F --> F1["User Preferences"]
    F --> F2["Theme"]
```

### 5.5 Suggested Project Structure

```text
swara/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── docs/
│   ├── PRD.md
│   ├── ARCHITECTURE.md
│   └── DEVELOPMENT.md
├── assets/
│   ├── icons/
│   └── themes/
└── src/
    ├── main.rs
    ├── app.rs
    ├── audio/
    │   ├── mod.rs
    │   ├── backend.rs
    │   ├── pulse.rs
    │   ├── models.rs
    │   ├── commands.rs
    │   └── events.rs
    ├── state/
    │   ├── mod.rs
    │   └── audio_state.rs
    ├── ui/
    │   ├── mod.rs
    │   ├── shell.rs
    │   ├── playback.rs
    │   ├── recording.rs
    │   ├── devices.rs
    │   ├── settings.rs
    │   └── components/
    │       ├── mod.rs
    │       ├── volume_slider.rs
    │       ├── device_card.rs
    │       ├── stream_card.rs
    │       └── mute_button.rs
    └── config/
        ├── mod.rs
        └── preferences.rs
```

### 5.6 Audio Backend Abstraction

The UI must not communicate directly with the audio library. An abstraction layer makes the backend replaceable and improves testability.

Conceptual interface:

```rust
pub trait AudioBackend {
    fn list_output_devices(
        &self,
    ) -> Result<Vec<AudioDevice>, AudioError>;

    fn list_input_devices(
        &self,
    ) -> Result<Vec<AudioDevice>, AudioError>;

    fn list_playback_streams(
        &self,
    ) -> Result<Vec<AudioStream>, AudioError>;

    fn set_device_volume(
        &self,
        device_id: &str,
        volume: f32,
    ) -> Result<(), AudioError>;

    fn set_stream_volume(
        &self,
        stream_id: &str,
        volume: f32,
    ) -> Result<(), AudioError>;

    fn set_stream_mute(
        &self,
        stream_id: &str,
        muted: bool,
    ) -> Result<(), AudioError>;

    fn move_stream(
        &self,
        stream_id: &str,
        device_id: &str,
    ) -> Result<(), AudioError>;
}
```

This is a conceptual interface. Final signatures should be adapted to the selected audio library and asynchronous requirements.

## 6. Data Models

### 6.1 AudioDevice

```rust
#[derive(Debug, Clone)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub description: String,
    pub is_default: bool,
    pub muted: bool,
    pub volume: f32,
    pub channels: u8,
}
```

### 6.2 AudioStream

```rust
#[derive(Debug, Clone)]
pub struct AudioStream {
    pub id: String,
    pub application_name: String,
    pub application_icon: Option<String>,
    pub media_name: Option<String>,
    pub device_id: String,
    pub volume: f32,
    pub muted: bool,
}
```

Volume uses a normalized `f32` range of 0.0–1.0 for the UI. The backend converts it to the appropriate PulseAudio volume representation.

## 7. Functional Requirements

### 7.1 Device Management

- The app can retrieve output and input devices.
- The app displays device names and default status.
- The user can set the default device.
- The user can adjust device volume.
- The user can mute/unmute devices.
- Device changes are detected without restarting the app.

### 7.2 Application Mixer

- Display active playback streams.
- Each stream displays its application name.
- Each stream has a volume slider.
- Each stream has a mute button.
- Each stream displays its output device.
- The user can move a stream to another device.
- Removed streams are automatically removed from the UI.

### 7.3 Audio Events

The system should support:

- Device added.
- Device removed.
- Device changed.
- Default device changed.
- Stream added.
- Stream removed.
- Stream volume changed.
- Stream mute changed.

Audio events update application state. Avoid continuous polling if the backend provides event subscriptions.

## 8. Non-Functional Requirements

| Requirement       | Target                                        |
| ----------------- | --------------------------------------------- |
| Startup time      | Target < 1.5 seconds on a typical workstation |
| UI responsiveness | Audio backend must not block the UI thread    |
| Memory usage      | Target < 100 MB at idle                       |
| CPU usage         | Minimal at idle                               |
| Real-time update  | Detection within ≤ 500 ms target              |
| Reliability       | No crash on device disconnect                 |
| Accessibility     | Keyboard navigation and readable text         |
| Maintainability   | Separate backend, UI, and state               |
| Type safety       | Avoid dynamic, untyped data                   |
| Error handling    | User-friendly audio errors                    |

These are initial engineering targets and must be validated through profiling; they are not performance guarantees.

## 9. Development Roadmap

### Phase 1 — Rust Fundamentals

**Estimated: 3–5 days**

- Set up Cargo project.
- Learn ownership and borrowing.
- Structs, enums, traits, and error handling.
- Create audio models.
- Create a mock `AudioBackend`.

### Phase 2 — GPUI Fundamentals

**Estimated: 4–7 days**

- Set up GPUI application.
- Window management.
- Layout and flexbox.
- Component composition.
- State management.
- Event handling.
- Build UI mockup without an audio backend.

### Phase 3 — PulseAudio Integration

**Estimated: 5–8 days**

- Enumerate output devices.
- Enumerate input devices.
- Enumerate application streams.
- Set volume.
- Mute/unmute.
- Change default device.

### Phase 4 — Real-time Audio

**Estimated: 4–7 days**

- Implement event listener.
- Device hotplug.
- Stream lifecycle.
- Stream routing.
- Synchronize audio events with GPUI state.

### Phase 5 — Polish & Caelestia Integration

**Estimated: 3–5 days**

- Refine theme.
- Error handling.
- Keyboard shortcuts.
- Desktop entry.
- Test in Hyprland.
- Optional shell integration.

**Total estimate:** approximately 3–5 weeks, assuming consistent learning and development time.

## 10. Acceptance Criteria

The MVP is complete when:

- The app runs in Caelestia Shell / Hyprland.
- The app connects to PipeWire through the PulseAudio compatibility layer.
- Output devices are displayed.
- Input devices are displayed.
- Output volume and mute can be changed.
- Microphone volume can be changed.
- Application playback streams are displayed.
- Per-application volume can be changed.
- Playback streams can be routed to another output device.
- Device and stream changes are detected automatically.
- The UI does not freeze when the audio backend is delayed.
- The app handles device disconnects without crashing.

## 11. Out of Scope

The following are not included in the MVP:

- Direct audio engine processing.
- Virtual audio device creation.
- Equalizer DSP.
- Noise cancellation implementation.
- Audio recording to files.
- Multi-platform support.
- Bluetooth pairing management.
- System changes requiring root privileges.

## 12. Learning Objectives

| Concept                | Application in Swara                      |
| ---------------------- | ----------------------------------------- |
| Ownership & Borrowing  | Audio models and state management         |
| Traits                 | `AudioBackend` abstraction                |
| Enums                  | Device types, audio events, error states  |
| Error Handling         | Audio backend failures                    |
| Async Programming      | Audio operations and event handling       |
| Concurrency            | Audio events and UI state synchronization |
| GPUI Entity / State    | UI components and reactive state          |
| GPUI Actions           | Volume control and device selection       |
| Component Architecture | Reusable audio UI                         |
| Linux IPC              | PulseAudio client protocol                |
| System Integration     | Wayland desktop entry and Caelestia Shell |

## 13. Definition of Done

- [ ] Source code has a modular structure.
- [ ] Audio backend is independent from UI.
- [ ] UI is implemented natively with GPUI.
- [ ] Backend operations do not block the UI thread.
- [ ] Audio events are synchronized with UI state.
- [ ] MVP features are functional.
- [ ] README documents setup, build, and troubleshooting.
- [ ] The app builds with Cargo.
- [ ] The app is tested in Caelestia Shell / Hyprland.

## 14. Implementation Recommendation

Implement the project incrementally:

1. Build GPUI UI with dummy data.
2. Implement one output device and a volume slider.
3. Connect the slider to PipeWire through the PulseAudio API.
4. Add the application mixer.
5. Add real-time event listeners.
6. Add input, routing, and device management.
7. Integrate with Caelestia Shell.

**Key architectural decision:** Use the PulseAudio protocol as the initial backend, but keep an `AudioBackend` abstraction. This lets the developer learn GPUI without immediately taking on the full complexity of native PipeWire integration.

This PRD can be stored as `docs/PRD.md` in the Swara repository and used as the implementation reference for AI coding agents.
