use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use rustfft::FftPlanner;
use rustfft::num_complex::Complex32;

pub const VISUALIZER_BANDS: usize = 24;
pub const VISUALIZER_FFT_SIZE: usize = 1024;
pub const VISUALIZER_SAMPLE_RATE: u32 = 48_000;
const MIN_FREQUENCY_HZ: f32 = 40.0;
const MAX_FREQUENCY_HZ: f32 = 16_000.0;

pub struct SpectrumAnalyzer {
    fft: Arc<dyn rustfft::Fft<f32>>,
    size: usize,
    sample_rate: f32,
    bands: usize,
    window: Vec<f32>,
    buffer: Vec<Complex32>,
    band_ranges: Vec<(usize, usize)>,
}

impl SpectrumAnalyzer {
    pub fn new(size: usize, sample_rate: u32, bands: usize) -> Self {
        let size = size.max(64).next_power_of_two();
        let bands = bands.max(1);
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(size);
        let sample_rate = sample_rate as f32;
        let bin_hz = sample_rate / size as f32;
        let max_bin = size / 2;
        let band_ranges = (0..bands)
            .map(|band| {
                let t0 = band as f32 / bands as f32;
                let t1 = (band + 1) as f32 / bands as f32;
                let low_hz = MIN_FREQUENCY_HZ * (MAX_FREQUENCY_HZ / MIN_FREQUENCY_HZ).powf(t0);
                let high_hz = MIN_FREQUENCY_HZ * (MAX_FREQUENCY_HZ / MIN_FREQUENCY_HZ).powf(t1);
                let start = ((low_hz / bin_hz).floor() as usize).clamp(1, max_bin - 1);
                let end = ((high_hz / bin_hz).ceil() as usize).clamp(start + 1, max_bin);
                (start, end)
            })
            .collect();
        let window = (0..size)
            .map(|index| {
                let angle = std::f32::consts::TAU * index as f32 / (size - 1) as f32;
                0.5 - 0.5 * angle.cos()
            })
            .collect();
        Self {
            fft,
            size,
            sample_rate,
            bands,
            window,
            buffer: vec![Complex32::new(0.0, 0.0); size],
            band_ranges,
        }
    }

    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    pub fn analyze(&mut self, samples: &[f32]) -> Vec<f32> {
        for (index, slot) in self.buffer.iter_mut().enumerate() {
            let sample = samples.get(index).copied().unwrap_or(0.0);
            *slot = Complex32::new(sample * self.window[index], 0.0);
        }
        self.fft.process(&mut self.buffer);

        let mut output = vec![0.0; self.bands];
        let normalizer = (self.size as f32 / 2.0).max(1.0);
        for (band, (start, end)) in self.band_ranges.iter().enumerate() {
            let peak = self.buffer[*start..*end]
                .iter()
                .map(|value| value.norm() / normalizer)
                .fold(0.0_f32, f32::max);
            let decibels = 20.0 * (peak + 1e-6).log10();
            output[band] = ((decibels + 60.0) / 60.0).clamp(0.0, 1.0);
        }
        output
    }
}

pub struct VisualizerController {
    bands: Arc<Mutex<Vec<f32>>>,
    child: Option<Child>,
    reader: Option<JoinHandle<()>>,
    stop: Arc<AtomicBool>,
    device: Option<String>,
}

impl VisualizerController {
    pub fn new() -> Self {
        Self {
            bands: Arc::new(Mutex::new(vec![0.0; VISUALIZER_BANDS])),
            child: None,
            reader: None,
            stop: Arc::new(AtomicBool::new(false)),
            device: None,
        }
    }

