//! swaylock-effects configuration — named effect presets rendered to
//! `swaylock`/`swaylock-effects` command-line arguments.
//!
//! swaylock-effects extends swaylock with shader effects selected by
//! CLI flags. This module models a preset as a set of effect parameters
//! and renders them to argv tokens:
//!
//! ```text
//! EffectSet { blur: 7, noise: 0.04, vignette: 0.5, saturation: 0.2,
//!             inside_color: "#1a1b26", font: "JetBrains Mono 14" }
//!   -> ["--effect-blur", "7", "--effect-noise", "0.04", ...]
//! ```
//!
//! Presets are stored in a JSON registry so users can add their own.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Errors for effect preset operations.
#[derive(Debug)]
pub enum EffectError {
    Io(std::io::Error),
    Json(serde_json::Error),
    Duplicate(String),
    NotFound(String),
    BadName(String),
}

impl std::fmt::Display for EffectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "i/o: {e}"),
            Self::Json(e) => write!(f, "json: {e}"),
            Self::Duplicate(n) => write!(f, "preset '{n}' already exists"),
            Self::NotFound(n) => write!(f, "no preset '{n}'"),
            Self::BadName(n) => write!(f, "bad preset name '{n}'"),
        }
    }
}

impl std::error::Error for EffectError {}

impl From<std::io::Error> for EffectError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<serde_json::Error> for EffectError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

/// Effect parameters mapped to swaylock(-effects) flags. `None` fields
/// emit no flag. Numeric fields are rendered with `%.4`-trimmed
/// formatting via serde defaults.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EffectSet {
    // ---- swaylock-effects shader effects ----
    /// `--effect-blur <px>` gaussian blur radius
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_blur: Option<u32>,
    /// `--effect-noise <0-1>` film grain
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_noise: Option<f64>,
    /// `--effect-vignette <0-1>` edge darkening
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_vignette: Option<f64>,
    /// `--effect-saturation <-1..1>` color saturation shift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_saturation: Option<f64>,
    /// `--effect-grayscale <0-1>` desaturation amount
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_grayscale: Option<f64>,
    /// `--effect-brightness <-1..1>`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_brightness: Option<f64>,
    /// `--effect-contrast <-1..1>`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_contrast: Option<f64>,
    /// `--effect-pixelate <px>`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_pixelate: Option<u32>,
    /// `--effect-hue <-180..180>` degrees
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_hue: Option<f64>,

    // ---- classic swaylock flags ----
    /// `--color <hex>` background color
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// `--inside-color <hex>`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inside_color: Option<String>,
    /// `--inside-clear-color <hex>`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inside_clear_color: Option<String>,
    /// `--font <spec>`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// `--clock <format>` strftime
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<String>,
    /// `--date <format>` strftime
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// `--show-failed-attempts`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_failed_attempts: Option<bool>,
    /// `--hide-input`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_input: Option<bool>,
    /// `--fade-in <seconds>`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade_in: Option<f64>,
    /// `--screenshots` allow screen capture while locked
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screenshots: Option<bool>,

    /// Arbitrary extra flags passed verbatim as `--key value` or
    /// `--flag` (value `true` -> flag only).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl EffectSet {
    /// Render to swaylock argv tokens (excluding the binary name).
    pub fn to_args(&self) -> Vec<String> {
        let mut args = Vec::new();
        let mut push = |flag: &str, val: Option<String>| {
            if let Some(v) = val {
                args.push(flag.to_string());
                args.push(v);
            }
        };
        let f = |x: f64| {
            let s = format!("{x:.4}");
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        };
        push("--effect-blur", self.effect_blur.map(|v| v.to_string()));
        push("--effect-noise", self.effect_noise.map(f));
        push("--effect-vignette", self.effect_vignette.map(f));
        push("--effect-saturation", self.effect_saturation.map(f));
        push("--effect-grayscale", self.effect_grayscale.map(f));
        push("--effect-brightness", self.effect_brightness.map(f));
        push("--effect-contrast", self.effect_contrast.map(f));
        push(
            "--effect-pixelate",
            self.effect_pixelate.map(|v| v.to_string()),
        );
        push("--effect-hue", self.effect_hue.map(f));
        push("--color", self.color.clone());
        push("--inside-color", self.inside_color.clone());
        push("--inside-clear-color", self.inside_clear_color.clone());
        push("--font", self.font.clone());
        push("--clock", self.clock.clone());
        push("--date", self.date.clone());
        push("--fade-in", self.fade_in.map(f));
        for (flag, on) in [
            ("--show-failed-attempts", self.show_failed_attempts),
            ("--hide-input", self.hide_input),
            ("--screenshots", self.screenshots),
        ] {
            if on == Some(true) {
                args.push(flag.to_string());
            }
        }
        // extra flags: bool true -> bare flag; other values -> --key value
        for (k, v) in &self.extra {
            let flag = if k.starts_with("--") {
                k.clone()
            } else {
                format!("--{k}")
            };
            match v {
                serde_json::Value::Bool(true) => args.push(flag),
                serde_json::Value::Bool(false) | serde_json::Value::Null => {}
                serde_json::Value::String(s) => {
                    args.push(flag);
                    args.push(s.clone());
                }
                other => {
                    args.push(flag);
                    args.push(other.to_string());
                }
            }
        }
        args
    }

    /// Render as a shell-quoted command line for `swaylock`.
    pub fn to_command_line(&self, binary: &str) -> String {
        let mut parts = vec![binary.to_string()];
        for a in self.to_args() {
            if a.chars()
                .any(|c| c.is_whitespace() || c == '"' || c == '\'')
            {
                parts.push(format!("'{}'", a.replace('\'', "'\\''")));
            } else {
                parts.push(a);
            }
        }
        parts.join(" ")
    }
}

