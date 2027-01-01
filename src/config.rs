//! Per-machine config at `~/.config/utter/config.toml`.
//!
//! Minimal std-only reader for the two-section shape (`[stt]`, `[tts]`) with
//! `key = "value"` (string) or `key = 1.0` (float) lines. No external TOML
//! crate, so the machine line stays offline.

use std::path::Path;

/// A config section.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub route: String,
    pub base_url: String,
    pub voice: String,
    pub speed: f64,
}

impl Default for Section {
    fn default() -> Self {
        Section {
            route: "floor".to_string(),
            base_url: String::new(),
            voice: "af_heart".to_string(),
            speed: 1.0,
        }
    }
}

/// Top-level config: one section each for STT and TTS.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub stt: Section,
    pub tts: Section,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            stt: Section::default(),
            tts: Section::default(),
        }
    }
}

/// Which section a key line belongs to. Unit variants => `Copy`, so we can
/// carry it across loop iterations without holding a mutable borrow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SectionTarget {
    None,
    Stt,
    Tts,
}

impl Config {
    /// Parse the two-section TOML shape into a Config.
    pub fn parse(text: &str) -> Result<Config, String> {
        let mut cfg = Config::default();
        let mut section: SectionTarget = SectionTarget::None;

        for (lineno, raw) in text.lines().enumerate() {
            let line = strip_comment(raw).trim();
            if line.is_empty() {
                continue;
            }
            if let Some(name) = section_name(line) {
                section = match name {
                    "stt" => SectionTarget::Stt,
                    "tts" => SectionTarget::Tts,
                    other => {
                        return Err(format!("line {}: unknown section [{}]", lineno + 1, other))
                    }
                };
                continue;
            }
            let (key, value) = parse_kv(line).ok_or_else(|| {
                format!("line {}: bad line {:?}", lineno + 1, raw)
            })?;
            apply_kv(&mut cfg, section, &key, &value)?;
        }
        Ok(cfg)
    }

    /// Load config from `path`, falling back to defaults when the file is
    /// absent (so the binary still boots on a fresh machine).
    pub fn load(path: &Path) -> Result<Config, String> {
        match std::fs::read_to_string(path) {
            Ok(text) => Config::parse(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            Err(e) => Err(format!("read {}: {}", path.display(), e)),
        }
    }
}

fn strip_comment(line: &str) -> &str {
    match line.find('#') {
        Some(i) => &line[..i],
        None => line,
    }
}

fn section_name(line: &str) -> Option<&str> {
    line.strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .map(str::trim)
}

fn parse_kv(line: &str) -> Option<(&str, String)> {
    let (key, value) = line.split_once('=')?;
    let key = key.trim();
    let value = value.trim();
    // Strip a single pair of surrounding quotes for string values.
    let value = value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(value);
    Some((key, value.to_string()))
}

fn apply_kv(
    cfg: &mut Config,
    section: SectionTarget,
    key: &str,
    value: &str,
) -> Result<(), String> {
    let section = match section {
        SectionTarget::Stt => &mut cfg.stt,
        SectionTarget::Tts => &mut cfg.tts,
        SectionTarget::None => return Err("key before section".to_string()),
    };
    match key {
        "route" => section.route = value.to_string(),
        "base_url" => section.base_url = value.to_string(),
        "voice" => section.voice = value.to_string(),
        "speed" => {
            section.speed = value
                .parse::<f64>()
                .map_err(|e| format!("speed not a float: {}", e))?;
        }
        other => return Err(format!("unknown key {}", other)),
    }
    Ok(())
}
