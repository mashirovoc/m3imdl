//! yt-dlp / ffmpeg のバージョン確認と更新 (GitHub Releases から取得し、SHA256 を確かめて置き換える)。
use m3_core::paths;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const YTDLP_API: &str = "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
const FFMPEG_API: &str = "https://api.github.com/repos/BtbN/FFmpeg-Builds/releases/tags/latest";
const FFMPEG_ZIP: &str = "ffmpeg-master-latest-win64-gpl.zip";
const DENO_API: &str = "https://api.github.com/repos/denoland/deno/releases/latest";
const DENO_ZIP: &str = "deno-x86_64-pc-windows-msvc.zip";

#[derive(Clone, Debug, Default)]
pub struct Versions {
    pub ytdlp_current: Option<String>,
    pub ytdlp_latest: Option<String>,
    pub ffmpeg_current: Option<String>,
    pub ffmpeg_stamp_current: Option<String>,
    pub ffmpeg_stamp_latest: Option<String>,
    pub deno_current: Option<String>,
    pub deno_latest: Option<String>,
}

impl Versions {
    pub fn deno_outdated(&self) -> bool {
        matches!((&self.deno_current, &self.deno_latest), (Some(c), Some(l)) if c != l) || (self.deno_current.is_none() && self.deno_latest.is_some())
    }
    pub fn ytdlp_outdated(&self) -> bool {
        matches!((&self.ytdlp_current, &self.ytdlp_latest), (Some(c), Some(l)) if c != l)
    }
    pub fn ffmpeg_outdated(&self) -> bool {
        matches!((&self.ffmpeg_stamp_current, &self.ffmpeg_stamp_latest), (Some(c), Some(l)) if c != l)
            || (self.ffmpeg_stamp_current.is_none() && self.ffmpeg_stamp_latest.is_some())
    }
}

fn get(url: &str) -> Result<ureq::http::Response<ureq::Body>, String> {
    ureq::get(url).header("User-Agent", "m3imdl").header("Accept", "application/vnd.github+json").call().map_err(|e| e.to_string())
}
fn get_json(url: &str) -> Result<Value, String> {
    let mut r = get(url)?;
    let s = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| e.to_string())
}

fn first_line(exe: &Path, arg: &str) -> Option<String> {
    let o = crate::command(exe).arg(arg).output().ok()?;
    String::from_utf8_lossy(&o.stdout).lines().next().map(|l| l.trim().to_string())
}

pub fn ytdlp_version() -> Option<String> {
    first_line(&paths::tool("yt-dlp.exe"), "--version")
}
pub fn ffmpeg_version() -> Option<String> {
    // "ffmpeg version N-12345-gabcdef ..." → 3 語目
    first_line(&paths::tool("ffmpeg.exe"), "-version").and_then(|l| l.split_whitespace().nth(2).map(|x| x.to_string()))
}

fn stamp_file(dir: &Path) -> PathBuf {
    dir.join("ffmpeg.stamp")
}
fn ffmpeg_stamp() -> Option<String> {
    for d in [paths::user_engine_dir(), paths::bundled_engine_dir()] {
        if let Ok(s) = std::fs::read_to_string(stamp_file(&d)) {
            return Some(s.trim().to_string());
        }
    }
    None
}

fn asset<'a>(rel: &'a Value, name: &str) -> Option<&'a Value> {
    rel.get("assets")?.as_array()?.iter().find(|a| a.get("name").and_then(|n| n.as_str()) == Some(name))
}

/// 現在の版と、GitHub の最新を調べる
pub fn check() -> Result<Versions, String> {
    let mut v = Versions { ytdlp_current: ytdlp_version(), ffmpeg_current: ffmpeg_version(), ffmpeg_stamp_current: ffmpeg_stamp(), ..Default::default() };
    v.deno_current = deno_version();
    v.deno_latest = get_json(DENO_API).ok().and_then(|j| j.get("tag_name").and_then(|x| x.as_str()).map(|t| t.trim_start_matches('v').to_string()));
    v.ytdlp_latest = get_json(YTDLP_API)?.get("tag_name").and_then(|x| x.as_str()).map(|x| x.to_string());
    let f = get_json(FFMPEG_API)?;
    v.ffmpeg_stamp_latest = asset(&f, FFMPEG_ZIP).and_then(|a| a.get("updated_at")).and_then(|x| x.as_str()).map(|x| x.to_string());
    Ok(v)
}

