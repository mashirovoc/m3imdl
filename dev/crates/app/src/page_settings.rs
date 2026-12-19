//! 設定画面 (kawaiiplayer2 に合わせて、タブ + セクション + ドロップダウン)。
use crate::page_download::DdItem;
use crate::state::*;
use crate::widgets::*;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::*;
use m3_core::i18n::{self, tr};
use m3_core::model::Kind;
use m3_core::settings::{Settings, ThemeMode};
use m3_core::tf;
use std::rc::Rc;

impl AppView {
    fn section(&self, title: &'static str, pal: Pal) -> Div {
        div().flex().flex_col().gap_3().p_4().rounded_xl().bg(pal.surface).border_1().border_color(pal.border).child(div().font_weight(FontWeight::BOLD).text_base().child(tr(title)))
    }

    fn row(&self, label: &'static str, pal: Pal) -> Div {
        div().flex().items_center().gap_3().min_h(px(36.0)).child(div().w(px(200.0)).flex_none().text_color(pal.muted).child(tr(label)))
    }

    fn input_box(&self, input: &Entity<gpui_kit::component::input::InputState>, pal: Pal) -> Div {
        div().flex_1().min_w_0().pl_1().pr_2().min_h(px(36.0)).flex().items_center().rounded_lg().border_1().border_color(pal.border).bg(pal.bg).child(Input::new(input).appearance(false).bordered(false))
    }

    /// スイッチ + ラベル
    fn toggle_row(&self, id: &'static str, label: &'static str, on: bool, pal: Pal, cx: &mut Context<Self>, set: fn(&mut Settings, bool)) -> Div {
        div().flex().items_center().gap_3().min_h(px(34.0)).child(switch_toggle(id, on, pal).on_click(cx.listener(move |this, _, _, cx| {
            set(&mut this.settings, !on);
            this.save();
            cx.notify();
        }))).child(tr(label))
    }

