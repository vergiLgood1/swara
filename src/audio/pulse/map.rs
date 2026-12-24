use std::ffi::CStr;

use pulseaudio::protocol::{
    ChannelVolume, Prop, Props, ServerInfo, SinkInfo, SinkInputInfo, SourceInfo, Volume,
};

use crate::audio::{AudioDevice, AudioStream, DeviceKind};

pub(super) fn outputs(sinks: &[SinkInfo], server: &ServerInfo) -> Vec<AudioDevice> {
    let default = server.default_sink_name.as_deref();
    sinks
        .iter()
        .map(|sink| AudioDevice {
            id: cstr_to_string(sink.name.as_c_str()),
            name: display_name(sink.name.as_c_str(), sink.description.as_deref()),
            description: cstr_to_string(sink.name.as_c_str()),
            kind: DeviceKind::Output,
            is_default: is_default(sink.name.as_c_str(), default),
            muted: sink.muted,
            volume: average_volume(&sink.cvolume),
            channels: sink.sample_spec.channels,
        })
        .collect()
}

pub(super) fn inputs(sources: &[SourceInfo], server: &ServerInfo) -> Vec<AudioDevice> {
    let default = server.default_source_name.as_deref();
    sources
        .iter()
        .filter(|source| {
            source.monitor_of_sink_index.is_none() && source.monitor_of_sink_name.is_none()
        })
        .map(|source| AudioDevice {
            id: cstr_to_string(source.name.as_c_str()),
            name: display_name(source.name.as_c_str(), source.description.as_deref()),
            description: cstr_to_string(source.name.as_c_str()),
            kind: DeviceKind::Input,
            is_default: is_default(source.name.as_c_str(), default),
            muted: source.muted,
            volume: average_volume(&source.cvolume),
            channels: source.sample_spec.channels,
        })
        .collect()
}

pub(super) fn streams(inputs: &[SinkInputInfo], sinks: &[SinkInfo]) -> Vec<AudioStream> {
    inputs
        .iter()
        .map(|input| {
            let application_name = prop_string(&input.props, Prop::ApplicationName)
                .or_else(|| non_empty_string(input.name.as_c_str()))
                .unwrap_or_else(|| "Unknown application".to_string());
            let application_icon = prop_string(&input.props, Prop::ApplicationIconName);
            let media_name = prop_string(&input.props, Prop::MediaName)
                .or_else(|| prop_string(&input.props, Prop::MediaTitle));
            let device_id = sinks
                .iter()
                .find(|sink| sink.index == input.sink_index)
                .map(|sink| cstr_to_string(sink.name.as_c_str()))
                .unwrap_or_else(|| input.sink_index.to_string());

            AudioStream {
                id: input.index.to_string(),
                application_name,
                application_icon,
                media_name,
                device_id,
                volume: average_volume(&input.cvolume),
                muted: input.muted,
            }
        })
        .collect()
}