/// A named preset.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(flatten)]
    pub effects: EffectSet,
}

/// Preset registry with built-ins + user presets.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PresetRegistry {
    #[serde(default)]
    presets: BTreeMap<String, Preset>,
}

impl PresetRegistry {
    /// Registry seeded with built-in presets.
    pub fn with_builtins() -> Self {
        let mut r = Self::default();
        let defs: &[(&str, &str, EffectSet)] = &[
            ("none", "No effects — plain swaylock", EffectSet::default()),
            (
                "subtle",
                "Light blur + vignette",
                EffectSet {
                    effect_blur: Some(5),
                    effect_vignette: Some(0.3),
                    ..Default::default()
                },
            ),
            (
                "cinematic",
                "Heavy blur, vignette, slight desaturation",
                EffectSet {
                    effect_blur: Some(12),
                    effect_vignette: Some(0.6),
                    effect_saturation: Some(-0.2),
                    effect_noise: Some(0.02),
                    ..Default::default()
                },
            ),
            (
                "crt",
                "Retro scanline feel: pixelate + grayscale + noise",
                EffectSet {
                    effect_pixelate: Some(2),
                    effect_grayscale: Some(0.4),
                    effect_noise: Some(0.08),
                    effect_vignette: Some(0.4),
                    ..Default::default()
                },
            ),
            (
                "dream",
                "Soft focus: big blur, low contrast, warm tint",
                EffectSet {
                    effect_blur: Some(20),
                    effect_contrast: Some(-0.15),
                    effect_brightness: Some(0.05),
                    effect_vignette: Some(0.25),
                    ..Default::default()
                },
            ),
            (
                "minimal",
                "Clean look with clock and fade",
                EffectSet {
                    clock: Some("%H:%M".into()),
                    date: Some("%A %d %B".into()),
                    fade_in: Some(0.5),
                    show_failed_attempts: Some(true),
                    ..Default::default()
                },
            ),
        ];
        for (name, desc, fx) in defs {
            r.presets.insert(
                name.to_string(),
                Preset {
                    name: name.to_string(),
                    description: desc.to_string(),
                    effects: fx.clone(),
                },
            );
        }
        r
    }

