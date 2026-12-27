use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};

use gpui::{Rgba, rgb, rgba};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub bg: Rgba,
    pub sidebar: Rgba,
    pub surface: Rgba,
    pub surface_raised: Rgba,
    pub surface_hover: Rgba,
    pub border: Rgba,
    pub track: Rgba,
    pub text: Rgba,
    pub text_muted: Rgba,
    pub text_faint: Rgba,
    pub accent: Rgba,
    pub success: Rgba,
    pub danger: Rgba,
    pub overlay: Rgba,
}

impl Palette {
    pub fn builtin(accent: Rgba) -> Self {
        Self {
            bg: rgb(0x141318),
            sidebar: rgb(0x0f0d13),
            surface: rgb(0x1c1b20),
            surface_raised: rgb(0x28262d),
            surface_hover: rgb(0x34323a),
            border: rgb(0x322f38),
            track: rgb(0x3a373f),
            text: rgb(0xe6e1e9),
            text_muted: rgb(0xb9b3c1),
            text_faint: rgb(0x938f99),
            accent,
            success: rgb(0x8ed6a8),
            danger: rgb(0xffb4ab),
            overlay: rgba(0xffffff0a),
        }
    }

    pub fn from_caelestia(scheme: &CaelestiaScheme, fallback_accent: Rgba) -> Self {
        let fallback = Self::builtin(fallback_accent);
        let bg = scheme
            .color(&["background", "surface", "base"])
            .unwrap_or(fallback.bg);
        let sidebar = scheme
            .color(&["surfaceContainerLowest", "crust", "mantle", "background"])
            .unwrap_or(fallback.sidebar);
        let surface = scheme
            .color(&["surfaceContainerLow", "surfaceContainer", "surface"])
            .unwrap_or(fallback.surface);
        let surface_raised = scheme
            .color(&["surfaceContainerHigh", "surfaceContainer", "surface1"])
            .unwrap_or(fallback.surface_raised);
        let surface_hover = scheme
            .color(&["surfaceContainerHighest", "surfaceBright", "surface2"])
            .unwrap_or(fallback.surface_hover);
        let border = scheme
            .color(&["outlineVariant", "surfaceVariant"])
            .unwrap_or(fallback.border);
        let track = scheme
            .color(&["surfaceVariant", "outlineVariant"])
            .unwrap_or(fallback.track);
        let text = scheme
            .color(&["onSurface", "text", "onBackground"])
            .unwrap_or(fallback.text);
        let text_muted = scheme
            .color(&["onSurfaceVariant", "subtext1"])
            .unwrap_or(fallback.text_muted);
        let text_faint = scheme
            .color(&["outline", "subtext0"])
            .unwrap_or(fallback.text_faint);
        let accent = scheme
            .color(&["primary", "primaryFixedDim"])
            .unwrap_or(fallback.accent);
        let success = scheme.color(&["success"]).unwrap_or(fallback.success);
        let danger = scheme.color(&["error"]).unwrap_or(fallback.danger);

        Self {
            bg,
            sidebar,
            surface,
            surface_raised,
            surface_hover,
            border,
            track,
            text,
            text_muted,
            text_faint,
            accent,
            success,
            danger,
            overlay: text.opacity(0.06),
        }
    }
}

fn shared_palette() -> &'static RwLock<Palette> {
    static PALETTE: OnceLock<RwLock<Palette>> = OnceLock::new();
    PALETTE.get_or_init(|| RwLock::new(Palette::builtin(rgb(0xcdbdff))))
}

pub fn palette() -> Palette {
    match shared_palette().read() {
        Ok(current) => *current,
        Err(poisoned) => *poisoned.into_inner(),
    }
}

pub fn set_palette(next: Palette) {
    let lock = shared_palette();
    match lock.write() {
        Ok(mut current) => *current = next,
        Err(poisoned) => *poisoned.into_inner() = next,
    }
}

pub fn bg() -> Rgba {
    palette().bg
}

pub fn sidebar() -> Rgba {
    palette().sidebar
}

pub fn surface() -> Rgba {
    palette().surface
}

pub fn surface_raised() -> Rgba {
    palette().surface_raised
}

pub fn surface_hover() -> Rgba {
    palette().surface_hover
}

pub fn border() -> Rgba {
    palette().border
}

pub fn track() -> Rgba {
    palette().track
}

pub fn text() -> Rgba {
    palette().text
}

