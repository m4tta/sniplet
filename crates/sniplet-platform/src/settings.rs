use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::{CloudUploadConfig, PlatformError, Result, WindowCaptureStyle};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    #[default]
    Png,
    Jpeg,
    Webp,
}

impl ExportFormat {
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
        }
    }
}

/// Automatic save into the screenshots folder, with no dialog.
/// `enabled` is the main switch. While it is off, nothing saves automatically, and the
/// three options keep their values. While it is on, each option picks one trigger, and
/// any mix is valid. Only the `saves_on_*` methods decide behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutoSave {
    pub enabled: bool,
    pub on_capture: bool,
    pub on_copy: bool,
    pub on_save: bool,
}

impl Default for AutoSave {
    /// Off. When the user turns it on, captures save at once.
    fn default() -> Self {
        Self {
            enabled: false,
            on_capture: true,
            on_copy: false,
            on_save: false,
        }
    }
}

impl AutoSave {
    pub const fn saves_on_capture(&self) -> bool {
        self.enabled && self.on_capture
    }

    pub const fn saves_on_copy(&self) -> bool {
        self.enabled && self.on_copy
    }

    pub const fn saves_on_save(&self) -> bool {
        self.enabled && self.on_save
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnotationColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

impl Default for AnnotationColor {
    fn default() -> Self {
        Self {
            red: 255,
            green: 59,
            blue: 48,
            alpha: 255,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeySettings {
    pub capture_area: String,
    pub capture_screen: String,
    pub capture_window: String,
    pub scrolling_capture: String,
    pub repeat_area: String,
    pub active_window: String,
    pub capture_ocr: String,
    pub show_editor: String,
}

impl Default for HotkeySettings {
    fn default() -> Self {
        Self {
            capture_area: "CommandOrControl+Shift+2".to_owned(),
            capture_screen: "CommandOrControl+Shift+1".to_owned(),
            capture_window: "CommandOrControl+Shift+3".to_owned(),
            scrolling_capture: "CommandOrControl+Shift+4".to_owned(),
            repeat_area: "CommandOrControl+Shift+5".to_owned(),
            active_window: "CommandOrControl+Shift+6".to_owned(),
            capture_ocr: "CommandOrControl+Shift+7".to_owned(),
            show_editor: "CommandOrControl+Shift+8".to_owned(),
        }
    }
}

impl HotkeySettings {
    /// Every shortcut in a fixed order, so settings UI and tests can address one by index.
    pub fn slots(&self) -> [&str; 8] {
        [
            &self.capture_area,
            &self.capture_screen,
            &self.capture_window,
            &self.scrolling_capture,
            &self.repeat_area,
            &self.active_window,
            &self.capture_ocr,
            &self.show_editor,
        ]
        .map(String::as_str)
    }

    /// Mutable form of [`Self::slots`], in the same order.
    pub fn slots_mut(&mut self) -> [&mut String; 8] {
        [
            &mut self.capture_area,
            &mut self.capture_screen,
            &mut self.capture_window,
            &mut self.scrolling_capture,
            &mut self.repeat_area,
            &mut self.active_window,
            &mut self.capture_ocr,
            &mut self.show_editor,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub update_channel: crate::updates::ReleaseChannel,
    pub check_for_updates: bool,
    pub hotkeys: HotkeySettings,
    pub theme: ThemePreference,
    pub format: ExportFormat,
    pub auto_copy: bool,
    pub hide_after_export: bool,
    pub always_on_top: bool,
    pub screenshot_directory: Option<PathBuf>,
    pub auto_save: AutoSave,
    pub downscale_on_save: bool,
    pub window_capture: WindowCaptureStyle,
    pub scroll_max_frames: usize,
    pub scroll_settle_ms: u64,
    pub annotation_color: AnnotationColor,
    /// Upload destination. S3 credentials are loaded from the environment or the
    /// AWS credentials file at upload time and are never persisted here. A presigned
    /// PUT URL is a write credential: it stays here only until an upload uses it.
    pub cloud_upload: Option<CloudUploadConfig>,
    /// The notice about shortcuts that macOS also uses has opened by itself. It does so once.
    pub shortcut_conflicts_shown: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            update_channel: crate::updates::ReleaseChannel::Stable,
            check_for_updates: true,
            hotkeys: HotkeySettings::default(),
            theme: ThemePreference::System,
            format: ExportFormat::Png,
            auto_copy: true,
            hide_after_export: true,
            always_on_top: false,
            screenshot_directory: None,
            auto_save: AutoSave::default(),
            downscale_on_save: false,
            window_capture: WindowCaptureStyle::default(),
            scroll_max_frames: 40,
            scroll_settle_ms: 250,
            annotation_color: AnnotationColor::default(),
            cloud_upload: None,
            shortcut_conflicts_shown: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn for_app() -> Result<Self> {
        let project = ProjectDirs::from("io.github", "m4tta", "sniplet")
            .ok_or(PlatformError::SettingsDirectoryUnavailable)?;
        Ok(Self {
            path: project.config_dir().join("settings.json"),
        })
    }

    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Missing settings are the defaults. Unreadable settings move aside to
    /// `settings.json.bad-<unix seconds>`, and the error names that file, so the next save
    /// cannot overwrite the user's only copy.
    pub fn load(&self) -> Result<Settings> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Settings::default());
            }
            Err(source) => {
                return Err(PlatformError::ReadFile {
                    path: self.path.clone(),
                    source,
                });
            }
        };
        serde_json::from_slice(&bytes).map_err(|source| {
            let seconds = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_secs());
            let mut bad = self.path.clone().into_os_string();
            bad.push(format!(".bad-{seconds}"));
            let path = match fs::rename(&self.path, &bad) {
                Ok(()) => PathBuf::from(bad),
                Err(_) => self.path.clone(),
            };
            PlatformError::InvalidSettings { path, source }
        })
    }

    pub fn save(&self, settings: &Settings) -> Result<()> {
        let parent = self.path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent).map_err(|source| PlatformError::WriteFile {
            path: parent.to_owned(),
            source,
        })?;
        let mut temporary =
            tempfile::NamedTempFile::new_in(parent).map_err(|source| PlatformError::WriteFile {
                path: parent.to_owned(),
                source,
            })?;
        serde_json::to_writer_pretty(&mut temporary, settings)
            .map_err(PlatformError::EncodeSettings)?;
        temporary
            .write_all(b"\n")
            .and_then(|_| temporary.flush())
            .and_then(|_| temporary.as_file().sync_all())
            .map_err(|source| PlatformError::WriteFile {
                path: self.path.clone(),
                source,
            })?;
        temporary
            .persist(&self.path)
            .map_err(|error| PlatformError::WriteFile {
                path: self.path.clone(),
                source: error.error,
            })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_settings_use_defaults() {
        let directory = tempfile::tempdir().unwrap();
        let store = SettingsStore::at(directory.path().join("settings.json"));
        assert_eq!(store.load().unwrap(), Settings::default());
    }

    #[test]
    fn settings_round_trip() {
        let directory = tempfile::tempdir().unwrap();
        let store = SettingsStore::at(directory.path().join("nested/settings.json"));
        let settings = Settings {
            theme: ThemePreference::Dark,
            format: ExportFormat::Webp,
            auto_copy: false,
            always_on_top: false,
            annotation_color: AnnotationColor {
                red: 1,
                green: 2,
                blue: 3,
                alpha: 4,
            },
            screenshot_directory: Some(directory.path().join("Screenshots")),
            auto_save: AutoSave {
                enabled: true,
                on_capture: false,
                on_copy: true,
                on_save: true,
            },
            downscale_on_save: true,
            window_capture: WindowCaptureStyle {
                background: crate::WindowBackground::Solid,
                padding: 64,
                color: [20, 30, 40],
                wallpaper: Some(directory.path().join("background.png")),
            },
            scroll_max_frames: 80,
            scroll_settle_ms: 500,
            ..Settings::default()
        };
        store.save(&settings).unwrap();
        assert_eq!(store.load().unwrap(), settings);
    }

    #[test]
    fn saving_replaces_existing_settings() {
        let directory = tempfile::tempdir().unwrap();
        let store = SettingsStore::at(directory.path().join("settings.json"));
        store.save(&Settings::default()).unwrap();
        let replacement = Settings {
            auto_copy: false,
            ..Settings::default()
        };
        store.save(&replacement).unwrap();
        assert_eq!(store.load().unwrap(), replacement);
    }

    #[test]
    fn malformed_settings_move_aside_so_a_save_cannot_overwrite_them() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        fs::write(&path, b"{").unwrap();
        let store = SettingsStore::at(path.clone());

        let Err(PlatformError::InvalidSettings { path: moved, .. }) = store.load() else {
            panic!("malformed settings must be reported");
        };
        assert!(
            moved
                .to_string_lossy()
                .starts_with(&format!("{}.bad-", path.display()))
        );
        store.save(&Settings::default()).unwrap();
        assert_eq!(fs::read(moved).unwrap(), b"{");
        assert_eq!(store.load().unwrap(), Settings::default());
    }

    #[test]
    fn newer_fields_are_filled_from_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"auto_copy":false}"#).unwrap();
        assert!(!settings.auto_copy);
        assert_eq!(settings.theme, ThemePreference::System);
        assert_eq!(settings.format, ExportFormat::Png);
        assert_eq!(settings.hotkeys, HotkeySettings::default());
        assert!(settings.screenshot_directory.is_none());
        assert_eq!(settings.auto_save, AutoSave::default());
        assert!(!settings.downscale_on_save);
        assert_eq!(settings.window_capture, WindowCaptureStyle::default());
        assert_eq!(settings.scroll_max_frames, 40);
        assert_eq!(settings.scroll_settle_ms, 250);
    }

    #[test]
    fn auto_save_defaults_to_off_and_partial_json_fills_the_rest() {
        let off = AutoSave::default();
        assert_eq!(
            off,
            AutoSave {
                enabled: false,
                on_capture: true,
                on_copy: false,
                on_save: false,
            }
        );
        assert!(!off.saves_on_capture() && !off.saves_on_copy() && !off.saves_on_save());
        let settings: Settings = serde_json::from_str(r#"{"auto_save":{"on_copy":true}}"#).unwrap();
        assert_eq!(
            settings.auto_save,
            AutoSave {
                enabled: false,
                on_capture: true,
                on_copy: true,
                on_save: false,
            }
        );
    }

    #[test]
    fn auto_save_options_act_only_while_the_main_switch_is_on() {
        let all = AutoSave {
            enabled: true,
            on_capture: true,
            on_copy: true,
            on_save: true,
        };
        assert!(all.saves_on_capture() && all.saves_on_copy() && all.saves_on_save());
        let off = AutoSave {
            enabled: false,
            ..all
        };
        assert!(!off.saves_on_capture() && !off.saves_on_copy() && !off.saves_on_save());
    }

    #[test]
    fn theme_preferences_use_lowercase_json() {
        for (preference, json) in [
            (ThemePreference::System, r#""system""#),
            (ThemePreference::Light, r#""light""#),
            (ThemePreference::Dark, r#""dark""#),
        ] {
            assert_eq!(serde_json::to_string(&preference).unwrap(), json);
            assert_eq!(
                serde_json::from_str::<ThemePreference>(json).unwrap(),
                preference
            );
        }
    }
}
