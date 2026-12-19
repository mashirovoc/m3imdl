//! アプリ全体の状態と、UI に依存しないロジック。
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use m3_core::history::{self, HistoryItem};
use m3_core::model::{Entry, Format, Kind, MediaInfo, Status};
use m3_core::settings::{Settings, ThemeMode};
use m3_core::theme::Palette;
use m3_core::{i18n, tf, tr_owned};
use m3_engine::download::{self, Event, Handle, Spec};
use m3_engine::update::Versions;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Download,
    History,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DropMenu {
    Quality,
    Concurrency,
    Retries,
    Language,
    Theme,
    Browser,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsTab {
    Download,
    Meta,
    Look,
    Engine,
}

pub enum Analysis {
    Idle,
    Loading,
    Ready { info: MediaInfo, thumb: Option<PathBuf>, selected: Vec<bool> },
    Error(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Want {
    None,
    Pause,
    Cancel,
}

pub struct Job {
    pub id: u64,
    pub title: String,
    pub uploader: String,
    pub thumb: Option<PathBuf>,
    pub url: String,
    pub spec: Spec,
    pub format: Format,
    pub status: Status,
    pub frac: f32,
    pub speed: f64,
    pub eta: Option<f64>,
    pub path: Option<PathBuf>,
    pub size: u64,
    handle: Handle,
    auto_retries: u8,
    want: Want,
}

pub enum UiMsg {
    Probed { seq: u64, result: Result<MediaInfo, String>, thumb: Option<PathBuf> },
    Job(u64, Event),
    Versions(Result<Versions, String>),
    EngineProgress(f32),
    EngineDone(&'static str, Result<String, String>),
    SetupProgress(&'static str, f32),
    JobMeta { id: u64, title: Option<String>, thumb: Option<PathBuf> },
    SetupDone(Result<(), String>),
}

#[derive(Default)]
pub struct SetupState {
    pub name: &'static str,
    pub frac: f32,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct EngineState {
    /// 初回起動時のエンジン取得
    pub setup: Option<SetupState>,
    pub versions: Option<Versions>,
    pub checking: bool,
    /// 更新中のもの ("yt-dlp" / "ffmpeg") と進捗
    pub updating: Option<&'static str>,
    pub progress: f32,
    pub message: Option<(String, bool)>,
}

pub struct SettingsInputs {
    pub template: Entity<InputState>,
    pub rate: Entity<InputState>,
    pub proxy: Entity<InputState>,
    pub cookies_file: Entity<InputState>,
    pub sub_langs: Entity<InputState>,
}

pub struct AppView {
    pub settings: Settings,
    pub palette: Palette,
    pub dark: bool,
    pub page: Page,
    pub page_epoch: u32,
    pub settings_tab: SettingsTab,
    pub url_input: Entity<InputState>,
    pub search_input: Entity<InputState>,
    pub inputs: SettingsInputs,
    pub analysis: Analysis,
    probe_seq: u64,
    pub format: Format,
    pub jobs: Vec<Job>,
    next_id: u64,
    pub history: Vec<HistoryItem>,
    pub engine: EngineState,
    pub toast: Option<(String, Instant)>,
    /// 開いているドロップダウン
    pub menu: Option<DropMenu>,
    fonts_lang: i18n::Lang,
    pub menu_closed: Instant,
    pub focus: FocusHandle,
    tx: Sender<UiMsg>,
    rx: Receiver<UiMsg>,
}

impl AppView {
    pub fn is_dark_system(window: &Window) -> bool {
        matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark)
    }

    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = Settings::load();
        i18n::set_language(i18n::resolve(&settings.language));
        let dark = match settings.theme_mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => Self::is_dark_system(window),
        };
        let palette = Palette::pop(dark);
        crate::theme_bridge::apply(&palette, dark, window, cx);
        let (tx, rx) = channel();

        let url_input = cx.new(|cx| InputState::new(window, cx).placeholder(i18n::tr("動画・プレイリストの URL を貼り付け")));
        cx.subscribe_in(&url_input, window, |this: &mut AppView, _, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                this.analyze(window, cx);
            }
        })
        .detach();
        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder(i18n::tr("履歴を検索")));
        cx.subscribe(&search_input, |_: &mut AppView, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();

        fn bind(window: &mut Window, cx: &mut Context<AppView>, init: &str, placeholder: &'static str, set: fn(&mut Settings, String)) -> Entity<InputState> {
            let e = cx.new(|cx| InputState::new(window, cx).placeholder(i18n::tr(placeholder)));
            let init = init.to_string();
            e.update(cx, |i, cx| i.set_value(init, window, cx));
            cx.subscribe(&e, move |this: &mut AppView, input, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    set(&mut this.settings, input.read(cx).value().to_string());
                    this.settings.save();
                }
            })
            .detach();
            e
        }
        let inputs = SettingsInputs {
            template: bind(window, cx, &settings.filename_template, "%(title)s [%(id)s].%(ext)s", |s, v| s.filename_template = v),
            rate: bind(window, cx, &settings.rate_limit, "例: 2M (空欄で無制限)", |s, v| s.rate_limit = v),
            proxy: bind(window, cx, &settings.proxy, "例: http://127.0.0.1:8080", |s, v| s.proxy = v),
            cookies_file: bind(window, cx, &settings.cookies_file, "cookies.txt のパス", |s, v| s.cookies_file = v),
            sub_langs: bind(window, cx, &settings.sub_langs, "例: ja,en", |s, v| s.sub_langs = v),
        };

        // 背景のスレッドからの知らせを受け取る
        cx.spawn_in(window, async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(80)).await;
            if this.update_in(cx, |this, window, cx| this.drain(window, cx)).is_err() {
                break;
            }
        })
        .detach();

        let format = settings.default_format();
        let mut s = AppView {
            settings,
            palette,
            dark,
            page: Page::Download,
            page_epoch: 0,
            settings_tab: SettingsTab::Download,
            url_input,
            search_input,
            inputs,
            analysis: Analysis::Idle,
            probe_seq: 0,
            format,
            jobs: Vec::new(),
            next_id: 1,
            history: history::load(),
            engine: EngineState::default(),
            toast: None,
            menu: None,
            fonts_lang: i18n::language(),
            menu_closed: Instant::now(),
            focus: cx.focus_handle(),
            tx,
            rx,
        };
        if !m3_engine::update::missing().is_empty() {
            s.start_setup();
        } else
        // 1 日 1 回、エンジンの更新を確認する
        if s.settings.auto_update_check && history::now().saturating_sub(s.settings.last_update_check) > 86400 {
            s.check_updates();
        } else {
            s.read_versions();
        }
        s
    }

    // ---- 設定・テーマ ----
    pub fn save(&self) {
        self.settings.save();
    }

    pub fn recompute_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dark = match self.settings.theme_mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => Self::is_dark_system(window),
        };
        self.palette = Palette::pop(self.dark);
        crate::theme_bridge::apply(&self.palette, self.dark, window, cx);
        cx.notify();
    }

    pub fn set_page(&mut self, p: Page, cx: &mut Context<Self>) {
        if self.page != p {
            self.page = p;
            self.page_epoch += 1;
            cx.notify();
        }
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, cx: &mut Context<Self>) {
        self.toast = Some((msg.into(), Instant::now()));
        cx.notify();
    }

    /// 形式の選択を変えて、既定として保存する
    pub fn set_format(&mut self, f: Format) {
        match f.kind {
            Kind::Video => {
                self.settings.video_container = f.container.clone();
                self.settings.video_height = f.height;
            }
            Kind::Audio => {
                self.settings.audio_container = f.container.clone();
                self.settings.audio_abr = f.abr;
            }
        }
        self.settings.kind = f.kind;
        self.save();
        self.format = f;
    }

    pub fn pick_kind(&mut self, k: Kind) {
        let mut s = self.settings.clone();
        s.kind = k;
        self.set_format(s.default_format());
    }

    // ---- 解析 ----
    pub fn urls_in_input(&self, cx: &App) -> Vec<String> {
        self.url_input.read(cx).value().split_whitespace().filter(|u| u.starts_with("http://") || u.starts_with("https://")).map(|u| u.to_string()).collect()
    }

    pub fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(t) = cx.read_from_clipboard().and_then(|c| c.text()) {
            let t = t.trim().to_string();
            self.url_input.update(cx, |i, cx| i.set_value(t, window, cx));
            self.analyze(window, cx);
        }
    }

    pub fn analyze(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if self.engine.setup.is_some() {
            self.show_toast(tr_owned("エンジンを準備しています。しばらくお待ちください"), cx);
            return;
        }
        let urls = self.urls_in_input(cx);
        if urls.is_empty() {
            self.show_toast(tr_owned("http(s) の URL を入力してください"), cx);
            return;
        }
        if urls.len() > 1 {
            // 複数の URL は、解析せずに、そのまま今の形式でキューへ入れる
            let f = self.format.clone();
            for u in &urls {
                let e = Entry { url: u.clone(), title: u.clone(), ..Default::default() };
                let id = self.enqueue(&e, f.clone(), None);
                self.fetch_meta(id, u.clone(), None);
            }
            self.show_toast(tf!("{} 件をキューに追加しました", urls.len()), cx);
            self.analysis = Analysis::Idle;
            self.pump(cx);
            return;
        }
        self.probe_seq += 1;
        let seq = self.probe_seq;
        self.analysis = Analysis::Loading;
        let (url, st, tx) = (urls[0].clone(), self.settings.clone(), self.tx.clone());
        std::thread::spawn(move || {
            let result = m3_engine::probe::probe(&url, &st);
            let thumb = match &result {
                Ok(i) if !i.is_playlist => i.entries.first().and_then(|e| e.thumbnail.clone()).and_then(|t| m3_engine::probe::fetch_thumb(&t)),
                _ => None,
            };
            let _ = tx.send(UiMsg::Probed { seq, result, thumb });
        });
        cx.notify();
    }

    pub fn toggle_entry(&mut self, i: usize) {
        if let Analysis::Ready { selected, .. } = &mut self.analysis {
            if let Some(s) = selected.get_mut(i) {
                *s = !*s;
            }
        }
    }
    pub fn select_all(&mut self, on: bool) {
        if let Analysis::Ready { selected, .. } = &mut self.analysis {
            selected.iter_mut().for_each(|s| *s = on);
        }
    }

    /// 解析結果から、選んだものをキューへ入れる
    pub fn add_selected(&mut self, cx: &mut Context<Self>) {
        let Analysis::Ready { info, thumb, selected } = &self.analysis else { return };
        let (info, thumb, selected) = (info.clone(), thumb.clone(), selected.clone());
        let f = self.format.clone();
        let mut n = 0;
        for (i, e) in info.entries.iter().enumerate() {
            if selected.get(i).copied().unwrap_or(false) {
                let idx = if info.is_playlist && self.settings.number_playlist { Some(i + 1) } else { None };
                let id = self.enqueue(e, f.clone(), idx);
                if info.is_playlist {
                    self.fetch_meta(id, e.url.clone(), e.thumbnail.clone());
                } else {
                    if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
                        j.thumb = thumb.clone();
                    }
                }
                n += 1;
            }
        }
        if n > 0 {
            self.show_toast(tf!("{} 件をキューに追加しました", n), cx);
            self.analysis = Analysis::Idle;
            self.url_input.update(cx, |_, _| {});
            self.pump(cx);
        }
    }

    // ---- キュー ----
    fn enqueue(&mut self, e: &Entry, format: Format, index: Option<usize>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let template = match index {
            Some(i) => format!("{i:02} - {}", self.settings.filename_template),
            None => self.settings.filename_template.clone(),
        };
        let spec = Spec { url: e.url.clone(), format: format.clone(), dir: self.settings.dir_for(format.kind).clone(), template };
        self.jobs.push(Job {
            id,
            title: if e.title.is_empty() { e.url.clone() } else { e.title.clone() },
            uploader: e.uploader.clone(),
            thumb: None,
            url: e.url.clone(),
            spec,
            format,
            status: Status::Queued,
            frac: 0.0,
            speed: 0.0,
            eta: None,
            path: None,
            size: 0,
            handle: Handle::default(),
            auto_retries: 0,
            want: Want::None,
        });
        id
    }

    /// 空きがあれば、待機中のものを始める
    pub fn pump(&mut self, cx: &mut Context<Self>) {
        let limit = self.settings.concurrency.clamp(1, 5) as usize;
        let mut active = self.jobs.iter().filter(|j| j.status.is_active()).count();
        let ids: Vec<u64> = self.jobs.iter().filter(|j| j.status == Status::Queued).map(|j| j.id).collect();
        for id in ids {
            if active >= limit {
                break;
            }
            self.start(id);
            active += 1;
        }
        cx.notify();
    }

    fn start(&mut self, id: u64) {
        let st = self.settings.clone();
        let tx = self.tx.clone();
        let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) else { return };
        j.status = Status::Downloading;
        j.want = Want::None;
        j.handle = Handle::default();
        let (spec, handle) = (j.spec.clone(), j.handle.clone());
        std::thread::spawn(move || {
            download::run(&spec, &st, &handle, |ev| {
                let _ = tx.send(UiMsg::Job(id, ev));
            });
        });
    }

    fn job_mut(&mut self, id: u64) -> Option<&mut Job> {
        self.jobs.iter_mut().find(|j| j.id == id)
    }

    pub fn pause(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(j) = self.job_mut(id) {
            if j.status.is_active() {
                j.want = Want::Pause;
                j.handle.stop();
            }
        }
        cx.notify();
    }
    pub fn resume(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(j) = self.job_mut(id) {
            if matches!(j.status, Status::Paused | Status::Failed(_) | Status::Cancelled) {
                j.status = Status::Queued;
            }
        }
        self.pump(cx);
    }
    pub fn cancel(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(j) = self.job_mut(id) {
            if j.status.is_active() {
                j.want = Want::Cancel;
                j.handle.stop();
            } else if !j.status.is_finished() {
                j.status = Status::Cancelled;
            }
        }
        self.pump(cx);
    }
    pub fn remove_job(&mut self, id: u64, cx: &mut Context<Self>) {
        self.jobs.retain(|j| j.id != id || j.status.is_active());
        cx.notify();
    }
    pub fn clear_finished(&mut self, cx: &mut Context<Self>) {
        self.jobs.retain(|j| !matches!(j.status, Status::Done));
        cx.notify();
    }

    fn drain(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut dirty = false;
        // 言語が変わったら、その言語のフォントを足す
        let lang = i18n::language();
        if lang != self.fonts_lang {
            crate::fonts::ensure(lang, cx);
            self.fonts_lang = lang;
            dirty = true;
        }
        while let Ok(m) = self.rx.try_recv() {
            dirty = true;
            self.handle(m, cx);
        }
        if let Some((_, t)) = &self.toast {
            if t.elapsed() > Duration::from_secs(3) {
                self.toast = None;
                dirty = true;
            }
        }
        let want_dark = match self.settings.theme_mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => Self::is_dark_system(window),
        };
        if want_dark != self.dark {
            self.recompute_theme(window, cx);
        }
        if dirty {
            cx.notify();
        }
    }

    fn handle(&mut self, m: UiMsg, cx: &mut Context<Self>) {
        match m {
            UiMsg::Probed { seq, result, thumb } => {
                if seq != self.probe_seq {
                    return;
                }
                self.analysis = match result {
                    Ok(info) if info.entries.is_empty() => Analysis::Error(tr_owned("動画が見つかりませんでした")),
                    Ok(info) => {
                        let n = info.entries.len();
                        Analysis::Ready { info, thumb, selected: vec![true; n] }
                    }
                    Err(e) => Analysis::Error(e),
                };
            }
            UiMsg::Job(id, ev) => self.job_event(id, ev, cx),
            UiMsg::JobMeta { id, title, thumb } => {
                if let Some(j) = self.job_mut(id) {
                    if let Some(t) = title.filter(|t| !t.is_empty() && j.title == j.url) {
                        j.title = t;
                    }
                    if thumb.is_some() {
                        j.thumb = thumb;
                    }
                }
            }
            UiMsg::Versions(r) => {
                self.engine.checking = false;
                match r {
                    Ok(v) => {
                        self.settings.last_update_check = history::now();
                        self.save();
                        self.engine.versions = Some(v);
                    }
                    Err(e) => self.engine.message = Some((e, true)),
                }
            }
            UiMsg::EngineProgress(p) => self.engine.progress = p,
            UiMsg::SetupProgress(name, frac) => self.engine.setup = Some(SetupState { name, frac, error: None }),
            UiMsg::SetupDone(r) => match r {
                Ok(()) => {
                    self.engine.setup = None;
                    self.read_versions();
                }
                Err(e) => {
                    let name = self.engine.setup.as_ref().map(|s| s.name).unwrap_or("");
                    self.engine.setup = Some(SetupState { name, frac: 0.0, error: Some(e) });
                }
            },
            UiMsg::EngineDone(name, r) => {
                self.engine.updating = None;
                self.engine.message = Some(match r {
                    Ok(v) => (tf!("{} を更新しました ({})", name, v), false),
                    Err(e) => (tf!("{} の更新に失敗しました: {}", name, e), true),
                });
                self.read_versions();
                self.pump(cx);
            }
        }
    }

    fn job_event(&mut self, id: u64, ev: Event, cx: &mut Context<Self>) {
        let mut finished: Option<(String, bool)> = None;
        let mut hist: Option<HistoryItem> = None;
        let mut retry = false;
        if let Some(j) = self.job_mut(id) {
            match ev {
                Event::Title(t) => {
                    if !t.is_empty() {
                        j.title = t;
                    }
                }
                Event::Progress { frac, speed, eta, .. } => {
                    if j.status != Status::Converting {
                        j.frac = frac;
                        j.speed = speed;
                        j.eta = eta;
                    }
                }
                Event::Converting => j.status = Status::Converting,
                Event::Done(path) => {
                    j.status = Status::Done;
                    j.frac = 1.0;
                    j.size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                    j.path = Some(path.clone());
                    hist = Some(HistoryItem { title: j.title.clone(), url: j.url.clone(), format: j.format.label(), path, size: j.size, ts: history::now() });
                    finished = Some((j.title.clone(), true));
                }
                Event::Failed(e) if e.contains("403") && j.auto_retries < 2 => {
                    // 403 は一時的なことが多いので、自動でもう一度試す
                    j.auto_retries += 1;
                    j.status = Status::Queued;
                    j.frac = 0.0;
                    retry = true;
                }
                Event::Failed(e) => {
                    j.status = Status::Failed(e);
                    finished = Some((j.title.clone(), false));
                }
                Event::Stopped => {
                    j.speed = 0.0;
                    j.status = if j.want == Want::Pause { Status::Paused } else { Status::Cancelled };
                }
            }
        }
        if retry {
            self.pump(cx);
            return;
        }
        if let Some(h) = hist {
            self.history.insert(0, h);
            history::save(&self.history);
        }
        if finished.is_some() {
            self.pump(cx);
        } else if self.jobs.iter().any(|j| j.id == id && matches!(j.status, Status::Paused | Status::Cancelled)) {
            self.pump(cx);
        }
    }

    // ---- 履歴 ----
    pub fn remove_history(&mut self, ts: u64, path: &PathBuf) {
        self.history.retain(|h| !(h.ts == ts && &h.path == path));
        history::save(&self.history);
    }
    pub fn redownload(&mut self, h: &HistoryItem, cx: &mut Context<Self>) {
        let e = Entry { url: h.url.clone(), title: h.title.clone(), ..Default::default() };
        self.enqueue(&e, self.format.clone(), None);
        self.set_page(Page::Download, cx);
        self.pump(cx);
    }

    // ---- エンジン ----
    pub fn read_versions(&mut self) {
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let v = Versions { ytdlp_current: m3_engine::update::ytdlp_version(), ffmpeg_current: m3_engine::update::ffmpeg_version(), deno_current: m3_engine::update::deno_version(), ..Default::default() };
            let _ = tx.send(UiMsg::Versions(Ok(v)));
        });
    }
    pub fn check_updates(&mut self) {
        if self.engine.checking {
            return;
        }
        self.engine.checking = true;
        self.engine.message = None;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(UiMsg::Versions(m3_engine::update::check()));
        });
    }
    pub fn update_engine(&mut self, which: &'static str, cx: &mut Context<Self>) {
        if self.engine.updating.is_some() {
            return;
        }
        if self.jobs.iter().any(|j| j.status.is_active()) {
            self.engine.message = Some((tr_owned("ダウンロード中は更新できません"), true));
            cx.notify();
            return;
        }
        self.engine.updating = Some(which);
        self.engine.progress = 0.0;
        self.engine.message = None;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let t2 = tx.clone();
            let prog = move |p: f32| {
                let _ = t2.send(UiMsg::EngineProgress(p));
            };
            let r = match which {
                "yt-dlp" => m3_engine::update::update_ytdlp(prog),
                "ffmpeg" => m3_engine::update::update_ffmpeg(prog),
                _ => m3_engine::update::update_deno(prog),
            };
            let _ = tx.send(UiMsg::EngineDone(which, r));
        });
        cx.notify();
    }

    pub fn active_summary(&self) -> (usize, f64) {
        let a: Vec<&Job> = self.jobs.iter().filter(|j| j.status.is_active()).collect();
        (a.len(), a.iter().map(|j| j.speed).sum())
    }
}

