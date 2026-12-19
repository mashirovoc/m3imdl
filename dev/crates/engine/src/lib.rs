//! yt-dlp / ffmpeg の起動・進捗の読み取り・更新。
pub mod download;
pub mod probe;
pub mod update;

use std::process::Command;

/// コンソール窓を出さずにコマンドを作る
pub fn command(exe: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c.env("PYTHONUTF8", "1").env("PYTHONIOENCODING", "utf-8");
    c
}

/// ネットワーク・Cookie まわりの共通の引数
pub fn common_args(s: &m3_core::settings::Settings) -> Vec<String> {
    let mut a: Vec<String> = vec!["--encoding".into(), "utf-8".into(), "--no-colors".into(), "--ffmpeg-location".into(), m3_core::paths::ffmpeg_dir().display().to_string()];
    let deno = m3_core::paths::tool("deno.exe");
    if deno.exists() {
        a.extend(["--js-runtimes".into(), format!("deno:{}", deno.display())]);
    }
    if !s.proxy.trim().is_empty() {
        a.extend(["--proxy".into(), s.proxy.trim().into()]);
    }
    if !s.cookies_file.trim().is_empty() {
        a.extend(["--cookies".into(), s.cookies_file.trim().into()]);
    } else if !s.cookies_browser.is_empty() {
        a.extend(["--cookies-from-browser".into(), s.cookies_browser.clone()]);
    }
    a
}

/// プロセスを子プロセスごと止める (yt-dlp は ffmpeg などを起動するため)
pub fn kill_tree(pid: u32) {
    let _ = command("taskkill").args(["/T", "/F", "/PID", &pid.to_string()]).output();
}