/// URL をファイルに保存しながら SHA256 を求める
fn download_to(url: &str, dest: &Path, mut progress: impl FnMut(f32)) -> Result<String, String> {
    let r = get(url)?;
    let total: f64 = r.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let mut reader = r.into_body().into_reader();
    let mut f = std::fs::File::create(dest).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut got = 0f64;
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        f.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        got += n as f64;
        if total > 0.0 {
            progress((got / total) as f32);
        }
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// チェックサム一覧 ("<hash>  <name>" の行) から名前に合うハッシュを探す
fn find_hash(sums: &str, name: &str) -> Option<String> {
    // "Hash : XXXX" 形式 (名前なし) にも対応する
    let bare = || sums.split(|c: char| !c.is_ascii_hexdigit()).find(|t| t.len() == 64).map(|t| t.to_lowercase());
    sums.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        let (h, n) = (it.next()?, it.next()?);
        (n.trim_start_matches('*') == name).then(|| h.to_lowercase())
    })
    .or_else(bare)
}

fn text(url: &str) -> Result<String, String> {
    get(url)?.body_mut().read_to_string().map_err(|e| e.to_string())
}

/// 一時ファイルを本来の場所へ置き換える
fn replace(tmp: &Path, dest: &Path) -> Result<(), String> {
    if dest.exists() {
        let _ = std::fs::remove_file(dest.with_extension("old"));
        std::fs::rename(dest, dest.with_extension("old")).map_err(|e| format!("{}: {e}", dest.display()))?;
    }
    std::fs::rename(tmp, dest).map_err(|e| {
        let _ = std::fs::rename(dest.with_extension("old"), dest);
        format!("{}: {e}", dest.display())
    })?;
    let _ = std::fs::remove_file(dest.with_extension("old"));
    Ok(())
}

pub fn update_ytdlp(progress: impl FnMut(f32)) -> Result<String, String> {
    let rel = get_json(YTDLP_API)?;
    let tag = rel.get("tag_name").and_then(|x| x.as_str()).ok_or("tag_name")?.to_string();
    let url = asset(&rel, "yt-dlp.exe").and_then(|a| a.get("browser_download_url")).and_then(|x| x.as_str()).ok_or(m3_core::tr_owned("yt-dlp.exe がありません"))?;
    let sums = asset(&rel, "SHA2-256SUMS").and_then(|a| a.get("browser_download_url")).and_then(|x| x.as_str()).map(text).transpose()?;
    let dir = paths::user_engine_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tmp = dir.join("yt-dlp.exe.part");
    let hash = download_to(url, &tmp, progress)?;
    if let Some(expect) = sums.as_deref().and_then(|s| find_hash(s, "yt-dlp.exe")) {
        if expect != hash {
            let _ = std::fs::remove_file(&tmp);
            return Err(m3_core::tr_owned("SHA256 が一致しません"));
        }
    }
    replace(&tmp, &dir.join("yt-dlp.exe"))?;
    Ok(tag)
}