    /// Load registry from JSON (user presets only; builtins merged at
    /// query time by callers using with_builtins + overlay).
    pub fn load_user(path: &Path) -> Result<Self, EffectError> {
        match std::fs::read_to_string(path) {
            Ok(text) => Ok(serde_json::from_str(&text)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    /// Save user presets to JSON.
    pub fn save_user(&self, path: &Path) -> Result<(), EffectError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    /// All presets (builtins + user), sorted.
    pub fn all(&self) -> Vec<&Preset> {
        let mut v: Vec<&Preset> = self.presets.values().collect();
        v.sort_by(|a, b| a.name.cmp(&b.name));
        v
    }

    /// Get a preset by name.
    pub fn get(&self, name: &str) -> Option<&Preset> {
        self.presets.get(name)
    }

    /// Register/replace a user preset.
    pub fn add(&mut self, name: &str, effects: EffectSet) -> Result<(), EffectError> {
        if name.trim().is_empty() || name.chars().any(|c| c.is_whitespace()) {
            return Err(EffectError::BadName(name.into()));
        }
        self.presets.insert(
            name.to_string(),
            Preset {
                name: name.to_string(),
                description: String::new(),
                effects,
            },
        );
        Ok(())
    }

    /// Insert/replace a preset object directly (used to merge user
    /// presets over builtins).
    pub fn upsert(&mut self, preset: Preset) {
        self.presets.insert(preset.name.clone(), preset);
    }

    /// Remove a preset.
    pub fn remove(&mut self, name: &str) -> bool {
        self.presets.remove(name).is_some()
    }

    /// Default user-preset path.
    pub fn default_user_path() -> PathBuf {
        if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
            return PathBuf::from(x).join("swaylock-effects/presets.json");
        }
        if let Ok(h) = std::env::var("HOME") {
            return PathBuf::from(h).join(".config/swaylock-effects/presets.json");
        }
        PathBuf::from("presets.json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_args() {
        let fx = EffectSet {
            effect_blur: Some(7),
            effect_noise: Some(0.04),
            color: Some("#1a1b26".into()),
            show_failed_attempts: Some(true),
            ..Default::default()
        };
        let args = fx.to_args();
        assert!(args.windows(2).any(|w| w == ["--effect-blur", "7"]));
        assert!(args
            .windows(2)
            .any(|w| w[0] == "--effect-noise" && w[1].starts_with("0.04")));
        assert!(args.contains(&"--show-failed-attempts".to_string()));
        assert!(args.windows(2).any(|w| w == ["--color", "#1a1b26"]));
    }

    #[test]
    fn command_line_quotes() {
        let fx = EffectSet {
            font: Some("JetBrains Mono Bold 14".into()),
            ..Default::default()
        };
        let cmd = fx.to_command_line("swaylock-effects");
        assert!(cmd.contains("'JetBrains Mono Bold 14'"));
    }

    #[test]
    fn builtins_present() {
        let reg = PresetRegistry::with_builtins();
        assert!(reg.get("none").is_some());
        assert!(reg.get("cinematic").is_some());
        assert!(reg.get("crt").is_some());
        let cine = reg.get("cinematic").unwrap();
        assert!(cine.effects.effect_blur.is_some());
    }

    #[test]
    fn user_preset_roundtrip() {
        let dir = std::env::temp_dir().join(format!("sle-{}", std::process::id()));
        let path = dir.join("presets.json");
        let mut reg = PresetRegistry::default();
        reg.add(
            "mine",
            EffectSet {
                effect_blur: Some(3),
                ..Default::default()
            },
        )
        .unwrap();
        reg.save_user(&path).unwrap();
        let reg2 = PresetRegistry::load_user(&path).unwrap();
        assert!(reg2.get("mine").is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn extra_flags() {
        let mut extra = BTreeMap::new();
        extra.insert("show-caps-lock".into(), serde_json::Value::Bool(true));
        extra.insert(
            "ring-color".into(),
            serde_json::Value::String("#ff0000".into()),
        );
        extra.insert("off".into(), serde_json::Value::Bool(false));
        let fx = EffectSet {
            extra,
            ..Default::default()
        };
        let args = fx.to_args();
        assert!(args.contains(&"--show-caps-lock".to_string()));
        assert!(args.windows(2).any(|w| w == ["--ring-color", "#ff0000"]));
        assert!(!args.iter().any(|a| a == "--off"));
    }
}
