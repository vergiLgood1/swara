# Caelestia Shell and Hyprland Integration

Swara provides a CLI/IPC client, a system tray icon, and a desktop entry that
work alongside Caelestia Shell and Hyprland. Swara does **not** install or
export global Hyprland key bindings, so it cannot overwrite existing binds.

## Why no automatic key bindings?

Caelestia Shell already owns the hardware media keys. In particular, its
Hyprland keybind configuration binds `XF86Audio*` to `wpctl` and uses
`SUPER + SHIFT + arrow keys` to move windows. Generating bindings such as
`SUPER SHIFT, UP` or `SUPER SHIFT, DOWN` would conflict with those binds.

Modern Caelestia uses Lua configuration rather than `hyprland.conf` includes.
Its `~/.config/caelestia/hypr-user.lua` is loaded after the default keybinds,
so any custom bind belongs there. Swara intentionally ships no fixed keys;
choose an unused key yourself if you want a manual bind, for example:

```lua
hl.bind("SUPER + ALT + Y", hl.dsp.exec_cmd("swara show"))
```

Check your existing binds before adding one, and do not bind volume keys that
Caelestia or Hyprland already handles.

## CLI control

With Swara running, every command talks to the running process over the Unix
socket at `$XDG_RUNTIME_DIR/swara/ipc.sock`:

```bash
swara show
swara mute
swara volume up
swara output list
swara output set alsa_output.pci-0000_00_1f.3.analog-stereo
swara profile set music
swara profile next
swara dsp on
swara eq 0 3.5
swara effects bass 4
swara history
swara reset devices
swara reset all
swara quit
```

`swara --help` lists all commands and argument ranges.

## Caelestia Shell quick actions

Caelestia's built-in Quick Toggles card renders a fixed set of shell toggles
for Wi-Fi, Bluetooth, microphone, settings, game mode, wallpaper playback, Do
Not Disturb, and VPN. It does not register arbitrary third-party toggle IDs
from `~/.config/caelestia/shell.json`. Swara therefore does not inject itself
into that card or ship conflicting shortcut presets.

Use the tray icon, the `Swara` desktop entry, or the CLI for quick access. An
optional helper script wraps common CLI actions for custom launchers or shell
commands:

```bash
install -Dm755 scripts/swara-caelestia-toggle.sh ~/.local/bin/swara-caelestia-toggle
swara-caelestia-toggle mute
swara-caelestia-toggle profile
swara-caelestia-toggle dsp
```

## Desktop integration settings

The Settings tab exposes:

- **System tray** — left-click opens Swara, scroll adjusts default output
  volume, and the menu offers volume, mute, profile, and quit actions.
- **Spectrum visualizer** — toggles monitor capture while the DSP & EQ tab is
  open.
- **Restore preferred devices** — re-selects the last default output/input
  after reconnect.
- **CLI / IPC** — shows the active Unix socket path for external control.
- **Reset** — clears saved preferred devices and history, or restores all
  Swara settings and history to defaults. Reset also switches the default
  speaker and microphone back to the machine's built-in audio.
