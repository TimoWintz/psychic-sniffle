//! Audio configuration: volume levels and mute toggle, loaded from and saved to `settings.toml`.

use bevy::prelude::Resource;
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Audio volumes (0.0 to 1.0) and mute state.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct AudioSettings {
    pub master: f32,
    pub music: f32,
    pub ambience: f32,
    pub sfx: f32,
    pub mute: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self { master: 0.80, music: 0.65, ambience: 0.75, sfx: 0.85, mute: false }
    }
}

#[derive(Debug, Default, Deserialize)]
struct SettingsFile {
    audio: Option<AudioSection>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct AudioSection {
    master: Option<f32>,
    music: Option<f32>,
    ambience: Option<f32>,
    sfx: Option<f32>,
    mute: Option<bool>,
}

fn check_unit(name: &str, value: f32) -> Result<f32, String> {
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(format!("audio.{name} must be between 0.0 and 1.0, got {value}"));
    }
    Ok(value)
}

impl AudioSettings {
    /// Path to the active settings file (`GAME_SETTINGS` overrides `"settings.toml"`).
    pub fn settings_path() -> PathBuf {
        PathBuf::from(std::env::var("GAME_SETTINGS").unwrap_or_else(|_| "settings.toml".into()))
    }

    /// Effective gain (0.0 to 1.0) for each output bus, taking `master` and `mute` into account.
    pub fn effective_gains(&self) -> (f32, f32, f32) {
        if self.mute {
            return (0.0, 0.0, 0.0);
        }
        let m = self.master.clamp(0.0, 1.0);
        (m * self.music.clamp(0.0, 1.0), m * self.ambience.clamp(0.0, 1.0), m * self.sfx.clamp(0.0, 1.0))
    }

    /// Clamp all channels into `[0.0, 1.0]`.
    pub fn clamp(&mut self) {
        self.master = self.master.clamp(0.0, 1.0);
        self.music = self.music.clamp(0.0, 1.0);
        self.ambience = self.ambience.clamp(0.0, 1.0);
        self.sfx = self.sfx.clamp(0.0, 1.0);
    }

    /// Parse `[audio]` from a TOML settings document. Missing `[audio]` or fields fall back to defaults.
    pub fn parse(source: &str) -> Result<Self, String> {
        let file: SettingsFile = toml::from_str(source).map_err(|e| e.message().to_string())?;
        let def = Self::default();
        let Some(sec) = file.audio else { return Ok(def) };
        Ok(Self {
            master: check_unit("master", sec.master.unwrap_or(def.master))?,
            music: check_unit("music", sec.music.unwrap_or(def.music))?,
            ambience: check_unit("ambience", sec.ambience.unwrap_or(def.ambience))?,
            sfx: check_unit("sfx", sec.sfx.unwrap_or(def.sfx))?,
            mute: sec.mute.unwrap_or(def.mute),
        })
    }

    /// Load audio settings from `path`, falling back to defaults if missing or unreadable.
    pub fn load(path: &Path) -> Self {
        let mut settings = match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text).unwrap_or_else(|e| {
                bevy::log::warn!("{}: {e}", path.display());
                Self::default()
            }),
            Err(_) => Self::default(),
        };
        if let Ok(raw) = std::env::var("GAME_MUTE") {
            let v = raw.trim().to_ascii_lowercase();
            if matches!(v.as_str(), "1" | "true" | "yes" | "on") {
                settings.mute = true;
            }
        }
        settings
    }

    /// Format this struct as an `[audio]` TOML section.
    pub fn format_section(&self) -> String {
        format!(
            "[audio]\nmaster = {:.2}\nmusic = {:.2}\nambience = {:.2}\nsfx = {:.2}\nmute = {}\n",
            self.master.clamp(0.0, 1.0),
            self.music.clamp(0.0, 1.0),
            self.ambience.clamp(0.0, 1.0),
            self.sfx.clamp(0.0, 1.0),
            self.mute,
        )
    }

    /// Persist the `[audio]` section into `path`, preserving any `[graphics]`, `[tutor]`, and
    /// comments elsewhere in the file.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let existing = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        let updated = upsert_audio_section(&existing, self);
        write_replacing(path, &updated)
    }
}

/// Update or append the `[audio]` table inside `existing` without altering other sections or comments.
pub fn upsert_audio_section(existing: &str, settings: &AudioSettings) -> String {
    let block = settings.format_section();
    let mut out = String::with_capacity(existing.len() + block.len() + 4);
    let mut in_audio = false;
    let mut replaced = false;

    for line in existing.split_inclusive('\n') {
        let trimmed = line.trim();
        let is_header = trimmed.starts_with('[') && !trimmed.starts_with("[[");
        if is_header {
            let header_name = trimmed.trim_start_matches('[').split(']').next().unwrap_or("").trim();
            if header_name == "audio" {
                if !replaced {
                    out.push_str(&block);
                    if !out.ends_with('\n') {
                        out.push('\n');
                    }
                    replaced = true;
                }
                in_audio = true;
                continue;
            } else if in_audio {
                in_audio = false;
                if !out.ends_with("\n\n") {
                    out.push('\n');
                }
            }
        }
        if !in_audio {
            out.push_str(line);
        }
    }

    if !replaced {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        if !out.is_empty() && !out.ends_with("\n\n") {
            out.push('\n');
        }
        out.push_str(&block);
    }
    out
}

fn write_replacing(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent()
        && !dir.as_os_str().is_empty()
    {
        std::fs::create_dir_all(dir)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let temporary = path.with_file_name(name);
    {
        use std::io::Write;
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
    }
    std::fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_defaults_partial_and_invalid_values() {
        assert_eq!(AudioSettings::parse(""), Ok(AudioSettings::default()));
        assert_eq!(AudioSettings::parse("[graphics]\nquality = \"high\"\n"), Ok(AudioSettings::default()));

        let partial = AudioSettings::parse("[audio]\nmusic = 0.25\nmute = true\n").unwrap();
        assert_eq!(partial.music, 0.25);
        assert!(partial.mute);
        assert_eq!(partial.master, AudioSettings::default().master);

        assert!(AudioSettings::parse("[audio]\nmaster = 1.5\n").is_err());
        assert!(AudioSettings::parse("[audio]\nsfx = -0.1\n").is_err());
        assert!(AudioSettings::parse("[audio]\nvolum = 0.5\n").is_err());
    }

    #[test]
    fn upserting_audio_section_preserves_other_sections_and_comments() {
        let orig = "# Keep my comment\n[graphics]\nquality = \"high\"\n\n[tutor]\nbase_url = \"http://localhost:11434/v1\"\nmodel = \"llama3\"\n";
        let settings = AudioSettings { master: 0.5, music: 0.4, ambience: 0.9, sfx: 0.7, mute: true };
        let with_audio = upsert_audio_section(orig, &settings);
        assert!(with_audio.contains("# Keep my comment"));
        assert!(with_audio.contains("quality = \"high\""));
        assert!(with_audio.contains("model = \"llama3\""));
        assert_eq!(AudioSettings::parse(&with_audio), Ok(settings));

        // Updating an existing [audio] section in the middle preserves what follows.
        let mid = "[graphics]\nquality = \"low\"\n\n[audio]\nmaster = 0.9\nmute = false\n\n[tutor]\nbase_url = \"https://x\"\nmodel = \"m\"\n";
        let updated = upsert_audio_section(mid, &settings);
        assert_eq!(updated.matches("[audio]").count(), 1);
        assert!(updated.contains("[tutor]\nbase_url = \"https://x\""));
        assert_eq!(AudioSettings::parse(&updated), Ok(settings));
    }
}
