use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::audio::{AudioSnapshot, DeviceKind};

const MAX_DEVICE_ENTRIES: usize = 40;
const MAX_STREAM_ENTRIES: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceHistoryEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub kind: DeviceKind,
    pub last_seen_unix_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamHistoryEntry {
    pub application_name: String,
    pub application_icon: Option<String>,
    pub media_name: Option<String>,
    pub device_id: String,
    pub last_seen_unix_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioHistory {
    pub devices: Vec<DeviceHistoryEntry>,
    pub streams: Vec<StreamHistoryEntry>,
}

impl AudioHistory {
    /// Record a snapshot and return true when persisted fields changed.
    pub fn record_snapshot(&mut self, snapshot: &AudioSnapshot, now_unix_secs: u64) -> bool {
        let mut changed = false;

        for device in snapshot.outputs.iter().chain(snapshot.inputs.iter()) {
            if let Some(entry) = self.devices.iter_mut().find(|entry| entry.id == device.id) {
                if entry.name != device.name
                    || entry.description != device.description
                    || entry.kind != device.kind
                {
                    entry.name = device.name.clone();
                    entry.description = device.description.clone();
                    entry.kind = device.kind;
                    changed = true;
                }
                entry.last_seen_unix_secs = now_unix_secs;
            } else {
                self.devices.push(DeviceHistoryEntry {
                    id: device.id.clone(),
                    name: device.name.clone(),
                    description: device.description.clone(),
                    kind: device.kind,
                    last_seen_unix_secs: now_unix_secs,
                });
                changed = true;
            }
        }

        for stream in &snapshot.streams {
            let key = stream.application_name.as_str();
            if let Some(entry) = self
                .streams
                .iter_mut()
                .find(|entry| entry.application_name == key)
            {
                if entry.application_icon != stream.application_icon
                    || entry.media_name != stream.media_name
                    || entry.device_id != stream.device_id
                {
                    entry.application_icon = stream.application_icon.clone();
                    entry.media_name = stream.media_name.clone();
                    entry.device_id = stream.device_id.clone();
                    changed = true;
                }
                entry.last_seen_unix_secs = now_unix_secs;
            } else {
                self.streams.push(StreamHistoryEntry {
                    application_name: stream.application_name.clone(),
                    application_icon: stream.application_icon.clone(),
                    media_name: stream.media_name.clone(),
                    device_id: stream.device_id.clone(),
                    last_seen_unix_secs: now_unix_secs,
                });
                changed = true;
            }
        }

        if changed {
            self.devices
                .sort_by_key(|entry| std::cmp::Reverse(entry.last_seen_unix_secs));
            self.streams
                .sort_by_key(|entry| std::cmp::Reverse(entry.last_seen_unix_secs));
            self.devices.truncate(MAX_DEVICE_ENTRIES);
            self.streams.truncate(MAX_STREAM_ENTRIES);
        }

        changed
    }

    pub fn recent_devices(&self, kind: Option<DeviceKind>) -> Vec<&DeviceHistoryEntry> {
        self.devices
            .iter()
            .filter(|entry| kind.is_none_or(|kind| entry.kind == kind))
            .collect()
    }

    pub fn recent_streams(&self) -> &[StreamHistoryEntry] {
        &self.streams
    }
}

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::AudioHistory;
    use crate::audio::{AudioBackend, DeviceKind};
    use crate::audio::{AudioSnapshot, MockBackend};

    fn snapshot() -> AudioSnapshot {
        let backend = MockBackend::new();
        AudioSnapshot {
            outputs: backend.list_output_devices().unwrap(),
            inputs: backend.list_input_devices().unwrap(),
            streams: backend.list_playback_streams().unwrap(),
            cards: backend.list_cards().unwrap(),
        }
    }

    #[test]
    fn records_devices_and_streams_once() {
        let mut history = AudioHistory::default();
        let snapshot = snapshot();

        assert!(history.record_snapshot(&snapshot, 100));
        assert_eq!(history.devices.len(), 3);
        assert_eq!(history.streams.len(), 2);
        assert_eq!(history.recent_devices(Some(DeviceKind::Output)).len(), 2);

        assert!(!history.record_snapshot(&snapshot, 200));
        assert_eq!(history.devices.len(), 3);
        assert_eq!(history.streams.len(), 2);
        assert!(
            history
                .devices
                .iter()
                .all(|entry| entry.last_seen_unix_secs == 200)
        );
    }

    #[test]
    fn updates_metadata_and_orders_recent_first() {
        let mut history = AudioHistory::default();
        let mut snapshot = snapshot();
        snapshot.outputs[0].name = "Renamed Speakers".into();
        snapshot.streams[0].device_id = "output-headphones".into();

        assert!(history.record_snapshot(&snapshot, 300));
        let output = history
            .recent_devices(Some(DeviceKind::Output))
            .into_iter()
            .find(|entry| entry.id == "output-speakers")
            .unwrap();
        assert_eq!(output.name, "Renamed Speakers");
        assert_eq!(history.streams[0].device_id, "output-headphones");
        assert_eq!(history.devices[0].last_seen_unix_secs, 300);
    }
}
