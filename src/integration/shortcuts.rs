use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct ShortcutBinding {
    pub id: &'static str,
    pub description: &'static str,
    pub hyprland_keys: &'static str,
    pub command: &'static str,
}

pub const SHORTCUTS: [ShortcutBinding; 5] = [
    ShortcutBinding {
        id: "show",
        description: "Show Swara",
        hyprland_keys: "SUPER SHIFT, A",
        command: "swara show",
    },
    ShortcutBinding {
        id: "toggle-mute",
        description: "Toggle default output mute",
        hyprland_keys: "SUPER SHIFT, M",
        command: "swara mute",
    },
    ShortcutBinding {
        id: "volume-up",
        description: "Increase default output volume",
        hyprland_keys: "SUPER SHIFT, UP",
        command: "swara volume up",
    },
    ShortcutBinding {
        id: "volume-down",
        description: "Decrease default output volume",
        hyprland_keys: "SUPER SHIFT, DOWN",
        command: "swara volume down",
    },
    ShortcutBinding {
        id: "next-profile",
        description: "Cycle Swara audio profile",
        hyprland_keys: "SUPER SHIFT, P",
        command: "swara profile next",
    },
];

pub fn hyprland_shortcut_config() -> String {
    let mut output = String::from(
        "# Swara global shortcuts for Hyprland\n# Source this file from hyprland.conf: source = ~/.config/swara/hyprland-shortcuts.conf\n",
    );
    for binding in SHORTCUTS {
        output.push_str(&format!(
            "bind = {}, exec, {}\n",
            binding.hyprland_keys, binding.command
        ));
    }
    output
}

pub fn hyprland_snippet_path() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|value| !value.is_empty())
                .map(|home| PathBuf::from(home).join(".config"))
        })
        .unwrap_or_else(|| PathBuf::from("."))
        .join("swara")
        .join("hyprland-shortcuts.conf")
}

pub fn write_hyprland_snippet() -> Result<PathBuf, io::Error> {
    let path = hyprland_snippet_path();
    write_snippet(&path)?;
    Ok(path)
}

fn write_snippet(path: &Path) -> Result<(), io::Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, hyprland_shortcut_config())
}

pub fn hyprland_detected() -> bool {
    std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some_and(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::{SHORTCUTS, hyprland_shortcut_config};

    #[test]
    fn renders_all_shortcut_bindings() {
        let config = hyprland_shortcut_config();
        assert_eq!(SHORTCUTS.len(), 5);
        for binding in SHORTCUTS {
            assert!(config.contains(&format!(
                "bind = {}, exec, {}",
                binding.hyprland_keys, binding.command
            )));
        }
    }
}
