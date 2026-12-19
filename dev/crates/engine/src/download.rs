//! 1 本のダウンロード。yt-dlp の出力を読み取って進捗を返す。
use m3_core::model::{Format, Kind};
use m3_core::settings::Settings;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Spec {
    pub url: String,
    pub format: Format,
    pub dir: PathBuf,
    pub template: String,
}

#[derive(Debug)]
pub enum Event {
    Progress { frac: f32, speed: f64, eta: Option<f64>, downloaded: f64, total: f64 },
    Title(String),
    Converting,
    Done(PathBuf),
    Failed(String),
    /// 一時停止・中止で止めた
    Stopped,
}

/// 動作を止めるための合図。pid を入れておき、`stop` で子プロセスごと止める。
#[derive(Clone, Default)]
pub struct Handle {
    pid: Arc<AtomicU32>,
    stopped: Arc<std::sync::atomic::AtomicBool>,
}
impl Handle {
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        let pid = self.pid.load(Ordering::SeqCst);
        if pid != 0 {
            crate::kill_tree(pid);
        }
    }
}

pub fn build_args(spec: &Spec, st: &Settings) -> Vec<String> {
    let mut a: Vec<String> = crate::common_args(st);
    let mut push = |x: &str| a.push(x.to_string());
    for x in ["--newline", "--progress", "--no-playlist", "--windows-filenames", "--ignore-config", "-c"] {
        push(x);
    }
    push("--progress-template");
    push("download:M3P|%(progress.status)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s");
    push("--progress-template");
    push("postprocess:M3Q|%(progress.status)s");
    push("--print");
    push("after_move:M3F|%(filepath)s");
    push("--print");
    push("before_dl:M3T|%(title)s");
    push("--retries");
    push(&st.retries.to_string());
    if !st.rate_limit.trim().is_empty() {
        push("--limit-rate");
        push(st.rate_limit.trim());
    }
    push("-P");
    push(&spec.dir.display().to_string());
    push("-o");
    push(&spec.template);
    let f = &spec.format;
    match f.kind {
        Kind::Video => {
            let h = if f.height > 0 { format!("[height<={}]", f.height) } else { String::new() };
            push("-f");
            push(&format!("bv*{h}+ba/b{h}"));
            let sort = match f.container.as_str() {
                "mp4" => "res,vcodec:h264,acodec:m4a",
                "webm" => "res,vcodec:vp9,acodec:opus",
                _ => "res",
            };
            push("-S");
            push(sort);
            push("--merge-output-format");
            push(&f.container);
            if st.embed_thumbnail && f.container != "webm" {
                push("--embed-thumbnail");
            }
            if st.subtitles {
                push("--write-subs");
                push("--sub-langs");
                push(&st.sub_langs);
                push("--embed-subs");
            }
        }
        Kind::Audio => {
            push("-f");
            push("ba/b");
            push("-x");
            push("--audio-format");
            push(&f.container);
            if f.container == "mp3" {
                push("--audio-quality");
                push(&if f.abr > 0 { format!("{}K", f.abr) } else { "0".into() });
            }
            if st.embed_thumbnail && f.container != "wav" {
                push("--embed-thumbnail");
            }
        }
    }
    if st.embed_metadata {
        push("--embed-metadata");
    }
    if st.write_description {
        push("--write-description");
    }
    a.push("--".into());
    a.push(spec.url.clone());
    a
}

/// ブロックして実行する (呼び出し側でスレッドを用意する)。
pub fn run(spec: &Spec, st: &Settings, handle: &Handle, mut on: impl FnMut(Event)) {
    let exe = m3_core::paths::tool("yt-dlp.exe");
    let mut c = crate::command(&exe);
    c.args(build_args(spec, st)).stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::null());
    let mut child = match c.spawn() {
        Ok(c) => c,
        Err(e) => return on(Event::Failed(format!("{}: {e}", exe.display()))),
    };
    handle.pid.store(child.id(), Ordering::SeqCst);
    if handle.stopped.load(Ordering::SeqCst) {
        crate::kill_tree(child.id());
    }
    // エラー文は別スレッドで集める
    let stderr = child.stderr.take();
    let err_thread = std::thread::spawn(move || {
        let mut last = String::new();
        if let Some(e) = stderr {
            for l in BufReader::new(e).lines().map_while(Result::ok) {
                if l.contains("ERROR") {
                    last = l;
                }
            }
        }
        last
    });
    let mut file: Option<PathBuf> = None;
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if let Some(r) = line.strip_prefix("M3P|") {
                let p: Vec<&str> = r.split('|').collect();
                let num = |i: usize| p.get(i).and_then(|x| x.trim().parse::<f64>().ok());
                match p.first().copied() {
                    Some("downloading") => {
                        let downloaded = num(1).unwrap_or(0.0);
                        let total = num(2).or_else(|| num(3)).unwrap_or(0.0);
                        let frac = if total > 0.0 { (downloaded / total) as f32 } else { 0.0 };
                        on(Event::Progress { frac, speed: num(4).unwrap_or(0.0), eta: num(5), downloaded, total });
                    }
                    Some("finished") => on(Event::Progress { frac: 1.0, speed: 0.0, eta: None, downloaded: 0.0, total: 0.0 }),
                    _ => {}
                }
            } else if let Some(t) = line.strip_prefix("M3T|") {
                on(Event::Title(t.trim().to_string()));
            } else if line.starts_with("M3Q|started") {
                on(Event::Converting);
            } else if let Some(p) = line.strip_prefix("M3F|") {
                file = Some(PathBuf::from(p.trim()));
            }
        }
    }
    let status = child.wait();
    let err = err_thread.join().unwrap_or_default();
    handle.pid.store(0, Ordering::SeqCst);
    if handle.stopped.load(Ordering::SeqCst) {
        return on(Event::Stopped);
    }
    match status {
        Ok(s) if s.success() => on(Event::Done(file.unwrap_or_default())),
        _ => on(Event::Failed(if err.is_empty() { m3_core::tr_owned("ダウンロードに失敗しました") } else { err.trim().to_string() })),
    }
}
