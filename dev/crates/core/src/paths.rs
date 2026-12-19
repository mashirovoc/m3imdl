//! 設定・履歴・エンジンの置き場所。
use std::path::PathBuf;

fn env_dir(name: &str) -> PathBuf {
    PathBuf::from(std::env::var(name).unwrap_or_else(|_| ".".into())).join("m3imdl")
}
/// 設定: %APPDATA%\m3imdl
pub fn config_dir() -> PathBuf {
    env_dir("APPDATA")
}
/// 履歴・ログ・更新したエンジン: %LOCALAPPDATA%\m3imdl
pub fn data_dir() -> PathBuf {
    env_dir("LOCALAPPDATA")
}
pub fn logs_dir() -> PathBuf {
    data_dir().join("logs")
}
/// 更新したエンジンの置き場 (書き込める場所)
pub fn user_engine_dir() -> PathBuf {
    data_dir().join("engine")
}
/// インストーラーが置いた同梱のエンジン (exe の隣の engine/、開発時は dev/vendor/engine)
pub fn bundled_engine_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        for dir in exe.ancestors().skip(1).take(6) {
            for rel in ["engine", "vendor/engine"] {
                let p = dir.join(rel);
                if p.join("yt-dlp.exe").exists() {
                    return p;
                }
            }
        }
    }
    PathBuf::from("vendor/engine")
}
/// `yt-dlp.exe` などの場所。更新版 → 同梱版の順に探す。
pub fn tool(name: &str) -> PathBuf {
    let u = user_engine_dir().join(name);
    if u.exists() {
        return u;
    }
    bundled_engine_dir().join(name)
}
/// ffmpeg の入ったフォルダ (yt-dlp の --ffmpeg-location に渡す)
pub fn ffmpeg_dir() -> PathBuf {
    let u = user_engine_dir();
    if u.join("ffmpeg.exe").exists() {
        return u;
    }
    bundled_engine_dir()
}
pub fn downloads_dir() -> PathBuf {
    PathBuf::from(std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into())).join("Downloads")
}
