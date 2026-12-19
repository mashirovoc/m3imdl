//! 動作確認用: cargo run -p m3-engine --example dl -- <url> <video|audio> <container> <height|abr>
use m3_core::model::{Format, Kind};
use m3_engine::download::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let st = m3_core::settings::Settings::default();
    let kind = if a[2] == "audio" { Kind::Audio } else { Kind::Video };
    let n: u32 = a.get(4).and_then(|x| x.parse().ok()).unwrap_or(0);
    let f = Format { kind, container: a[3].clone(), height: if kind == Kind::Video { n } else { 0 }, abr: if kind == Kind::Audio { n } else { 0 } };
    let dir = std::env::temp_dir().join("m3dl-test");
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(i) = m3_engine::probe::probe(&a[1], &st) {
        println!("probe ok: {} heights={:?} playlist={}", i.title, i.heights, i.is_playlist);
    } else {
        println!("probe FAILED: {:?}", m3_engine::probe::probe(&a[1], &st).err());
    }
    let spec = Spec { url: a[1].clone(), format: f, dir, template: "%(title)s.%(ext)s".into() };
    let mut last = -1i32;
    run(&spec, &st, &Handle::default(), |e| match e {
        Event::Progress { frac, .. } => { let p = (frac * 20.0) as i32; if p != last { last = p; println!("progress {:.0}%", frac * 100.0) } }
        other => println!("{other:?}"),
    });
}
