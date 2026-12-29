use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{AudioHistory, Preferences};

const PREFERENCES_FILE: &str = "preferences.json";
const HISTORY_FILE: &str = "history.json";

#[derive(Debug)]
pub enum ConfigError {
    Io(io::Error),
    Serialize(serde_json::Error),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "config I/O error: {error}"),
            Self::Serialize(error) => write!(f, "config serialization error: {error}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<io::Error> for ConfigError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for ConfigError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialize(error)
    }
}

#[derive(Debug, Clone)]
pub struct ConfigStore {
    directory: PathBuf,
}

impl ConfigStore {
    pub fn default_location() -> Self {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| !path.as_os_str().is_empty())
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .filter(|path| !path.as_os_str().is_empty())
                    .map(|home| home.join(".config"))
            })
            .unwrap_or_else(|| PathBuf::from("."));
        Self::with_dir(base.join("swara"))
    }

    pub fn with_dir(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    pub fn preferences_path(&self) -> PathBuf {
        self.directory.join(PREFERENCES_FILE)
    }

    pub fn history_path(&self) -> PathBuf {
        self.directory.join(HISTORY_FILE)
    }

    pub fn load_preferences(&self) -> Preferences {
        read_json(&self.preferences_path()).unwrap_or_default()
    }

    pub fn save_preferences(&self, preferences: &Preferences) -> Result<(), ConfigError> {
        write_json(&self.preferences_path(), preferences)
    }

    pub fn load_history(&self) -> AudioHistory {
        read_json(&self.history_path()).unwrap_or_default()
    }

    pub fn save_history(&self, history: &AudioHistory) -> Result<(), ConfigError> {
        write_json(&self.history_path(), history)
    }
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), ConfigError> {
    let parent = path
        .parent()
        .ok_or_else(|| ConfigError::Io(io::Error::other("config path has no parent")))?;
    fs::create_dir_all(parent)?;
    let contents = serde_json::to_vec_pretty(value)?;
    let temp_path = path.with_extension(format!("json.tmp.{}", std::process::id()));
    fs::write(&temp_path, contents)?;
    if let Err(error) = fs::rename(&temp_path, path) {
        let _ = fs::remove_file(&temp_path);
        return Err(ConfigError::Io(error));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::ConfigStore;
    use crate::audio::DeviceKind;
    use crate::config::{AudioHistory, Preferences};

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("swara-test-{name}-{}-{unique}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn roundtrips_preferences_and_history() {
        let directory = temp_dir("roundtrip");
        let store = ConfigStore::with_dir(&directory);
        let mut preferences = Preferences::default();
        preferences.set_accent(crate::config::Accent::Teal);
        preferences.set_theme_mode(crate::config::ThemeMode::Swara);
        preferences.set_preferred_device(DeviceKind::Output, Some("output-headphones"));
        preferences.set_restore_preferred_devices(false);
        let mut history = AudioHistory::default();
        history.devices.push(crate::config::DeviceHistoryEntry {
            id: "output-speakers".into(),
            name: "Speakers".into(),
            description: "alsa_output.speakers".into(),
            kind: DeviceKind::Output,
            last_seen_unix_secs: 42,
        });

        store.save_preferences(&preferences).unwrap();
        store.save_history(&history).unwrap();

        assert_eq!(store.load_preferences(), preferences);
        assert_eq!(store.load_history(), history);
        assert!(store.preferences_path().exists());
        assert!(store.history_path().exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn ignores_legacy_dsp_preferences() {
        let directory = temp_dir("legacy-dsp");
        let store = ConfigStore::with_dir(&directory);
        fs::write(
            store.preferences_path(),
            r#"{
                "accent": "teal",
                "theme_mode": "swara",
                "preferred_output": "output-headphones",
                "visualizer_enabled": true,
                "active_profile": "music",
                "equalizer": { "enabled": true, "gains_db": [3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] },
                "effects": { "enabled": true, "bass_boost_db": 4.0, "clarity_db": 2.0 }
            }"#,
        )
        .unwrap();

        let preferences = store.load_preferences();

        assert_eq!(preferences.accent(), crate::config::Accent::Teal);
        assert_eq!(preferences.theme_mode(), crate::config::ThemeMode::Swara);
        assert_eq!(
            preferences.preferred_device(DeviceKind::Output),
            Some("output-headphones")
        );
        assert!(preferences.tray_enabled());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn missing_or_corrupt_files_fall_back_to_defaults() {
        let directory = temp_dir("corrupt");
        let store = ConfigStore::with_dir(&directory);
        assert_eq!(store.load_preferences(), Preferences::default());
        assert_eq!(store.load_history(), AudioHistory::default());

        fs::write(store.preferences_path(), b"{not json").unwrap();
        fs::write(store.history_path(), b"[]").unwrap();
        assert_eq!(store.load_preferences(), Preferences::default());
        assert_eq!(store.load_history(), AudioHistory::default());
        fs::remove_dir_all(directory).unwrap();
    }
}