pub fn text_muted() -> Rgba {
    palette().text_muted
}

pub fn text_faint() -> Rgba {
    palette().text_faint
}

pub fn accent() -> Rgba {
    palette().accent
}

pub fn success() -> Rgba {
    palette().success
}

pub fn danger() -> Rgba {
    palette().danger
}

pub fn overlay() -> Rgba {
    palette().overlay
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaelestiaScheme {
    name: String,
    mode: String,
    variant: String,
    colours: BTreeMap<String, String>,
    source: PathBuf,
}

impl CaelestiaScheme {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn mode(&self) -> &str {
        &self.mode
    }

    pub fn variant(&self) -> &str {
        &self.variant
    }

    pub fn source(&self) -> &Path {
        &self.source
    }

    fn color(&self, keys: &[&str]) -> Option<Rgba> {
        keys.iter()
            .find_map(|key| self.colours.get(*key).and_then(|value| parse_hex(value)))
    }
}

#[derive(Debug, Deserialize)]
struct RawJsonScheme {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    variant: Option<String>,
    colours: BTreeMap<String, String>,
}

fn parse_hex(raw: &str) -> Option<Rgba> {
    let hex = raw.trim().trim_start_matches('#');
    if !matches!(hex.len(), 6 | 8) || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    if hex.len() == 6 {
        Some(rgb(value))
    } else {
        Some(rgba(value))
    }
}

fn normalize_colour(raw: &str) -> Option<String> {
    let hex = raw.trim().trim_start_matches('#');
    if matches!(hex.len(), 6 | 8) && hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Some(hex.to_ascii_lowercase())
    } else {
        None
    }
}

fn collect_colours<I>(entries: I) -> BTreeMap<String, String>
where
    I: IntoIterator<Item = (String, String)>,
{
    entries
        .into_iter()
        .filter_map(|(key, value)| {
            let key = key.trim().to_string();
            if key.is_empty() {
                return None;
            }
            normalize_colour(&value).map(|value| (key, value))
        })
        .collect()
}

fn infer_mode(colours: &BTreeMap<String, String>) -> String {
    let background = colours
        .get("background")
        .or_else(|| colours.get("surface"))
        .and_then(|value| parse_hex(value));
    let Some(background) = background else {
        return "dark".to_string();
    };
    let luminance = 0.2126 * background.r + 0.7152 * background.g + 0.0722 * background.b;
    if luminance > 0.5 { "light" } else { "dark" }.to_string()
}

fn parse_json_scheme(text: &str, source: &Path) -> Option<CaelestiaScheme> {
    let raw: RawJsonScheme = serde_json::from_str(text).ok()?;
    let colours = collect_colours(raw.colours);
    if colours.is_empty() {
        return None;
    }
    let name = raw
        .name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "Caelestia".to_string());
    let mode = raw
        .mode
        .filter(|mode| !mode.trim().is_empty())
        .unwrap_or_else(|| infer_mode(&colours));
    let variant = raw.variant.unwrap_or_default();
    Some(CaelestiaScheme {
        name,
        mode,
        variant,
        colours,
        source: source.to_path_buf(),
    })
}

fn parse_lua_string(raw: &str) -> Option<&str> {
    let quote = raw.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &raw[quote.len_utf8()..];
    let end = rest.find(quote)?;
    Some(&rest[..end])
}

fn parse_lua_scheme(text: &str, source: &Path) -> Option<CaelestiaScheme> {
    let mut entries = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("--") {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key
            .trim()
            .trim_matches(|character| character == '"' || character == '\'');
        if key.is_empty()
            || !key
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '_')
        {
            continue;
        }
        let value = value.trim().trim_end_matches(',');
        let Some(value) = parse_lua_string(value) else {
            continue;
        };
        entries.push((key.to_string(), value.trim_start_matches('#').to_string()));
    }
    let colours = collect_colours(entries);
    if colours.is_empty() {
        return None;
    }
    let mode = infer_mode(&colours);
    Some(CaelestiaScheme {
        name: "Caelestia".to_string(),
        mode,
        variant: String::new(),
        colours,
        source: source.to_path_buf(),
    })
}

fn env_dir(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
}

fn caelestia_scheme_candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(base) =
        env_dir("XDG_STATE_HOME").or_else(|| env_dir("HOME").map(|home| home.join(".local/state")))
    {
        paths.push(base.join("caelestia").join("scheme.json"));
    }
    if let Some(base) =
        env_dir("XDG_CONFIG_HOME").or_else(|| env_dir("HOME").map(|home| home.join(".config")))
    {
        paths.push(base.join("caelestia").join("scheme").join("current.lua"));
        paths.push(base.join("hypr").join("scheme").join("current.lua"));
    }
    paths
}

