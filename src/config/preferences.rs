use gpui::{Rgba, rgb};
use serde::{Deserialize, Serialize};

use crate::audio::DeviceKind;
use crate::dsp::{AudioProfile, EffectsSettings, EqualizerSettings};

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
    visualizer_enabled: bool,
    active_profile: AudioProfile,
    equalizer: EqualizerSettings,
    effects: EffectsSettings,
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
            visualizer_enabled: true,
            active_profile: AudioProfile::Flat,
            equalizer: EqualizerSettings::default(),
            effects: EffectsSettings::default(),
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

    pub fn visualizer_enabled(&self) -> bool {
        self.visualizer_enabled
    }

    pub fn set_visualizer_enabled(&mut self, enabled: bool) {
        self.visualizer_enabled = enabled;
    }

    pub fn active_profile(&self) -> AudioProfile {
        self.active_profile
    }

    pub fn set_active_profile(&mut self, profile: AudioProfile) {
        self.active_profile = profile;
    }

    pub fn equalizer(&self) -> &EqualizerSettings {
        &self.equalizer
    }

    pub fn equalizer_mut(&mut self) -> &mut EqualizerSettings {
        &mut self.equalizer
    }

    pub fn effects(&self) -> &EffectsSettings {
        &self.effects
    }

    pub fn effects_mut(&mut self) -> &mut EffectsSettings {
        &mut self.effects
    }

    pub fn apply_audio_profile(&mut self, profile: AudioProfile) {
        self.active_profile = profile;
        profile.apply_to(&mut self.equalizer, &mut self.effects);
    }

    pub fn sanitize_dsp(&mut self) {
        self.equalizer.sanitize();
        self.effects.sanitize();
    }
}

#[cfg(test)]
mod tests {
    use super::{Accent, Preferences, ThemeMode};
    use crate::audio::DeviceKind;
    use crate::dsp::{AudioProfile, MAX_GAIN_DB};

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

    #[test]
    fn stores_dsp_profile_and_sanitizes_settings() {
        let mut preferences = Preferences::default();
        assert!(preferences.visualizer_enabled());

        preferences.set_visualizer_enabled(false);
        assert!(!preferences.visualizer_enabled());

        preferences.apply_audio_profile(AudioProfile::Movie);
        assert_eq!(preferences.active_profile(), AudioProfile::Movie);
        assert_eq!(
            preferences.equalizer().gains_db(),
            &AudioProfile::Movie.gains_db()
        );
        assert_eq!(preferences.effects(), &AudioProfile::Movie.effects());

        preferences.equalizer_mut().set_band_gain(0, 99.0);
        preferences.effects_mut().set_bass_boost(-5.0);
        preferences.sanitize_dsp();
        assert_eq!(preferences.equalizer().gain_db(0), Some(MAX_GAIN_DB));
        assert_eq!(preferences.effects().bass_boost_db(), 0.0);
    }
}
