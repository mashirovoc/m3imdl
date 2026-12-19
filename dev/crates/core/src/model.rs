use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Video,
    Audio,
}

/// 保存する形式の選択
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Format {
    pub kind: Kind,
    /// 動画: mp4 / webm / mkv。音声: mp3 / m4a / opus / flac / wav
    pub container: String,
    /// 動画の最大の高さ (0 = 最高)
    pub height: u32,
    /// mp3 のビットレート kbps (0 = 最高)
    pub abr: u32,
}

impl Format {
    pub fn label(&self) -> String {
        match self.kind {
            Kind::Video => {
                let q = if self.height == 0 { "最高".to_string() } else { format!("{}p", self.height) };
                format!("{} · {}", self.container.to_uppercase(), q)
            }
            Kind::Audio => {
                if self.container == "mp3" && self.abr > 0 {
                    format!("MP3 · {}kbps", self.abr)
                } else {
                    self.container.to_uppercase()
                }
            }
        }
    }
}

pub const VIDEO_CONTAINERS: &[&str] = &["mp4", "webm", "mkv"];
pub const AUDIO_CONTAINERS: &[&str] = &["mp3", "m4a", "opus", "flac", "wav"];
pub const HEIGHTS: &[u32] = &[0, 2160, 1440, 1080, 720, 480, 360];
pub const ABRS: &[u32] = &[0, 320, 192, 128];

/// 解析で得た 1 本の動画
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Entry {
    pub url: String,
    pub id: String,
    pub title: String,
    pub uploader: String,
    pub duration: Option<f64>,
    pub thumbnail: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct MediaInfo {
    pub url: String,
    pub title: String,
    pub uploader: String,
    pub is_playlist: bool,
    pub entries: Vec<Entry>,
    /// 取得できる最大の高さ (単体のみ。不明なら 0)
    pub max_height: u32,
    /// 取得できる動画の高さの一覧 (大きい順。単体のみ)
    pub heights: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Queued,
    Downloading,
    Converting,
    Paused,
    Done,
    Failed(String),
    Cancelled,
}

impl Status {
    pub fn is_active(&self) -> bool {
        matches!(self, Status::Downloading | Status::Converting)
    }
    pub fn is_finished(&self) -> bool {
        matches!(self, Status::Done | Status::Failed(_) | Status::Cancelled)
    }
}

pub fn format_duration(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    let (h, m, s) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub fn format_bytes(b: f64) -> String {
    const U: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut v = b;
    let mut i = 0;
    while v >= 1024.0 && i < 3 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{} B", v as u64) } else { format!("{v:.1} {}", U[i]) }
}
