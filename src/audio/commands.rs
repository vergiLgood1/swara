#[derive(Debug, Clone, PartialEq)]
pub enum AudioCommand {
    Refresh,
    SetDeviceVolume {
        device_id: String,
        volume: f32,
    },
    SetDeviceChannelVolumes {
        device_id: String,
        volumes: Vec<f32>,
    },
    SetDeviceMute {
        device_id: String,
        muted: bool,
    },
    SetDefaultDevice {
        device_id: String,
    },
    SetCardProfile {
        card_id: String,
        profile_name: String,
    },
    SetStreamVolume {
        stream_id: String,
        volume: f32,
    },
    SetStreamMute {
        stream_id: String,
        muted: bool,
    },
    MoveStream {
        stream_id: String,
        device_id: String,
    },
}