    pub fn bands(&self) -> Vec<f32> {
        self.bands
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn is_running(&self) -> bool {
        self.child.is_some()
    }

    /// Start capturing the monitor of `sink` if it changed since the last call.
    /// Passing `None` stops capture.
    pub fn set_sink(&mut self, sink: Option<&str>) {
        if let Some(child) = self.child.as_mut()
            && child.try_wait().ok().flatten().is_some()
        {
            self.child = None;
        }
        if self.device.as_deref() == sink && self.child.is_some() {
            return;
        }
        self.stop();
        let Some(sink) = sink else {
            return;
        };
        let monitor = if sink.ends_with(".monitor") {
            sink.to_string()
        } else {
            format!("{sink}.monitor")
        };
        let spawn = Command::new("parec")
            .args([
                "--device",
                &monitor,
                "--format",
                "float32le",
                "--rate",
                &VISUALIZER_SAMPLE_RATE.to_string(),
                "--channels",
                "2",
                "--latency-msec",
                "50",
                "--raw",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut child) = spawn else {
            return;
        };
        let Some(mut stdout) = child.stdout.take() else {
            let _ = child.kill();
            return;
        };
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let bands = Arc::clone(&self.bands);
        let reader = thread::Builder::new()
            .name("swara-visualizer".to_string())
            .spawn(move || {
                let mut analyzer = SpectrumAnalyzer::new(
                    VISUALIZER_FFT_SIZE,
                    VISUALIZER_SAMPLE_RATE,
                    VISUALIZER_BANDS,
                );
                let bytes_per_frame = 8;
                let mut raw = vec![0_u8; VISUALIZER_FFT_SIZE * bytes_per_frame];
                let mut mono = vec![0.0_f32; VISUALIZER_FFT_SIZE];
                let mut smoothed = vec![0.0_f32; VISUALIZER_BANDS];
                while !thread_stop.load(Ordering::Relaxed) {
                    if stdout.read_exact(&mut raw).is_err() {
                        break;
                    }
                    for (frame, chunk) in raw.chunks_exact(bytes_per_frame).enumerate() {
                        let left = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                        let right = f32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
                        mono[frame] = (left + right) * 0.5;
                    }
                    let levels = analyzer.analyze(&mono);
                    for (current, next) in smoothed.iter_mut().zip(levels) {
                        *current = if next > *current {
                            *current * 0.35 + next * 0.65
                        } else {
                            *current * 0.80 + next * 0.20
                        };
                    }
                    if let Ok(mut shared) = bands.lock() {
                        shared.clone_from(&smoothed);
                    }
                }
                if let Ok(mut shared) = bands.lock() {
                    shared.fill(0.0);
                }
            })
            .ok();
        self.child = Some(child);
        self.reader = reader;
        self.stop = stop;
        self.device = Some(sink.to_string());
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
        if let Ok(mut bands) = self.bands.lock() {
            bands.fill(0.0);
        }
        self.device = None;
    }
}

impl Default for VisualizerController {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for VisualizerController {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::{SpectrumAnalyzer, VISUALIZER_BANDS, VISUALIZER_FFT_SIZE, VISUALIZER_SAMPLE_RATE};

    #[test]
    fn sine_wave_peaks_in_expected_band() {
        let mut analyzer = SpectrumAnalyzer::new(
            VISUALIZER_FFT_SIZE,
            VISUALIZER_SAMPLE_RATE,
            VISUALIZER_BANDS,
        );
        let frequency = 1000.0_f32;
        let samples = (0..VISUALIZER_FFT_SIZE)
            .map(|index| {
                (std::f32::consts::TAU * frequency * index as f32 / VISUALIZER_SAMPLE_RATE as f32)
                    .sin()
            })
            .collect::<Vec<_>>();

        let bands = analyzer.analyze(&samples);
        let (peak_index, _) = bands
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.total_cmp(right.1))
            .unwrap();
        let expected_band = (0..VISUALIZER_BANDS)
            .find(|band| {
                let t = *band as f32 / VISUALIZER_BANDS as f32;
                40.0 * (16_000.0_f32 / 40.0).powf(t) <= frequency
                    && 40.0
                        * (16_000.0_f32 / 40.0).powf((*band + 1) as f32 / VISUALIZER_BANDS as f32)
                        >= frequency
            })
            .unwrap_or(0);
        assert!(bands[peak_index] > 0.4);
        assert!((peak_index as isize - expected_band as isize).abs() <= 1);
        assert!(bands.iter().all(|value| (0.0..=1.0).contains(value)));
    }

    #[test]
    fn silence_produces_empty_bands() {
        let mut analyzer = SpectrumAnalyzer::new(1024, 48_000, VISUALIZER_BANDS);
        let bands = analyzer.analyze(&[0.0; 1024]);
        assert!(bands.iter().all(|value| *value < 0.05));
    }
}