fn load_first_valid_from(paths: &[PathBuf]) -> Option<(PathBuf, String, CaelestiaScheme)> {
    for path in paths {
        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };
        let is_json = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
            || text.trim_start().starts_with('{');
        let parsed = if is_json {
            parse_json_scheme(&text, path)
        } else {
            parse_lua_scheme(&text, path)
        };
        if let Some(scheme) = parsed {
            return Some((path.clone(), text, scheme));
        }
    }
    None
}

#[derive(Debug, Default)]
pub struct SchemeWatcher {
    fingerprint: Option<(PathBuf, String)>,
    scheme: Option<CaelestiaScheme>,
}

impl SchemeWatcher {
    pub fn new() -> Self {
        let mut watcher = Self::default();
        watcher.refresh();
        watcher
    }

    pub fn refresh(&mut self) -> bool {
        let paths = caelestia_scheme_candidates();
        self.refresh_from(&paths)
    }

    fn refresh_from(&mut self, paths: &[PathBuf]) -> bool {
        match load_first_valid_from(paths) {
            Some((path, text, scheme)) => {
                if self
                    .fingerprint
                    .as_ref()
                    .is_some_and(|(saved_path, saved_text)| {
                        saved_path == &path && saved_text == &text
                    })
                {
                    return false;
                }
                self.fingerprint = Some((path, text));
                let changed = self.scheme.as_ref() != Some(&scheme);
                self.scheme = Some(scheme);
                changed
            }
            None => {
                if self.fingerprint.is_none() && self.scheme.is_none() {
                    return false;
                }
                self.fingerprint = None;
                self.scheme.take().is_some()
            }
        }
    }

    pub fn scheme(&self) -> Option<&CaelestiaScheme> {
        self.scheme.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use gpui::{Rgba, rgb};

    use super::{
        Palette, SchemeWatcher, load_first_valid_from, parse_hex, parse_json_scheme,
        parse_lua_scheme,
    };

    const SAMPLE_LUA: &str = r#"return {
  background = "141318",
  surfaceContainerLowest = "0f0d13",
  surfaceContainerLow = "1c1b20",
  surfaceContainerHigh = "2b292f",
  surfaceContainerHighest = "36343a",
  onSurface = "e6e1e9",
  onSurfaceVariant = "cac4cf",
  outline = "938f99",
  outlineVariant = "48454e",
  surfaceVariant = "48454e",
  primary = "cdbdff",
  error = "ffb4ab",
  success = "B5CCBA",
}"#;

