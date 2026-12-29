use gpui::{Rgba, rgb};
use serde::{Deserialize, Serialize};

use crate::audio::DeviceKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    #[default]
    Violet,
    Teal,
    Rose,
    Sky,
}

impl Accent {
    pub const ALL: [Accent; 4] = [Self::Violet, Self::Teal, Self::Rose, Self::Sky];

    pub fn label(self) -> &'static str {
        match self {
            Self::Violet => "Violet",
            Self::Teal => "Teal",
            Self::Rose => "Rose",
            Self::Sky => "Sky",
        }
    }

    pub fn color(self) -> Rgba {
        match self {
            Self::Violet => rgb(0xcdbdff),
            Self::Teal => rgb(0x8fd8c7),
            Self::Rose => rgb(0xf0b4ca),
            Self::Sky => rgb(0x9fc3ff),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Swara,
    #[default]
    Caelestia,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 2] = [Self::Caelestia, Self::Swara];

    pub fn label(self) -> &'static str {
        match self {
            Self::Swara => "Swara",
            Self::Caelestia => "Caelestia",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    accent: Accent,
    theme_mode: ThemeMode,
    preferred_output: Option<String>,
    preferred_input: Option<String>,
    restore_preferred_devices: bool,
    tray_enabled: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            accent: Accent::Violet,
            theme_mode: ThemeMode::Caelestia,
            preferred_output: None,
            preferred_input: None,
            restore_preferred_devices: true,
            tray_enabled: true,
        }
    }
}

impl Preferences {
    pub fn accent(&self) -> Accent {
        self.accent
    }

    pub fn set_accent(&mut self, accent: Accent) {
        self.accent = accent;
    }

    pub fn theme_mode(&self) -> ThemeMode {
        self.theme_mode
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.theme_mode = mode;
    }

    pub fn preferred_output(&self) -> Option<&str> {
        self.preferred_output.as_deref()
    }

    pub fn preferred_input(&self) -> Option<&str> {
        self.preferred_input.as_deref()
    }

    pub fn preferred_device(&self, kind: DeviceKind) -> Option<&str> {
        match kind {
            DeviceKind::Output => self.preferred_output(),
            DeviceKind::Input => self.preferred_input(),
        }
    }

    pub fn set_preferred_device(&mut self, kind: DeviceKind, device_id: Option<&str>) {
        let value = device_id.map(str::to_owned);
        match kind {
            DeviceKind::Output => self.preferred_output = value,
            DeviceKind::Input => self.preferred_input = value,
        }
    }

    pub fn restore_preferred_devices(&self) -> bool {
        self.restore_preferred_devices
    }

    pub fn set_restore_preferred_devices(&mut self, enabled: bool) {
        self.restore_preferred_devices = enabled;
    }

    pub fn clear_preferred_devices(&mut self) {
        self.preferred_output = None;
        self.preferred_input = None;
        self.restore_preferred_devices = true;
    }

    pub fn tray_enabled(&self) -> bool {
        self.tray_enabled
    }

    pub fn set_tray_enabled(&mut self, enabled: bool) {
        self.tray_enabled = enabled;
    }
}

#[cfg(test)]
mod tests {
    use super::{Accent, Preferences, ThemeMode};
    use crate::audio::DeviceKind;

    #[test]
    fn defaults_restore_preferences_and_enable_integrations() {
        let preferences = Preferences::default();

        assert_eq!(preferences.accent(), Accent::Violet);
        assert_eq!(preferences.theme_mode(), ThemeMode::Caelestia);
        assert_eq!(preferences.preferred_output(), None);
        assert_eq!(preferences.preferred_input(), None);
        assert!(preferences.restore_preferred_devices());
        assert!(preferences.tray_enabled());
    }

    #[test]
    fn stores_preferred_devices_per_kind() {
        let mut preferences = Preferences::default();

        preferences.set_preferred_device(DeviceKind::Output, Some("output-speakers"));
        preferences.set_preferred_device(DeviceKind::Input, Some("input-mic"));

        assert_eq!(
            preferences.preferred_device(DeviceKind::Output),
            Some("output-speakers")
        );
        assert_eq!(
            preferences.preferred_device(DeviceKind::Input),
            Some("input-mic")
        );

        preferences.set_preferred_device(DeviceKind::Output, None);
        assert_eq!(preferences.preferred_device(DeviceKind::Output), None);
        assert_eq!(
            preferences.preferred_device(DeviceKind::Input),
            Some("input-mic")
        );
    }

    #[test]
    fn clears_preferred_devices_back_to_automatic() {
        let mut preferences = Preferences::default();
        preferences.set_preferred_device(DeviceKind::Output, Some("output-speakers"));
        preferences.set_preferred_device(DeviceKind::Input, Some("input-mic"));
        preferences.set_restore_preferred_devices(false);

        preferences.clear_preferred_devices();

        assert_eq!(preferences.preferred_device(DeviceKind::Output), None);
        assert_eq!(preferences.preferred_device(DeviceKind::Input), None);
        assert!(preferences.restore_preferred_devices());
    }
}