/// Convert PulseAudio's wire volume to the normalized UI percentage.
///
/// The wire value is a percentage of `Volume::NORM` (for example `pactl` 60%
/// is `0.6 * NORM`). `Volume::to_linear` applies PulseAudio's cubic amplitude
/// curve and must not be used for the percentage shown in the UI.
pub(super) fn volume_fraction(volume: Volume) -> f32 {
    let fraction = volume.as_u32() as f32 / Volume::NORM.as_u32() as f32;
    if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub(super) fn fraction_to_volume(fraction: f32) -> Volume {
    if !fraction.is_finite() {
        return Volume::MUTED;
    }
    let raw = (fraction.clamp(0.0, 1.0) * Volume::NORM.as_u32() as f32).round() as u32;
    Volume::from_u32_clamped(raw)
}

pub(super) fn average_volume(cvolume: &ChannelVolume) -> f32 {
    let volumes = cvolume.channels();
    if volumes.is_empty() {
        return 0.0;
    }
    let average = volumes.iter().copied().map(volume_fraction).sum::<f32>() / volumes.len() as f32;
    if average.is_finite() {
        average.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub(super) fn uniform_channel_volume(volume: f32, channels: u8) -> ChannelVolume {
    let volume = fraction_to_volume(volume);
    let mut cvolume = ChannelVolume::empty();
    for _ in 0..channels.max(1) {
        cvolume.push(volume);
    }
    cvolume
}

fn cstr_to_string(value: &CStr) -> String {
    value.to_string_lossy().into_owned()
}

fn non_empty_string(value: &CStr) -> Option<String> {
    let value = value.to_string_lossy();
    if value.is_empty() {
        None
    } else {
        Some(value.into_owned())
    }
}

fn display_name(name: &CStr, description: Option<&CStr>) -> String {
    description
        .and_then(non_empty_string)
        .unwrap_or_else(|| cstr_to_string(name))
}

fn is_default(name: &CStr, default: Option<&CStr>) -> bool {
    default.is_some_and(|default| default == name)
}

fn prop_string(props: &Props, prop: Prop) -> Option<String> {
    let raw = props.get(prop)?;
    let end = raw.iter().position(|&byte| byte == 0).unwrap_or(raw.len());
    if end == 0 {
        return None;
    }
    Some(String::from_utf8_lossy(&raw[..end]).into_owned())
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    use pulseaudio::protocol::{ChannelVolume, Prop, Props, Volume};

    use super::{
        average_volume, fraction_to_volume, inputs, outputs, streams, uniform_channel_volume,
        volume_fraction,
    };
    use crate::audio::DeviceKind;
    use crate::audio::pulse::test_support::{
        bare_stream_input_fixture, server_fixture, sink_fixture, source_fixture,
        stream_input_fixture, unnamed_stream_input_fixture,
    };

    fn sink_with_description(description: Option<CString>) -> pulseaudio::protocol::SinkInfo {
        let mut sink = sink_fixture();
        sink.description = description;
        sink
    }

    #[test]
    fn maps_sink_with_description_and_default_flag() {
        let device = outputs(&[sink_fixture()], &server_fixture()).remove(0);
        assert_eq!(device.id, "alsa_output.speakers");
        assert_eq!(device.name, "Speakers");
        assert_eq!(device.description, "alsa_output.speakers");
        assert_eq!(device.kind, DeviceKind::Output);
        assert!(device.is_default);
        assert_eq!(device.channels, 2);
        assert_eq!(device.volume, 0.5);
    }

    #[test]
    fn description_falls_back_to_name_when_missing_or_empty() {
        for description in [None, Some(CString::new("").unwrap())] {
            let device =
                outputs(&[sink_with_description(description)], &server_fixture()).remove(0);
            assert_eq!(device.name, "alsa_output.speakers");
        }
    }

    #[test]
    fn inputs_exclude_monitor_sources() {
        let mapped = inputs(
            &[source_fixture(false), source_fixture(true)],
            &server_fixture(),
        );
        assert_eq!(mapped.len(), 1);
        assert_eq!(mapped[0].id, "alsa_input.mic");
        assert_eq!(mapped[0].kind, DeviceKind::Input);
        assert!(mapped[0].is_default);
    }

    #[test]
    fn averages_channel_volumes_and_clamps_above_one() {
        let mut mixed = ChannelVolume::empty();
        mixed.push(Volume::NORM);
        mixed.push(Volume::MUTED);
        assert_eq!(average_volume(&mixed), 0.5);

        let mut amplified = ChannelVolume::empty();
        amplified.push(Volume::from_u32_clamped(u32::MAX));
        assert_eq!(average_volume(&amplified), 1.0);

        assert_eq!(average_volume(&ChannelVolume::empty()), 0.0);
    }

    #[test]
    fn volume_uses_pulse_percentage_not_cubic_amplitude() {
        assert!((volume_fraction(fraction_to_volume(0.6)) - 0.6).abs() < 0.001);
        assert_eq!(fraction_to_volume(0.0), Volume::MUTED);
        assert_eq!(fraction_to_volume(1.0), Volume::NORM);

        let mut channels = ChannelVolume::empty();
        channels.push(fraction_to_volume(0.6));
        channels.push(fraction_to_volume(0.6));
        assert!((average_volume(&channels) - 0.6).abs() < 0.001);
        assert_eq!(fraction_to_volume(f32::NAN), Volume::MUTED);
    }

    #[test]
    fn maps_stream_props_and_sink_name() {
        let stream = streams(&[stream_input_fixture()], &[sink_fixture()]).remove(0);
        assert_eq!(stream.id, "7");
        assert_eq!(stream.application_name, "Firefox");
        assert_eq!(stream.application_icon.as_deref(), Some("firefox"));
        assert_eq!(stream.media_name.as_deref(), Some("YouTube"));
        assert_eq!(stream.device_id, "alsa_output.speakers");
        assert!((stream.volume - 0.25).abs() < 0.001);
        assert!(!stream.muted);
    }

    #[test]
    fn stream_falls_back_for_missing_props_and_missing_sink() {
        let stream = streams(&[bare_stream_input_fixture()], &[]).remove(0);
        assert_eq!(stream.application_name, "PlayStream");
        assert_eq!(stream.application_icon, None);
        assert_eq!(stream.media_name, None);
        assert_eq!(stream.device_id, "3");

        let empty_name = streams(&[unnamed_stream_input_fixture()], &[]).remove(0);
        assert_eq!(empty_name.application_name, "Unknown application");
    }

    #[test]
    fn stream_uses_media_title_when_media_name_is_missing() {
        let mut input = stream_input_fixture();
        let mut props = Props::new();
        props.set(Prop::ApplicationName, c"Firefox");
        props.set(Prop::MediaTitle, c"Title");
        input.props = props;

        let stream = streams(&[input], &[]).remove(0);
        assert_eq!(stream.media_name.as_deref(), Some("Title"));
    }

    #[test]
    fn uniform_channel_volume_fills_requested_channels() {
        let cvolume = uniform_channel_volume(0.5, 2);
        assert_eq!(cvolume.channels().len(), 2);
        assert!(
            cvolume
                .channels()
                .iter()
                .all(|volume| (volume_fraction(*volume) - 0.5).abs() < 0.001)
        );

        assert_eq!(uniform_channel_volume(0.5, 0).channels().len(), 1);
    }
}
