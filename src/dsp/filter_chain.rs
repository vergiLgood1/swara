use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use super::effects::EffectsSettings;
use super::equalizer::{EQ_BAND_Q, EQ_FREQUENCIES_HZ, EqualizerSettings};

pub const DSP_SINK_NAME: &str = "swara_dsp_input";
const DSP_OUTPUT_NAME: &str = "swara_dsp_output";

#[derive(Debug)]
pub enum DspError {
    Io(io::Error),
    Spawn(io::Error),
    MissingTarget,
}

impl fmt::Display for DspError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "DSP config error: {error}"),
            Self::Spawn(error) => write!(f, "failed to start PipeWire filter chain: {error}"),
            Self::MissingTarget => write!(f, "no output device available for DSP"),
        }
    }
}

impl std::error::Error for DspError {}

impl From<io::Error> for DspError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub fn dsp_is_active(equalizer: &EqualizerSettings, effects: &EffectsSettings) -> bool {
    equalizer.enabled && (!equalizer.is_flat() || (effects.enabled && !effects.is_neutral()))
}

/// Render a standalone PipeWire filter-chain config for the given settings.
pub fn render_filter_chain_config(
    equalizer: &EqualizerSettings,
    effects: &EffectsSettings,
    target_sink: &str,
) -> String {
    let target = escape_config_string(target_sink);
    let mut nodes = Vec::new();
    let mut names = Vec::new();

    for (index, frequency) in EQ_FREQUENCIES_HZ.iter().enumerate() {
        let gain = equalizer.gains_db()[index];
        let name = format!("eq_{index}");
        nodes.push(format!(
            "                    {{ type = builtin name = {name} label = bq_peaking control = {{ \"Freq\" = {frequency:.1} \"Q\" = {EQ_BAND_Q:.2} \"Gain\" = {gain:.2} }} }}"
        ));
        names.push(name);
    }

    if effects.enabled && effects.bass_boost_db().abs() >= 0.01 {
        nodes.push(format!(
            "                    {{ type = builtin name = bass_boost label = bq_lowshelf control = {{ \"Freq\" = 90.0 \"Q\" = 0.70 \"Gain\" = {:.2} }} }}",
            effects.bass_boost_db()
        ));
        names.push("bass_boost".to_string());
    }

    if effects.enabled && effects.clarity_db().abs() >= 0.01 {
        nodes.push(format!(
            "                    {{ type = builtin name = clarity label = bq_peaking control = {{ \"Freq\" = 3000.0 \"Q\" = 1.10 \"Gain\" = {:.2} }} }}",
            effects.clarity_db()
        ));
        names.push("clarity".to_string());
    }

    let links = names
        .windows(2)
        .map(|pair| {
            format!(
                "                    {{ output = \"{}:Out\" input = \"{}:In\" }}",
                pair[0], pair[1]
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"# Swara DSP filter chain (generated)
context.properties = {{ log.level = 0 }}
context.spa-libs = {{
    audio.convert.* = audioconvert/libspa-audioconvert
    support.*       = support/libspa-support
}}
context.modules = [
    {{ name = libpipewire-module-protocol-native }}
    {{ name = libpipewire-module-client-node }}
    {{ name = libpipewire-module-adapter }}
    {{ name = libpipewire-module-filter-chain
        args = {{
            node.description = "Swara Equalizer"
            media.name       = "Swara Equalizer"
            filter.graph = {{
                nodes = [
{nodes}
                ]
                links = [
{links}
                ]
            }}
            audio.channels = 2
            audio.position = [ FL FR ]
            capture.props = {{
                node.name   = "{DSP_SINK_NAME}"
                node.description = "Swara DSP"
                media.class = Audio/Sink
            }}
            playback.props = {{
                node.name   = "{DSP_OUTPUT_NAME}"
                node.passive = true
                target.object = "{target}"
            }}
        }}
    }}
]
"#,
        nodes = nodes.join("\n"),
    )
}

fn escape_config_string(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_control())
        .flat_map(|character| match character {
            '"' => vec!['\\', '"'],
            '\\' => vec!['\\', '\\'],
            other => vec![other],
        })
        .collect()
}

pub struct FilterChainManager {
    config_path: PathBuf,
    child: Option<Child>,
    applied_config: Option<String>,
    target: Option<String>,
    last_error: Option<String>,
}

impl FilterChainManager {
    pub fn new(config_dir: impl Into<PathBuf>) -> Self {
        let config_path = config_dir.into().join("filter-chain.conf");
        Self {
            config_path,
            child: None,
            applied_config: None,
            target: None,
            last_error: None,
        }
    }

    pub fn config_path(&self) -> &Path {
        &self.config_path
    }

    pub fn is_running(&self) -> bool {
        self.child.is_some()
    }

    pub fn target(&self) -> Option<&str> {
        self.target.as_deref()
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    /// Apply settings to the pipeline. Returns true when DSP should receive
    /// playback streams.
    pub fn apply(
        &mut self,
        equalizer: &EqualizerSettings,
        effects: &EffectsSettings,
        target_sink: Option<&str>,
    ) -> Result<bool, DspError> {
        self.reap_exited();
        if !dsp_is_active(equalizer, effects) {
            self.stop();
            self.last_error = None;
            return Ok(false);
        }
        let target_sink = target_sink.ok_or(DspError::MissingTarget)?;
        let config = render_filter_chain_config(equalizer, effects, target_sink);

        if self.child.is_some()
            && self.target.as_deref() == Some(target_sink)
            && self.applied_config.as_deref() == Some(config.as_str())
        {
            self.last_error = None;
            return Ok(true);
        }

        self.write_config(&config)?;
        self.stop_child();
        let child = Command::new("pipewire")
            .arg("-c")
            .arg(&self.config_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(DspError::Spawn)?;
        self.child = Some(child);
        self.applied_config = Some(config);
        self.target = Some(target_sink.to_string());
        self.last_error = None;
        Ok(true)
    }

    pub fn stop(&mut self) {
        self.stop_child();
        self.applied_config = None;
        self.target = None;
    }

    fn write_config(&self, config: &str) -> Result<(), DspError> {
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let temp_path = self
            .config_path
            .with_extension(format!("conf.tmp.{}", std::process::id()));
        fs::write(&temp_path, config)?;
        if let Err(error) = fs::rename(&temp_path, &self.config_path) {
            let _ = fs::remove_file(&temp_path);
            return Err(DspError::Io(error));
        }
        Ok(())
    }

    fn reap_exited(&mut self) {
        let exited = self
            .child
            .as_mut()
            .and_then(|child| child.try_wait().ok().flatten())
            .is_some();
        if exited {
            self.child = None;
            self.applied_config = None;
            self.target = None;
            self.last_error = Some("PipeWire filter chain exited".to_string());
        }
    }

    fn stop_child(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for FilterChainManager {
    fn drop(&mut self) {
        self.stop_child();
    }
}

#[cfg(test)]
mod tests {
    use super::{DSP_SINK_NAME, dsp_is_active, render_filter_chain_config};
    use crate::dsp::{EffectsSettings, EqualizerSettings};

    #[test]
    fn flat_settings_are_inactive() {
        let eq = EqualizerSettings::default();
        let effects = EffectsSettings::default();
        assert!(!dsp_is_active(&eq, &effects));

        let mut boosted = eq.clone();
        boosted.set_band_gain(2, 3.0);
        assert!(dsp_is_active(&boosted, &effects));
        assert!(dsp_is_active(
            &eq,
            &EffectsSettings {
                bass_boost_db: 3.0,
                ..Default::default()
            }
        ));
        let mut disabled = boosted.clone();
        disabled.enabled = false;
        assert!(!dsp_is_active(&disabled, &effects));
    }

    #[test]
    fn renders_valid_filter_graph_with_target_and_effects() {
        let mut eq = EqualizerSettings::default();
        eq.set_band_gain(0, 4.0);
        let effects = EffectsSettings {
            enabled: true,
            bass_boost_db: 3.0,
            clarity_db: 2.0,
        };

        let config = render_filter_chain_config(&eq, &effects, "alsa_output.speakers");

        assert!(config.contains(DSP_SINK_NAME));
        assert!(config.contains("bq_peaking"));
        assert!(config.contains("bq_lowshelf"));
        assert!(config.contains("target.object = \"alsa_output.speakers\""));
        assert!(config.contains("output = \"eq_8:Out\" input = \"eq_9:In\""));
        assert!(config.contains("output = \"eq_9:Out\" input = \"bass_boost:In\""));
        assert!(config.contains("output = \"bass_boost:Out\" input = \"clarity:In\""));
    }
}