    const SAMPLE_JSON: &str = r##"{
  "name": "dynamic",
  "flavour": "default",
  "mode": "dark",
  "variant": "tonalspot",
  "colours": {
    "background": "0a0f10",
    "surfaceContainerLowest": "000000",
    "surfaceContainerLow": "0e1416",
    "surfaceContainerHigh": "192123",
    "surfaceContainerHighest": "1e272a",
    "onSurface": "dde7ea",
    "onSurfaceVariant": "a3adaf",
    "outline": "6d777a",
    "outlineVariant": "404a4c",
    "surfaceVariant": "1e272a",
    "primary": "9dcfda",
    "error": "fa746f",
    "success": "b5ccba"
  }
}"##;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "swara-theme-{name}-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn close(actual: Rgba, expected: Rgba) -> bool {
        (actual.r - expected.r).abs() < 1e-6
            && (actual.g - expected.g).abs() < 1e-6
            && (actual.b - expected.b).abs() < 1e-6
            && (actual.a - expected.a).abs() < 1e-6
    }

    #[test]
    fn parses_lua_scheme_and_maps_palette() {
        let source = std::path::Path::new("/tmp/current.lua");
        let scheme = parse_lua_scheme(SAMPLE_LUA, source).unwrap();

        assert_eq!(scheme.name(), "Caelestia");
        assert_eq!(scheme.mode(), "dark");
        assert_eq!(scheme.variant(), "");
        assert_eq!(scheme.source(), source);

        let palette = Palette::from_caelestia(&scheme, rgb(0x112233));
        assert!(close(palette.bg, rgb(0x141318)));
        assert!(close(palette.sidebar, rgb(0x0f0d13)));
        assert!(close(palette.surface, rgb(0x1c1b20)));
        assert!(close(palette.surface_raised, rgb(0x2b292f)));
        assert!(close(palette.surface_hover, rgb(0x36343a)));
        assert!(close(palette.border, rgb(0x48454e)));
        assert!(close(palette.track, rgb(0x48454e)));
        assert!(close(palette.text, rgb(0xe6e1e9)));
        assert!(close(palette.text_muted, rgb(0xcac4cf)));
        assert!(close(palette.text_faint, rgb(0x938f99)));
        assert!(close(palette.accent, rgb(0xcdbdff)));
        assert!(close(palette.danger, rgb(0xffb4ab)));
        assert!(close(palette.success, rgb(0xb5ccba)));
        assert!((palette.overlay.r - palette.text.r).abs() < 1e-6);
        assert!((palette.overlay.g - palette.text.g).abs() < 1e-6);
        assert!((palette.overlay.b - palette.text.b).abs() < 1e-6);
        assert!((palette.overlay.a - 0.06).abs() < 1e-6);
    }

    #[test]
    fn parses_json_scheme_and_maps_palette() {
        let source = std::path::Path::new("/tmp/scheme.json");
        let scheme = parse_json_scheme(SAMPLE_JSON, source).unwrap();

        assert_eq!(scheme.name(), "dynamic");
        assert_eq!(scheme.mode(), "dark");
        assert_eq!(scheme.variant(), "tonalspot");

        let palette = Palette::from_caelestia(&scheme, rgb(0x112233));
        assert!(close(palette.bg, rgb(0x0a0f10)));
        assert!(close(palette.sidebar, rgb(0x000000)));
        assert!(close(palette.surface, rgb(0x0e1416)));
        assert!(close(palette.surface_raised, rgb(0x192123)));
        assert!(close(palette.surface_hover, rgb(0x1e272a)));
        assert!(close(palette.border, rgb(0x404a4c)));
        assert!(close(palette.track, rgb(0x1e272a)));
        assert!(close(palette.accent, rgb(0x9dcfda)));
    }

    #[test]
    fn falls_back_when_colours_are_missing_or_invalid() {
        let scheme = parse_lua_scheme(
            "return {\n  background = \"131317\",\n  primary = \"zzzzzz\",\n}",
            std::path::Path::new("/tmp/current.lua"),
        )
        .unwrap();
        let fallback_accent = rgb(0x8fd8c7);
        let palette = Palette::from_caelestia(&scheme, fallback_accent);
        assert!(close(palette.accent, fallback_accent));
        assert!(close(
            palette.success,
            Palette::builtin(fallback_accent).success
        ));
        assert!(parse_lua_scheme("return {}", std::path::Path::new("/tmp/current.lua")).is_none());
        assert!(parse_hex("#ffb4ab").is_some());
        assert!(parse_hex("not-a-colour").is_none());
    }

    #[test]
    fn infers_light_mode_from_background() {
        let scheme = parse_lua_scheme(
            "return {\n  background = \"f7f7fb\",\n  onSurface = \"111111\",\n}",
            std::path::Path::new("/tmp/current.lua"),
        )
        .unwrap();
        assert_eq!(scheme.mode(), "light");
    }

    #[test]
    fn prefers_first_valid_candidate_and_watches_changes() {
        let directory = temp_dir("watch");
        let json_path = directory.join("scheme.json");
        let lua_path = directory.join("current.lua");
        fs::write(&json_path, "{not json").unwrap();
        fs::write(&lua_path, SAMPLE_LUA).unwrap();

        let (loaded_path, _, scheme) =
            load_first_valid_from(&[json_path.clone(), lua_path.clone()]).unwrap();
        assert_eq!(loaded_path, lua_path);
        assert_eq!(scheme.name(), "Caelestia");

        let mut watcher = SchemeWatcher::default();
        assert!(watcher.refresh_from(&[json_path.clone(), lua_path.clone()]));
        assert!(!watcher.refresh_from(&[json_path.clone(), lua_path.clone()]));
        assert_eq!(watcher.scheme().unwrap().name(), "Caelestia");

        fs::write(&json_path, SAMPLE_JSON).unwrap();
        assert!(watcher.refresh_from(&[json_path, lua_path]));
        assert_eq!(watcher.scheme().unwrap().name(), "dynamic");

        fs::remove_dir_all(directory).unwrap();
    }
}
