use serde::{Deserialize, Serialize};

pub const EQ_BAND_COUNT: usize = 10;
pub const EQ_FREQUENCIES_HZ: [f32; EQ_BAND_COUNT] = [
    31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];
pub const EQ_BAND_LABELS: [&str; EQ_BAND_COUNT] = [
    "31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k",
];
pub const EQ_BAND_Q: f32 = 1.4;
pub const MIN_GAIN_DB: f32 = -12.0;
pub const MAX_GAIN_DB: f32 = 12.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EqualizerSettings {
    pub enabled: bool,
    pub gains_db: [f32; EQ_BAND_COUNT],
}

impl Default for EqualizerSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            gains_db: [0.0; EQ_BAND_COUNT],
        }
    }
}

impl EqualizerSettings {
    pub fn gains_db(&self) -> &[f32; EQ_BAND_COUNT] {
        &self.gains_db
    }

    pub fn gain_db(&self, band: usize) -> Option<f32> {
        self.gains_db.get(band).copied()
    }

    pub fn set_band_gain(&mut self, band: usize, gain_db: f32) {
        if let Some(slot) = self.gains_db.get_mut(band) {
            *slot = clamp_gain(gain_db);
        }
    }

    pub fn set_gains(&mut self, gains_db: [f32; EQ_BAND_COUNT]) {
        self.gains_db = gains_db.map(clamp_gain);
    }

    pub fn reset(&mut self) {
        self.gains_db = [0.0; EQ_BAND_COUNT];
    }

    pub fn is_flat(&self) -> bool {
        self.gains_db.iter().all(|gain| gain.abs() < 0.01)
    }

    pub fn sanitize(&mut self) {
        self.gains_db = self.gains_db.map(clamp_gain);
    }
}

pub fn clamp_gain(gain_db: f32) -> f32 {
    if gain_db.is_finite() {
        gain_db.clamp(MIN_GAIN_DB, MAX_GAIN_DB)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::{EQ_BAND_COUNT, EqualizerSettings, MAX_GAIN_DB, MIN_GAIN_DB};

    #[test]
    fn defaults_to_flat_enabled_equalizer() {
        let eq = EqualizerSettings::default();
        assert!(eq.enabled);
        assert!(eq.is_flat());
        assert_eq!(eq.gains_db().len(), EQ_BAND_COUNT);
    }

    #[test]
    fn clamps_band_gains_and_ignores_invalid_bands() {
        let mut eq = EqualizerSettings::default();
        eq.set_band_gain(0, 30.0);
        eq.set_band_gain(1, -30.0);
        eq.set_band_gain(2, f32::NAN);
        eq.set_band_gain(99, 5.0);

        assert_eq!(eq.gain_db(0), Some(MAX_GAIN_DB));
        assert_eq!(eq.gain_db(1), Some(MIN_GAIN_DB));
        assert_eq!(eq.gain_db(2), Some(0.0));
        assert_eq!(eq.gain_db(99), None);
        assert!(!eq.is_flat());
    }
}
