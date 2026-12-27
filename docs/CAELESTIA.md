# Caelestia Shell and Hyprland Integration

Swara ships a CLI/IPC client and a Hyprland key-binding exporter so audio
actions can be triggered from Caelestia Shell and global desktop shortcuts.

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
swara quit
```

`swara --help` lists all commands and argument ranges.

## Hyprland global shortcuts

Write the bindings snippet:

```bash
swara shortcuts write
```

This creates `~/.config/swara/hyprland-shortcuts.conf` with:

| Key binding        | Action                         |
| ------------------ | ------------------------------ |
| `SUPER SHIFT, A`   | Focus the Swara window         |
| `SUPER SHIFT, M`   | Toggle default output mute     |
| `SUPER SHIFT, UP`  | Increase default output volume |
| `SUPER SHIFT, DOWN`| Decrease default output volume |
| `SUPER SHIFT, P`   | Cycle audio profile            |

Source it from `~/.config/hypr/hyprland.conf`:

```ini
source = ~/.config/swara/hyprland-shortcuts.conf
```

The Settings tab can also write the snippet using **Write Hyprland binds**.
Edit the keys in the generated file if they conflict with existing bindings.

## Caelestia Shell quick actions

`scripts/swara-caelestia-toggle.sh` wraps the CLI for quick actions:

```bash
install -Dm755 scripts/swara-caelestia-toggle.sh ~/.local/bin/swara-caelestia-toggle
swara-caelestia-toggle mute
swara-caelestia-toggle profile
swara-caelestia-toggle dsp
```

Caelestia's built-in Quick Toggles card renders a fixed set of shell toggles
for Wi-Fi, Bluetooth, microphone, settings, game mode, wallpaper playback, Do
Not Disturb, and VPN. It does not load arbitrary third-party toggle IDs from
`~/.config/caelestia/shell.json` alone. Use Hyprland binds for Swara actions,
or call the script from a custom shell command / launcher entry. For quick
access from the launcher, Swara's desktop entry is named `Swara` and can also
be started with `gtk-launch swara`.

Suggested binds:

```ini
bind = SUPER SHIFT, A, exec, swara show
bind = SUPER SHIFT, M, exec, swara-caelestia-toggle mute
bind = SUPER SHIFT, P, exec, swara-caelestia-toggle profile
bind = SUPER SHIFT, D, exec, swara-caelestia-toggle dsp
```

## Desktop integration settings

The Settings tab exposes:

- **System tray** — left-click opens Swara, scroll adjusts default output
  volume, and the menu offers volume, mute, profile, and quit actions.
- **Global shortcuts** — enables writing the Hyprland binds snippet.
- **Spectrum visualizer** — toggles monitor capture while the DSP & EQ tab is
  open.
- **Restore preferred devices** — re-selects the last default output/input
  after reconnect.
