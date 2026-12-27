use serde::{Deserialize, Serialize};

use super::effects::EffectsSettings;
use super::equalizer::{EQ_BAND_COUNT, EqualizerSettings};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioProfile {
    #[default]
    Flat,
    Gaming,
    Music,
    Voice,
    Movie,
}

impl AudioProfile {
    pub const ALL: [AudioProfile; 5] = [
        Self::Flat,
        Self::Gaming,
        Self::Music,
        Self::Voice,
        Self::Movie,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::Gaming => "Gaming",
            Self::Music => "Music",
            Self::Voice => "Voice",
            Self::Movie => "Movie",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Flat => "Neutral reference response.",
            Self::Gaming => "Footstep detail and positional clarity.",
            Self::Music => "Warm low end with smooth treble.",
            Self::Voice => "Presence boost for speech and calls.",
            Self::Movie => "Deep bass and wide dialogue clarity.",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "flat" => Some(Self::Flat),
            "gaming" => Some(Self::Gaming),
            "music" => Some(Self::Music),
            "voice" => Some(Self::Voice),
            "movie" => Some(Self::Movie),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        let index = Self::ALL
            .iter()
            .position(|profile| *profile == self)
            .unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    pub fn gains_db(self) -> [f32; EQ_BAND_COUNT] {
        match self {
            Self::Flat => [0.0; EQ_BAND_COUNT],
            Self::Gaming => [2.0, 3.0, 1.5, 0.0, -1.0, 0.5, 2.0, 3.0, 2.5, 1.0],
            Self::Music => [4.0, 3.0, 1.5, 0.0, -0.5, 0.5, 1.5, 2.0, 2.5, 1.5],
            Self::Voice => [-3.0, -2.0, -1.0, 0.0, 1.0, 2.5, 3.0, 2.0, 0.5, -1.0],
            Self::Movie => [4.5, 4.0, 2.0, 0.0, 1.0, 2.5, 2.0, 1.5, 2.0, 1.0],
        }
    }

    pub fn effects(self) -> EffectsSettings {
        match self {
            Self::Flat => EffectsSettings {
                enabled: true,
                bass_boost_db: 0.0,
                clarity_db: 0.0,
            },
            Self::Gaming => EffectsSettings {
                enabled: true,
                bass_boost_db: 2.0,
                clarity_db: 3.0,
            },
            Self::Music => EffectsSettings {
                enabled: true,
                bass_boost_db: 3.0,
                clarity_db: 0.0,
            },
            Self::Voice => EffectsSettings {
                enabled: true,
                bass_boost_db: 0.0,
                clarity_db: 4.0,
            },
            Self::Movie => EffectsSettings {
                enabled: true,
                bass_boost_db: 4.0,
                clarity_db: 2.0,
            },
        }
    }

    pub fn apply_to(self, equalizer: &mut EqualizerSettings, effects: &mut EffectsSettings) {
        equalizer.enabled = true;
        equalizer.set_gains(self.gains_db());
        *effects = self.effects();
    }
}

#[cfg(test)]
mod tests {
    use super::AudioProfile;
    use crate::dsp::equalizer::EqualizerSettings;

    #[test]
    fn profiles_cycle_and_parse() {
        assert_eq!(AudioProfile::Flat.next(), AudioProfile::Gaming);
        assert_eq!(AudioProfile::Movie.next(), AudioProfile::Flat);
        assert_eq!(AudioProfile::parse("Gaming"), Some(AudioProfile::Gaming));
        assert_eq!(AudioProfile::parse("unknown"), None);
    }

    #[test]
    fn applying_profile_updates_equalizer_and_effects() {
        let mut eq = EqualizerSettings::default();
        let mut effects = Default::default();

        AudioProfile::Voice.apply_to(&mut eq, &mut effects);

        assert_eq!(eq.gains_db(), &AudioProfile::Voice.gains_db());
        assert_eq!(effects, AudioProfile::Voice.effects());
        assert!(!eq.is_flat());

        eq.enabled = false;
        AudioProfile::Gaming.apply_to(&mut eq, &mut effects);
        assert!(eq.enabled);
    }
}