    /// 設定の値を選ぶドロップダウンの項目を作る
    fn opts<T: PartialEq + Clone + 'static>(items: Vec<(String, T)>, cur: &T, set: fn(&mut Settings, T)) -> (String, Vec<DdItem>) {
        let label = items.iter().find(|(_, v)| v == cur).map(|(l, _)| l.clone()).unwrap_or_default();
        let list = items
            .into_iter()
            .map(|(l, v)| {
                let on = &v == cur;
                (l, on, Rc::new(move |t: &mut AppView| {
                    set(&mut t.settings, v.clone());
                    t.save();
                }) as Rc<dyn Fn(&mut AppView)>)
            })
            .collect();
        (label, list)
    }

    fn select_row<T: PartialEq + Clone + 'static>(&self, id: &'static str, menu: DropMenu, label: &'static str, items: Vec<(String, T)>, cur: T, pal: Pal, cx: &mut Context<Self>, set: fn(&mut Settings, T)) -> Div {
        let (cur_label, list) = Self::opts(items, &cur, set);
        self.row(label, pal).child(self.dropdown(id, menu, cur_label, list, pal, cx))
    }

    fn dir_row(&self, id: &'static str, label: &'static str, kind: Kind, pal: Pal, cx: &mut Context<Self>) -> Div {
        let path = self.settings.dir_for(kind).display().to_string();
        self.row(label, pal)
            .child(div().flex_1().min_w_0().truncate().px_3().py_2().rounded_lg().border_1().border_color(pal.border).bg(pal.bg).child(path))
            .child(icon_text_button(id, "folder-open", tr("選択"), false, pal).on_click(cx.listener(move |_, _, _, cx| {
                let rx = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: None });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = rx.await {
                        if let Some(p) = paths.into_iter().next() {
                            let _ = this.update(cx, |this, cx| {
                                match kind {
                                    Kind::Video => this.settings.video_dir = p,
                                    Kind::Audio => this.settings.audio_dir = p,
                                }
                                this.save();
                                cx.notify();
                            });
                        }
                    }
                })
                .detach();
            })))
    }

    fn tab_btn(&self, id: &'static str, label: &'static str, t: SettingsTab, pal: Pal, cx: &mut Context<Self>) -> Stateful<Div> {
        let on = self.settings_tab == t;
        div()
            .id(id)
            .px_4()
            .h(px(38.0))
            .flex()
            .items_center()
            .cursor_pointer()
            .border_b_2()
            .border_color(if on { pal.accent } else { gpui_kit::transparent_black() })
            .text_color(if on { pal.accent } else { pal.text })
            .when(on, |s| s.font_weight(FontWeight::SEMIBOLD))
            .hover(move |s| s.text_color(pal.accent))
            .child(tr(label))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.settings_tab = t;
                this.menu = None;
                cx.notify();
            }))
    }

    pub fn settings_page(&mut self, pal: Pal, cx: &mut Context<Self>) -> AnyElement {
        let s = self.settings.clone();

        let tabs = div()
            .flex()
            .border_b_1()
            .border_color(pal.border)
            .child(self.tab_btn("st-dl", "ダウンロード", SettingsTab::Download, pal, cx))
            .child(self.tab_btn("st-meta", "メタデータ", SettingsTab::Meta, pal, cx))
            .child(self.tab_btn("st-look", "表示", SettingsTab::Look, pal, cx))
            .child(self.tab_btn("st-eng", "エンジン", SettingsTab::Engine, pal, cx));

        let body = match self.settings_tab {
            SettingsTab::Download => {
                let save = self
                    .section("保存先", pal)
                    .child(self.dir_row("dir-v", "動画の保存先", Kind::Video, pal, cx))
                    .child(self.dir_row("dir-a", "音声の保存先", Kind::Audio, pal, cx))
                    .child(self.row("ファイル名テンプレート", pal).child(self.input_box(&self.inputs.template, pal)))
                    .child(self.toggle_row("num-pl", "プレイリストに番号を付ける", s.number_playlist, pal, cx, |s, v| s.number_playlist = v));
                let dl = self
                    .section("ダウンロード", pal)
                    .child(self.select_row("dd-conc", DropMenu::Concurrency, "同時ダウンロード数", (1u32..=5).map(|n| (n.to_string(), n)).collect(), s.concurrency, pal, cx, |s, v| s.concurrency = v))
                    .child(self.select_row("dd-retry", DropMenu::Retries, "リトライ回数", [0u32, 3, 10, 20, 50].iter().map(|n| (n.to_string(), *n)).collect(), s.retries, pal, cx, |s, v| s.retries = v))
                    .child(self.row("速度制限", pal).child(self.input_box(&self.inputs.rate, pal)))
                    .child(self.row("プロキシ", pal).child(self.input_box(&self.inputs.proxy, pal)));
                let browsers: Vec<(String, String)> = vec![(tr("なし").to_string(), String::new()), ("Chrome".into(), "chrome".into()), ("Edge".into(), "edge".into()), ("Firefox".into(), "firefox".into())];
                let cookie = self
                    .section("Cookie (年齢制限・メンバー限定用)", pal)
                    .child(self.select_row("dd-ck", DropMenu::Browser, "ブラウザから取得", browsers, s.cookies_browser.clone(), pal, cx, |s, v| s.cookies_browser = v))
                    .child(self.row("cookies.txt", pal).child(self.input_box(&self.inputs.cookies_file, pal)));
                div().flex().flex_col().gap_4().child(save).child(dl).child(cookie)
            }
            SettingsTab::Meta => {
                let meta = self
                    .section("メタデータ・字幕", pal)
                    .child(self.toggle_row("emb-th", "サムネイルを埋め込む", s.embed_thumbnail, pal, cx, |s, v| s.embed_thumbnail = v))
                    .child(self.toggle_row("emb-md", "タグ (メタデータ) を埋め込む", s.embed_metadata, pal, cx, |s, v| s.embed_metadata = v))
                    .child(self.toggle_row("desc", "説明文を別ファイルに保存", s.write_description, pal, cx, |s, v| s.write_description = v));
                let subs = self
                    .section("字幕", pal)
                    .child(self.toggle_row("subs", "字幕を埋め込む (動画)", s.subtitles, pal, cx, |s, v| s.subtitles = v))
                    .child(self.row("字幕の言語", pal).child(self.input_box(&self.inputs.sub_langs, pal)));
                div().flex().flex_col().gap_4().child(meta).child(subs)
            }
            SettingsTab::Look => {
                let mut langs = vec![(tr("自動").to_string(), "auto".to_string())];
                langs.extend(i18n::LANGS.iter().map(|l| (l.name().to_string(), l.code().to_string())));
                let (ll, litems) = {
                    let cur = s.language.clone();
                    let label = langs.iter().find(|(_, v)| *v == cur).map(|(l, _)| l.clone()).unwrap_or_default();
                    let items: Vec<DdItem> = langs
                        .into_iter()
                        .map(|(l, v)| {
                            let on = v == cur;
                            (l, on, Rc::new(move |t: &mut AppView| {
                                t.settings.language = v.clone();
                                t.save();
                                i18n::set_language(i18n::resolve(&v));
                            }) as Rc<dyn Fn(&mut AppView)>)
                        })
                        .collect();
                    (label, items)
                };
                let lang = self.section("言語", pal).child(self.dropdown("dd-lang", DropMenu::Language, ll, litems, pal, cx));
                let themes = vec![(tr("OSに合わせる").to_string(), ThemeMode::System), (tr("ライト").to_string(), ThemeMode::Light), (tr("ダーク").to_string(), ThemeMode::Dark)];
                let (tl, titems) = Self::opts(themes, &s.theme_mode, |s, v| s.theme_mode = v);
                let theme = self.section("テーマ", pal).child(self.dropdown("dd-theme", DropMenu::Theme, tl, titems, pal, cx));
                div().flex().flex_col().gap_4().child(lang).child(theme)
            }
            SettingsTab::Engine => {
                let eng = &self.engine;
                let v = eng.versions.clone().unwrap_or_default();
                let latest_y = if v.ytdlp_outdated() { v.ytdlp_latest.clone().map(|l| format!(" → {l}")).unwrap_or_default() } else { String::new() };
                let ver_line = |name: &str, cur: Option<String>, extra: String, outdated: bool| {
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().w(px(70.0)).font_weight(FontWeight::SEMIBOLD).child(name.to_string()))
                        .child(div().text_color(pal.muted).child(cur.unwrap_or_else(|| "-".into())))
                        .child(div().text_color(pal.accent).child(extra))
                        .when(outdated, |s| s.child(div().px_2().rounded_full().bg(pal.accent.opacity(0.16)).text_color(pal.accent).text_xs().child(tr("更新あり"))))
                };
                let busy = eng.updating.is_some();
                let engine = self
                    .section("エンジン (yt-dlp / ffmpeg / Deno)", pal)
                    .child(ver_line("yt-dlp", v.ytdlp_current.clone(), latest_y, v.ytdlp_outdated()))
                    .child(ver_line("ffmpeg", v.ffmpeg_current.clone(), String::new(), v.ffmpeg_outdated()))
                    .child(ver_line("Deno", v.deno_current.clone(), if v.deno_outdated() { v.deno_latest.clone().map(|l| format!(" → {l}")).unwrap_or_default() } else { String::new() }, v.deno_outdated()))
                    .when(eng.updating.is_some(), |s| s.child(div().flex().flex_col().gap_1().child(div().text_color(pal.muted).child(tf!("{} を更新しています… {}%", eng.updating.unwrap_or(""), (eng.progress * 100.0) as u32))).child(progress_bar(eng.progress, pal.accent, pal.border))))
                    .when_some(eng.message.clone(), |s, (m, err)| s.child(div().text_color(if err { pal.err } else { pal.ok }).child(m)))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(icon_text_button("chk-upd", "refresh-cw", if eng.checking { tr("確認中…") } else { tr("更新を確認") }, false, pal).on_click(cx.listener(|this, _, _, cx| {
                                this.check_updates();
                                cx.notify();
                            })))
                            .child(icon_text_button("upd-y", "download", tr("yt-dlp を更新"), v.ytdlp_outdated() && !busy, pal).on_click(cx.listener(|this, _, _, cx| this.update_engine("yt-dlp", cx))))
                            .child(icon_text_button("upd-f", "download", tr("ffmpeg を更新"), v.ffmpeg_outdated() && !busy, pal).on_click(cx.listener(|this, _, _, cx| this.update_engine("ffmpeg", cx))))
                            .child(icon_text_button("upd-d", "download", tr("Deno を更新"), v.deno_outdated() && !busy, pal).on_click(cx.listener(|this, _, _, cx| this.update_engine("deno", cx)))),
                    )
                    .child(self.toggle_row("auto-upd", "起動時に更新を確認する (1日1回)", s.auto_update_check, pal, cx, |s, v| s.auto_update_check = v))
                    .child(div().text_xs().text_color(pal.muted).child(tr("更新したファイルは %LOCALAPPDATA%\\m3imdl\\engine に保存され、同梱版より優先されます。")));
                let about = self.section("このアプリについて", pal).child(
                    div().flex().items_center().gap_4().child(img(asset_path("chibi_n.png")).size(px(96.0)).object_fit(ObjectFit::Contain)).child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().font_weight(FontWeight::BOLD).child(format!("{} {}", i18n::APP_NAME, env!("CARGO_PKG_VERSION"))))
                            .child(div().text_color(pal.muted).child(tr("yt-dlp (Unlicense) / FFmpeg (GPL) / LINE Seed (OFL) を使っています")))
                            .child(div().text_color(pal.muted).child(tr("著作権で保護されたコンテンツは、法令と各サービスの規約に従って利用してください"))),
                    ),
                );
                div().flex().flex_col().gap_4().child(engine).child(about)
            }
        };

        let content = div().flex().flex_col().gap_4().p_6().child(div().font_weight(FontWeight::BOLD).text_xl().child(tr("設定"))).child(tabs).child(body);
        div().id("set-scroll").flex_1().min_h_0().overflow_y_scroll().child(content).into_any_element()
    }
}
