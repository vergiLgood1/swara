use swara::audio::{AudioBackend, MockBackend};

fn main() -> Result<(), swara::audio::AudioError> {
    let backend = MockBackend::new();

    println!("Swara demo (mock audio backend)");

    println!("\nOutput devices:");
    for device in backend.list_output_devices()? {
        let default = if device.is_default { " [default]" } else { "" };
        let muted = if device.muted { " [muted]" } else { "" };
        println!(
            "  - {} ({}) {}%{}{}",
            device.name,
            device.id,
            (device.volume * 100.0).round(),
            default,
            muted
        );
    }

    println!("\nInput devices:");
    for device in backend.list_input_devices()? {
        let default = if device.is_default { " [default]" } else { "" };
        let muted = if device.muted { " [muted]" } else { "" };
        println!(
            "  - {} ({}) {}%{}{}",
            device.name,
            device.id,
            (device.volume * 100.0).round(),
            default,
            muted
        );
    }

    println!("\nPlayback streams:");
    for stream in backend.list_playback_streams()? {
        let muted = if stream.muted { " [muted]" } else { "" };
        println!(
            "  - {} -> {} {}%{}",
            stream.application_name,
            stream.device_id,
            (stream.volume * 100.0).round(),
            muted
        );
    }

    Ok(())
}
