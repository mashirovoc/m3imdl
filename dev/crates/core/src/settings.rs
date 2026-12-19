use crate::model::{Format, Kind};
use crate::paths;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// "auto" / "ja" / "en"
    pub language: String,
    pub theme_mode: ThemeMode,
    pub video_dir: PathBuf,
    pub audio_dir: PathBuf,
    pub filename_template: String,
    pub number_playlist: bool,
    pub kind: Kind,
    pub video_container: String,
    pub video_height: u32,
    pub audio_container: String,
    pub audio_abr: u32,
    pub concurrency: u32,
    pub embed_thumbnail: bool,
    pub embed_metadata: bool,
    pub subtitles: bool,
    pub sub_langs: String,
    pub write_description: bool,
    /// 例: 2M, 500K (空 = 無制限)
    pub rate_limit: String,
    pub retries: u32,
    pub proxy: String,
    /// "" / chrome / edge / firefox
    pub cookies_browser: String,
    pub cookies_file: String,
    pub auto_update_check: bool,
    pub last_update_check: u64,
    pub terms_accepted: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let dl = paths::downloads_dir();
        Settings {
            language: "auto".into(),
            theme_mode: ThemeMode::System,
            video_dir: dl.clone(),
            audio_dir: dl,
            filename_template: "%(title)s [%(id)s].%(ext)s".into(),
            number_playlist: false,
            kind: Kind::Video,
            video_container: "mp4".into(),
            video_height: 0,
            audio_container: "mp3".into(),
            audio_abr: 192,
            concurrency: 2,
            embed_thumbnail: true,
            embed_metadata: true,
            subtitles: false,
            sub_langs: "ja,en".into(),
            write_description: false,
            rate_limit: String::new(),
            retries: 10,
            proxy: String::new(),
            cookies_browser: String::new(),
            cookies_file: String::new(),
            auto_update_check: true,
            last_update_check: 0,
            terms_accepted: false,
        }
    }
}

impl Settings {
    fn file() -> PathBuf {
        paths::config_dir().join("config.toml")
    }
    pub fn load() -> Settings {
        std::fs::read_to_string(Self::file()).ok().and_then(|s| toml::from_str(&s).ok()).unwrap_or_default()
    }
    pub fn save(&self) {
        let _ = std::fs::create_dir_all(paths::config_dir());
        if let Ok(s) = toml::to_string_pretty(self) {
            let _ = std::fs::write(Self::file(), s);
        }
    }
    /// 既定の形式
    pub fn default_format(&self) -> Format {
        match self.kind {
            Kind::Video => Format { kind: Kind::Video, container: self.video_container.clone(), height: self.video_height, abr: 0 },
            Kind::Audio => Format { kind: Kind::Audio, container: self.audio_container.clone(), height: 0, abr: self.audio_abr },
        }
    }
    pub fn dir_for(&self, kind: Kind) -> &PathBuf {
        match kind {
            Kind::Video => &self.video_dir,
            Kind::Audio => &self.audio_dir,
        }
    }
}
