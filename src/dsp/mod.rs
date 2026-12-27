pub mod effects;
pub mod equalizer;
pub mod filter_chain;
pub mod profiles;
pub mod visualizer;

pub use effects::{EffectsSettings, MAX_BOOST_DB};
pub use equalizer::{
    EQ_BAND_COUNT, EQ_BAND_LABELS, EQ_FREQUENCIES_HZ, EqualizerSettings, MAX_GAIN_DB, MIN_GAIN_DB,
};
pub use filter_chain::{
    DSP_SINK_NAME, DspError, FilterChainManager, dsp_is_active, render_filter_chain_config,
};
pub use profiles::AudioProfile;
pub use visualizer::{SpectrumAnalyzer, VISUALIZER_BANDS, VisualizerController};
