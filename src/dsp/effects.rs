use serde::{Deserialize, Serialize};

pub const MAX_BOOST_DB: f32 = 12.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EffectsSettings {
    pub enabled: bool,
    pub bass_boost_db: f32,
    pub clarity_db: f32,
}

impl Default for EffectsSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            bass_boost_db: 0.0,
            clarity_db: 0.0,
        }
    }
}

impl EffectsSettings {
    pub fn bass_boost_db(&self) -> f32 {
        self.bass_boost_db
    }

    pub fn clarity_db(&self) -> f32 {
        self.clarity_db
    }

    pub fn set_bass_boost(&mut self, gain_db: f32) {
        self.bass_boost_db = clamp_boost(gain_db);
    }

    pub fn set_clarity(&mut self, gain_db: f32) {
        self.clarity_db = clamp_boost(gain_db);
    }

    pub fn is_neutral(&self) -> bool {
        self.bass_boost_db.abs() < 0.01 && self.clarity_db.abs() < 0.01
    }

    pub fn sanitize(&mut self) {
        self.bass_boost_db = clamp_boost(self.bass_boost_db);
        self.clarity_db = clamp_boost(self.clarity_db);
    }
}

pub fn clamp_boost(gain_db: f32) -> f32 {
    if gain_db.is_finite() {
        gain_db.clamp(0.0, MAX_BOOST_DB)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::{EffectsSettings, MAX_BOOST_DB};

    #[test]
    fn clamps_effect_levels() {
        let mut effects = EffectsSettings::default();
        assert!(effects.is_neutral());

        effects.set_bass_boost(25.0);
        effects.set_clarity(-4.0);
        assert_eq!(effects.bass_boost_db(), MAX_BOOST_DB);
        assert_eq!(effects.clarity_db(), 0.0);
        assert!(!effects.is_neutral());
    }
}
