use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            "icons/playback.svg" => include_bytes!("../assets/icons/playback.svg"),
            "icons/recording.svg" => include_bytes!("../assets/icons/recording.svg"),
            "icons/devices.svg" => include_bytes!("../assets/icons/devices.svg"),
            "icons/dsp.svg" => include_bytes!("../assets/icons/dsp.svg"),
            "icons/history.svg" => include_bytes!("../assets/icons/history.svg"),
            "icons/settings.svg" => include_bytes!("../assets/icons/settings.svg"),
            "icons/volume.svg" => include_bytes!("../assets/icons/volume.svg"),
            "icons/mute.svg" => include_bytes!("../assets/icons/mute.svg"),
            _ => return Ok(None),
        };

        Ok(Some(Cow::Borrowed(bytes)))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