pub fn update_ffmpeg(mut progress: impl FnMut(f32)) -> Result<String, String> {
    let rel = get_json(FFMPEG_API)?;
    let a = asset(&rel, FFMPEG_ZIP).ok_or(m3_core::tr_owned("ffmpeg の zip がありません"))?;
    let url = a.get("browser_download_url").and_then(|x| x.as_str()).ok_or("url")?.to_string();
    let stamp = a.get("updated_at").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let sums = asset(&rel, "checksums.sha256").and_then(|a| a.get("browser_download_url")).and_then(|x| x.as_str()).map(text).transpose()?;
    let dir = paths::user_engine_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let zip_path = dir.join("ffmpeg.zip.part");
    let hash = download_to(&url, &zip_path, |p| progress(p * 0.9))?;
    if let Some(expect) = sums.as_deref().and_then(|s| find_hash(s, FFMPEG_ZIP)) {
        if expect != hash {
            let _ = std::fs::remove_file(&zip_path);
            return Err(m3_core::tr_owned("SHA256 が一致しません"));
        }
    }
    // zip から ffmpeg.exe / ffprobe.exe だけを取り出す
    let res = (|| -> Result<(), String> {
        let mut z = zip::ZipArchive::new(std::fs::File::open(&zip_path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        for name in ["ffmpeg.exe", "ffprobe.exe"] {
            let idx = (0..z.len()).find(|&i| z.name_for_index(i).and_then(|r| r.ok()).map(|n| n.ends_with(&format!("/bin/{name}"))).unwrap_or(false)).ok_or(m3_core::tf!("{} が zip にありません", name))?;
            let tmp = dir.join(format!("{name}.part"));
            let mut out = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
            std::io::copy(&mut z.by_index(idx).map_err(|e| e.to_string())?, &mut out).map_err(|e| e.to_string())?;
            drop(out);
            replace(&tmp, &dir.join(name))?;
        }
        Ok(())
    })();
    let _ = std::fs::remove_file(&zip_path);
    res?;
    let _ = std::fs::write(stamp_file(&dir), &stamp);
    progress(1.0);
    Ok(stamp)
}

pub fn deno_version() -> Option<String> {
    // "deno 2.9.9 (stable, release, ...)" → 2 語目
    first_line(&paths::tool("deno.exe"), "--version").and_then(|l| l.split_whitespace().nth(1).map(|x| x.to_string()))
}

pub fn update_deno(mut progress: impl FnMut(f32)) -> Result<String, String> {
    let rel = get_json(DENO_API)?;
    let tag = rel.get("tag_name").and_then(|x| x.as_str()).ok_or("tag_name")?.trim_start_matches('v').to_string();
    let url = asset(&rel, DENO_ZIP).and_then(|a| a.get("browser_download_url")).and_then(|x| x.as_str()).ok_or(m3_core::tr_owned("deno の zip がありません"))?.to_string();
    let sums = asset(&rel, &format!("{DENO_ZIP}.sha256sum")).and_then(|a| a.get("browser_download_url")).and_then(|x| x.as_str()).map(text).transpose()?;
    let dir = paths::user_engine_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let zip_path = dir.join("deno.zip.part");
    let hash = download_to(&url, &zip_path, |p| progress(p * 0.95))?;
    if let Some(expect) = sums.as_deref().and_then(|s| find_hash(s, DENO_ZIP)) {
        if expect != hash {
            let _ = std::fs::remove_file(&zip_path);
            return Err(m3_core::tr_owned("SHA256 が一致しません"));
        }
    }
    let res = (|| -> Result<(), String> {
        let mut z = zip::ZipArchive::new(std::fs::File::open(&zip_path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let mut f = z.by_name("deno.exe").map_err(|e| e.to_string())?;
        let tmp = dir.join("deno.exe.part");
        let mut out = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        std::io::copy(&mut f, &mut out).map_err(|e| e.to_string())?;
        drop(out);
        replace(&tmp, &dir.join("deno.exe"))
    })();
    let _ = std::fs::remove_file(&zip_path);
    res?;
    progress(1.0);
    Ok(tag)
}

/// 見つからないエンジン (初回起動時に取得する)
pub fn missing() -> Vec<&'static str> {
    let mut v = Vec::new();
    if !paths::tool("yt-dlp.exe").exists() {
        v.push("yt-dlp");
    }
    if !paths::tool("ffmpeg.exe").exists() || !paths::tool("ffprobe.exe").exists() {
        v.push("ffmpeg");
    }
    if !paths::tool("deno.exe").exists() {
        v.push("deno");
    }
    v
}

/// 足りないものをすべて取得する。`on(名前, 進捗)`
pub fn install_missing(mut on: impl FnMut(&'static str, f32)) -> Result<(), String> {
    for name in missing() {
        on(name, 0.0);
        match name {
            "yt-dlp" => update_ytdlp(|p| on("yt-dlp", p)).map(|_| ())?,
            "ffmpeg" => update_ffmpeg(|p| on("ffmpeg", p)).map(|_| ())?,
            _ => update_deno(|p| on("deno", p)).map(|_| ())?,
        }
    }
    Ok(())
}
