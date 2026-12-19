//! URL の解析 (yt-dlp -J)。
use m3_core::model::{Entry, MediaInfo};
use m3_core::settings::Settings;
use serde_json::Value;

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

fn thumb(v: &Value) -> Option<String> {
    if let Some(t) = v.get("thumbnail").and_then(|x| x.as_str()) {
        return Some(t.to_string());
    }
    v.get("thumbnails").and_then(|x| x.as_array()).and_then(|a| a.last()).and_then(|t| t.get("url")).and_then(|x| x.as_str()).map(|x| x.to_string())
}

fn entry(v: &Value, fallback_url: &str) -> Entry {
    let url = v.get("webpage_url").or_else(|| v.get("url")).and_then(|x| x.as_str()).unwrap_or(fallback_url).to_string();
    Entry {
        url,
        id: s(v, "id"),
        title: { let t = s(v, "title"); if t.is_empty() { s(v, "id") } else { t } },
        uploader: { let u = s(v, "uploader"); if u.is_empty() { s(v, "channel") } else { u } },
        duration: v.get("duration").and_then(|x| x.as_f64()),
        thumbnail: thumb(v),
    }
}

pub fn probe(url: &str, st: &Settings) -> Result<MediaInfo, String> {
    let exe = m3_core::paths::tool("yt-dlp.exe");
    if !exe.exists() {
        return Err(m3_core::tf!("yt-dlp が見つかりません: {}", exe.display()));
    }
    let mut c = crate::command(&exe);
    c.args(["-J", "--flat-playlist", "--no-warnings", "--no-call-home"]).args(crate::common_args(st)).arg("--").arg(url);
    // --no-call-home は新しい版では無効なので、失敗したら付けずに再実行する
    let mut out = c.output().map_err(|e| e.to_string())?;
    if !out.status.success() && String::from_utf8_lossy(&out.stderr).contains("no-call-home") {
        let mut c = crate::command(&exe);
        c.args(["-J", "--flat-playlist", "--no-warnings"]).args(crate::common_args(st)).arg("--").arg(url);
        out = c.output().map_err(|e| e.to_string())?;
    }
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let line = err.lines().rev().find(|l| l.contains("ERROR")).unwrap_or(err.lines().last().unwrap_or("")).trim().to_string();
        return Err(if line.is_empty() { m3_core::tr_owned("解析に失敗しました") } else { line });
    }
    let v: Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    if v.get("_type").and_then(|x| x.as_str()) == Some("playlist") {
        let entries: Vec<Entry> = v.get("entries").and_then(|x| x.as_array()).map(|a| a.iter().filter(|e| !e.is_null()).map(|e| entry(e, url)).collect()).unwrap_or_default();
        Ok(MediaInfo { url: url.into(), title: s(&v, "title"), uploader: { let u = s(&v, "uploader"); if u.is_empty() { s(&v, "channel") } else { u } }, is_playlist: true, entries, max_height: 0, heights: Vec::new() })
    } else {
        let e = entry(&v, url);
        let mut heights: Vec<u32> = v.get("formats").and_then(|x| x.as_array()).map(|a| a.iter().filter(|f| f.get("vcodec").and_then(|c| c.as_str()) != Some("none")).filter_map(|f| f.get("height").and_then(|h| h.as_u64())).map(|h| h as u32).collect()).unwrap_or_default();
        heights.sort_unstable_by(|a, b| b.cmp(a));
        heights.dedup();
        let max_height = heights.first().copied().unwrap_or(0);
        Ok(MediaInfo { url: url.into(), title: e.title.clone(), uploader: e.uploader.clone(), is_playlist: false, entries: vec![Entry { url: url.into(), ..e }], max_height, heights })
    }
}

/// サムネイルを取得してキャッシュする (取れなければ None)
pub fn fetch_thumb(url: &str) -> Option<std::path::PathBuf> {
    use sha2::{Digest, Sha256};
    let dir = m3_core::paths::data_dir().join("thumbs");
    std::fs::create_dir_all(&dir).ok()?;
    let h: String = Sha256::digest(url.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect();
    let path_part = url.split('?').next().unwrap_or(url).to_lowercase();
    let ext = ["png", "webp", "jpg", "jpeg"].iter().find(|e| path_part.ends_with(&format!(".{e}"))).copied().unwrap_or("jpg");
    let dest = dir.join(format!("{h}.{ext}"));
    if dest.exists() {
        return Some(dest);
    }
    let mut r = ureq::get(url).header("User-Agent", "m3imdl").call().ok()?;
    let bytes = r.body_mut().with_config().limit(10 * 1024 * 1024).read_to_vec().ok()?;
    std::fs::write(&dest, bytes).ok()?;
    Some(dest)
}