pub fn open_folder(path: &std::path::Path) {
    let mut c = std::process::Command::new("explorer");
    if path.is_file() {
        c.arg(format!("/select,{}", path.display()));
    } else if let Some(dir) = if path.is_dir() { Some(path) } else { path.parent() } {
        c.arg(dir);
    }
    let _ = c.spawn();
}
pub fn open_file(path: &std::path::Path) {
    // explorer に渡すと、既定のアプリで開く (cmd を使うと、コンソールの窓が出てしまう)
    let _ = std::process::Command::new("explorer").arg(path).spawn();
}

impl AppView {
    /// 足りないエンジン (yt-dlp / ffmpeg / Deno) を取得する (初回起動時・再試行)
    pub fn start_setup(&mut self) {
        let first = m3_engine::update::missing().first().copied().unwrap_or("");
        self.engine.setup = Some(SetupState { name: first, frac: 0.0, error: None });
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let t2 = tx.clone();
            let r = m3_engine::update::install_missing(move |name, p| {
                let _ = t2.send(UiMsg::SetupProgress(name, p));
            });
            let _ = tx.send(UiMsg::SetupDone(r));
        });
    }
}

impl AppView {
    /// キューに入れた項目のサムネイル (とタイトル) を、背景で取ってくる
    fn fetch_meta(&self, id: u64, url: String, thumb_url: Option<String>) {
        let (tx, st) = (self.tx.clone(), self.settings.clone());
        std::thread::spawn(move || {
            let (mut title, mut thumb_url) = (None, thumb_url);
            if thumb_url.is_none() {
                if let Ok(info) = m3_engine::probe::probe(&url, &st) {
                    if let Some(e) = info.entries.first() {
                        title = Some(e.title.clone());
                        thumb_url = e.thumbnail.clone();
                    }
                }
            }
            let thumb = thumb_url.and_then(|t| m3_engine::probe::fetch_thumb(&t));
            let _ = tx.send(UiMsg::JobMeta { id, title, thumb });
        });
    }
}
