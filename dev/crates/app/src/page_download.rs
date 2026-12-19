//! ダウンロード画面: URL 入力、形式の選択、解析結果、キュー。
use crate::state::*;
use crate::widgets::*;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::*;
use m3_core::i18n::tr;
use m3_core::model::*;
use m3_core::tf;
use std::path::PathBuf;

pub fn card(pal: Pal) -> Div {
    div().flex().flex_col().gap_3().p_4().rounded_xl().bg(pal.surface.opacity(0.92)).border_1().border_color(pal.border)
}

/// サムネイルの枠 (なければアイコン)
pub fn thumb_tile(path: Option<PathBuf>, w: f32, h: f32, pal: Pal) -> Div {
    let base = div().w(px(w)).h(px(h)).flex_none().rounded_lg().overflow_hidden().bg(pal.accent.opacity(0.10)).flex().items_center().justify_center();
    match path {
        Some(p) => base.child(img(p).size_full().object_fit(ObjectFit::Cover)),
        None => base.child(icon("clapperboard", 22.0, pal.accent)),
    }
}

fn checkbox(id: impl Into<ElementId>, on: bool, pal: Pal) -> Stateful<Div> {
    let b = div().id(id).size(px(20.0)).flex_none().rounded_md().flex().items_center().justify_center().cursor_pointer();
    if on {
        b.bg(pal.accent).child(icon("check", 14.0, pal.accent_fg))
    } else {
        b.border_1().border_color(pal.border).hover(move |s| s.border_color(pal.accent))
    }
}

impl AppView {
    pub fn download_page(&mut self, pal: Pal, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let _ = window;
        let url_row = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h(px(44.0))
                    .px_4()
                    .flex()
                    .items_center()
                    .gap_3()
                    .rounded_xl()
                    .bg(pal.surface)
                    .border_1()
                    .border_color(pal.border)
                    .child(icon("link", 18.0, pal.muted))
                    .child(div().flex_1().child(Input::new(&self.url_input).appearance(false).bordered(false).cleanable(true))),
            )
            .child(icon_text_button("paste", "clipboard-paste", tr("貼り付け"), false, pal).h(px(44.0)).on_click(cx.listener(|this, _, window, cx| this.paste(window, cx))))
            .child(icon_text_button("analyze", "search", tr("解析"), true, pal).h(px(44.0)).on_click(cx.listener(|this, _, window, cx| this.analyze(window, cx))));

        let content = div()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .child(url_row)
            .child(self.format_panel(pal, cx))
            .child(self.analysis_card(pal, cx))
            .child(self.queue_section(pal, cx));
        // 立ち絵は、キューの右下に大きく、背景に溶け込むように薄く置く
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(img(asset_path("chibi_n.png")).absolute().right(px(-10.0)).bottom(px(-20.0)).size(px(340.0)).opacity(if self.dark { 0.24 } else { 0.34 }).object_fit(ObjectFit::Contain))
            .child(div().id("dl-scroll").flex_1().min_h_0().overflow_y_scroll().child(content))
            .into_any_element()
    }

    pub fn format_panel(&self, pal: Pal, cx: &mut Context<Self>) -> Div {
        let f = self.format.clone();
        let mut kind_row = div().flex().items_center().gap_2();
        for (i, (k, ic, label)) in [(Kind::Video, "video", "動画"), (Kind::Audio, "music", "音声")].into_iter().enumerate() {
            let on = f.kind == k;
            let color = if on { pal.accent } else { pal.muted };
            kind_row = kind_row.child(
                div()
                    .id(("kind", i))
                    .h(px(34.0))
                    .px_4()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded_lg()
                    .cursor_pointer()
                    .text_color(color)
                    .border_1()
                    .border_color(if on { pal.accent } else { pal.border })
                    .when(on, |s| s.bg(pal.accent.opacity(0.14)).font_weight(FontWeight::SEMIBOLD))
                    .child(icon(ic, 16.0, color))
                    .child(tr(label))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.pick_kind(k);
                        cx.notify();
                    })),
            );
        }
        let containers: &[&str] = if f.kind == Kind::Video { VIDEO_CONTAINERS } else { AUDIO_CONTAINERS };
        let mut cont_row = div().flex().flex_wrap().items_center().gap_2().child(div().w(px(56.0)).text_color(pal.muted).child(tr("形式")));
        for (i, c) in containers.iter().enumerate() {
            let c = c.to_string();
            let on = f.container == c;
            let (fc, kind) = (f.clone(), f.kind);
            let cc = c.clone();
            cont_row = cont_row.child(chip(("cont", i), c.to_uppercase(), on, pal).on_click(cx.listener(move |this, _, _, cx| {
                let mut n = fc.clone();
                n.container = cc.clone();
                n.kind = kind;
                this.set_format(n);
                cx.notify();
            })));
        }
        // 画質・音質: ドロップダウン。解析した動画なら、その動画で選べる画質だけを出す
        let mut q_row = div().flex().flex_wrap().items_center().gap_3();
        match f.kind {
            Kind::Video => {
                let known: Option<Vec<u32>> = match &self.analysis {
                    Analysis::Ready { info, .. } if !info.is_playlist && !info.heights.is_empty() => Some(info.heights.clone()),
                    _ => None,
                };
                let mut hs: Vec<u32> = vec![0];
                match &known {
                    Some(k) => hs.extend(k.iter().copied()),
                    None => hs.extend(HEIGHTS.iter().copied().filter(|h| *h != 0)),
                }
                let best = known.as_ref().and_then(|k| k.first().copied());
                let label_of = |h: u32| {
                    if h == 0 {
                        match best {
                            Some(b) => format!("{} ({}p)", tr("最高"), b),
                            None => tr("最高").to_string(),
                        }
                    } else {
                        format!("{h}p")
                    }
                };
                let items: Vec<(String, bool, Format)> = hs.iter().map(|&h| (label_of(h), f.height == h, Format { height: h, ..f.clone() })).collect();
                q_row = q_row.child(div().w(px(56.0)).text_color(pal.muted).child(tr("画質"))).child(self.dropdown("dd-q", DropMenu::Quality, label_of(f.height), fmt_items(items), pal, cx));
                if let Some(b) = best {
                    q_row = q_row.child(div().text_xs().text_color(pal.muted).child(tf!("この動画の最大は {}p です", b)));
                }
            }
            Kind::Audio if f.container == "mp3" => {
                let label_of = |a: u32| if a == 0 { tr("最高").to_string() } else { format!("{a} kbps") };
                let items: Vec<(String, bool, Format)> = ABRS.iter().map(|&a| (label_of(a), f.abr == a, Format { abr: a, ..f.clone() })).collect();
                q_row = q_row.child(div().w(px(56.0)).text_color(pal.muted).child(tr("音質"))).child(self.dropdown("dd-q", DropMenu::Quality, label_of(f.abr), fmt_items(items), pal, cx));
            }
            Kind::Audio => {
                q_row = q_row.child(div().w(px(56.0)).text_color(pal.muted).child(tr("音質"))).child(div().text_color(pal.muted).child(tr("元の音質のまま変換します")));
            }
        }
        card(pal).gap_3().child(kind_row).child(cont_row).child(q_row)
    }

    /// ドロップダウン (自前)。開いた一覧は deferred で、後ろの部品より前に描く。
    pub fn dropdown(&self, id: &'static str, menu: DropMenu, current: String, items: Vec<DdItem>, pal: Pal, cx: &mut Context<Self>) -> Div {
        let open = self.menu == Some(menu);
        let btn = div()
            .id(id)
            .h(px(34.0))
            .min_w(px(240.0))
            .px_3()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .rounded_lg()
            .border_1()
            .border_color(if open { pal.accent } else { pal.border })
            .bg(pal.surface)
            .cursor_pointer()
            .hover(move |s| s.border_color(pal.accent))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(current))
            .child(icon(if open { "chevron-up" } else { "chevron-down" }, 16.0, pal.muted))
            .on_click(cx.listener(move |this, _, _, cx| {
                // 一覧の外をクリックして閉じた直後の同じクリックでは、開き直さない
                if this.menu_closed.elapsed() > std::time::Duration::from_millis(200) {
                    this.menu = if open { None } else { Some(menu) };
                }
                cx.notify();
            }));
        let mut list = div()
            .id("dd-list")
            .absolute()
            .top(px(38.0))
            .left_0()
            .min_w(px(200.0))
            .max_h(px(320.0))
            .overflow_y_scroll()
            .p_1()
            .flex()
            .flex_col()
            .rounded_xl()
            .bg(pal.surface)
            .border_1()
            .border_color(pal.border)
            .shadow_lg()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.menu = None;
                this.menu_closed = std::time::Instant::now();
                cx.notify();
            }));
        for (i, (label, selected, act)) in items.into_iter().enumerate() {
            list = list.child(
                div()
                    .id(("dd-item", i))
                    .h(px(34.0))
                    .px_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .rounded_lg()
                    .cursor_pointer()
                    .when(selected, |s| s.bg(pal.accent.opacity(0.14)).text_color(pal.accent).font_weight(FontWeight::SEMIBOLD))
                    .hover(move |s| s.bg(pal.accent.opacity(0.10)))
                    .child(label)
                    .when(selected, |s| s.child(icon("check", 14.0, pal.accent)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        act(this);
                        this.menu = None;
                        cx.notify();
                    })),
            );
        }
        div().relative().self_start().child(btn).when(open, |s| s.child(deferred(list).with_priority(1)))
    }

    fn analysis_card(&mut self, pal: Pal, cx: &mut Context<Self>) -> AnyElement {
        match &self.analysis {
            Analysis::Idle => div().into_any_element(),
            Analysis::Loading => card(pal).flex_row().items_center().gap_3().child(spinner(18.0, pal.accent)).child(div().text_color(pal.muted).child(tr("解析しています…"))).into_any_element(),
            Analysis::Error(e) => card(pal)
                .flex_row()
                .items_start()
                .gap_3()
                .border_color(pal.err.opacity(0.6))
                .child(icon("circle-alert", 18.0, pal.err))
                .child(div().flex_1().min_w_0().text_color(pal.err).child(e.clone()))
                .child(icon_button("err-close", "x", 14.0, pal.muted, pal.border).on_click(cx.listener(|this, _, _, cx| {
                    this.analysis = Analysis::Idle;
                    cx.notify();
                })))
                .into_any_element(),
            Analysis::Ready { info, thumb, selected } => {
                let n_sel = selected.iter().filter(|s| **s).count();
                let mut head = div().flex().items_center().gap_4();
                if info.is_playlist {
                    head = head
                        .child(div().size(px(56.0)).flex_none().rounded_lg().bg(pal.accent.opacity(0.10)).flex().items_center().justify_center().child(icon("list-video", 26.0, pal.accent)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(div().font_weight(FontWeight::BOLD).truncate().child(info.title.clone()))
                                .child(div().text_color(pal.muted).truncate().child(format!("{} · {}", info.uploader, tf!("{} 本", info.entries.len())))),
                        );
                } else {
                    let e = &info.entries[0];
                    head = head.child(thumb_tile(thumb.clone(), 128.0, 72.0, pal)).child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().font_weight(FontWeight::BOLD).line_clamp(2).child(e.title.clone()))
                            .child(div().text_color(pal.muted).truncate().child(format!("{}{}", e.uploader, e.duration.map(|d| format!(" · {}", format_duration(d))).unwrap_or_default()))),
                    );
                }
                let mut list = div().flex().flex_col();
                if info.is_playlist {
                    for (i, e) in info.entries.iter().enumerate() {
                        let on = selected.get(i).copied().unwrap_or(false);
                        list = list.child(
                            div()
                                .id(("pl", i))
                                .h(px(36.0))
                                .px_2()
                                .flex()
                                .items_center()
                                .gap_3()
                                .rounded_md()
                                .cursor_pointer()
                                .hover(move |s| s.bg(pal.accent.opacity(0.08)))
                                .child(checkbox(("plc", i), on, pal))
                                .child(div().w(px(28.0)).text_color(pal.muted).text_xs().child((i + 1).to_string()))
                                .child(div().flex_1().min_w_0().truncate().child(e.title.clone()))
                                .child(div().text_color(pal.muted).text_xs().child(e.duration.map(format_duration).unwrap_or_default()))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_entry(i);
                                    cx.notify();
                                })),
                        );
                    }
                }
                let is_pl = info.is_playlist;
                let f_label = self.format.label();
                card(pal)
                    .child(head)
                    .when(is_pl, |s| {
                        s.child(div().id("pl-scroll").max_h(px(280.0)).overflow_y_scroll().child(list)).child(
                            div()
                                .flex()
                                .gap_2()
                                .child(text_button("sel-all", tr("すべて選択"), false, pal).on_click(cx.listener(|this, _, _, cx| {
                                    this.select_all(true);
                                    cx.notify();
                                })))
                                .child(text_button("sel-none", tr("選択を解除"), false, pal).on_click(cx.listener(|this, _, _, cx| {
                                    this.select_all(false);
                                    cx.notify();
                                }))),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(div().flex_1().text_color(pal.muted).child(format!("{} · {}", f_label, tf!("{} 件を選択中", n_sel))))
                            .child(icon_text_button("close-res", "x", tr("閉じる"), false, pal).on_click(cx.listener(|this, _, _, cx| {
                                this.analysis = Analysis::Idle;
                                cx.notify();
                            })))
                            .child(icon_text_button("add-q", "download", tr("ダウンロード"), true, pal).on_click(cx.listener(|this, _, _, cx| this.add_selected(cx)))),
                    )
                    .into_any_element()
            }
        }
    }

    fn queue_section(&mut self, pal: Pal, cx: &mut Context<Self>) -> AnyElement {
        let has_done = self.jobs.iter().any(|j| j.status == Status::Done);
        let head = div()
            .flex()
            .items_center()
            .gap_3()
            .child(div().font_weight(FontWeight::BOLD).text_base().child(tf!("キュー ({})", self.jobs.len())))
            .child(div().flex_1())
            .when(has_done, |s| s.child(text_button("clear-done", tr("完了を消去"), false, pal).on_click(cx.listener(|this, _, _, cx| this.clear_finished(cx)))));
        if self.jobs.is_empty() {
            return div()
                .flex()
                .flex_col()
                .gap_3()
                .child(head)
                .child(
                    div()
                        .py_8()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .text_color(pal.muted)
                        .child(icon("download", 28.0, pal.border))
                        .child(tr("URL を貼り付けて、動画や音声を保存しましょう"))
                        .child(div().text_xs().child(tr("複数の URL は、空白や改行で区切って一括で追加できます"))),
                )
                .into_any_element();
        }
        let mut rows = div().flex().flex_col().gap_2();
        let ids: Vec<u64> = self.jobs.iter().map(|j| j.id).collect();
        for id in ids {
            rows = rows.child(self.job_row(id, pal, cx));
        }
        div().flex().flex_col().gap_3().child(head).child(rows).into_any_element()
    }

    fn job_row(&self, id: u64, pal: Pal, cx: &mut Context<Self>) -> Div {
        let j = self.jobs.iter().find(|j| j.id == id).unwrap();
        let (line, color) = match &j.status {
            Status::Queued => (tr("待機中").to_string(), pal.muted),
            Status::Downloading => {
                let mut s = format!("{:.0}%", j.frac * 100.0);
                if j.speed > 0.0 {
                    s += &format!(" · {}/s", format_bytes(j.speed));
                }
                if let Some(e) = j.eta {
                    s += &format!(" · {}", tf!("残り {}", format_duration(e)));
                }
                (s, pal.accent)
            }
            Status::Converting => (tr("変換中…").to_string(), pal.accent2),
            Status::Paused => (format!("{} · {:.0}%", tr("一時停止"), j.frac * 100.0), pal.muted),
            Status::Done => (format!("{} · {}", tr("完了"), format_bytes(j.size as f64)), pal.ok),
            Status::Failed(e) => (format!("{}: {}", tr("失敗"), e), pal.err),
            Status::Cancelled => (tr("キャンセルしました").to_string(), pal.muted),
        };
        let bar_color = match j.status {
            Status::Converting => pal.accent2,
            Status::Done => pal.ok,
            _ => pal.accent,
        };
        let show_bar = matches!(j.status, Status::Downloading | Status::Converting | Status::Paused);
        let hover = pal.accent.opacity(0.12);
        let mut btns = div().flex().items_center().gap_1().flex_none();
        let b = |name: &'static str, ic: &str, color| icon_button((name, id as usize), ic, 16.0, color, hover);
        match &j.status {
            Status::Downloading | Status::Converting => {
                btns = btns.child(b("pause", "pause", pal.text).on_click(cx.listener(move |this, _, _, cx| this.pause(id, cx))));
                btns = btns.child(b("cancel", "x", pal.muted).on_click(cx.listener(move |this, _, _, cx| this.cancel(id, cx))));
            }
            Status::Queued => btns = btns.child(b("cancel", "x", pal.muted).on_click(cx.listener(move |this, _, _, cx| this.cancel(id, cx)))),
            Status::Paused => {
                btns = btns.child(b("resume", "play", pal.accent).on_click(cx.listener(move |this, _, _, cx| this.resume(id, cx))));
                btns = btns.child(b("cancel", "x", pal.muted).on_click(cx.listener(move |this, _, _, cx| this.cancel(id, cx))));
            }
            Status::Done => {
                let p = j.path.clone().unwrap_or_default();
                let p2 = p.clone();
                btns = btns.child(b("openf", "play", pal.accent).on_click(move |_, _, _| open_file(&p)));
                btns = btns.child(b("folder", "folder-open", pal.text).on_click(move |_, _, _| open_folder(&p2)));
                btns = btns.child(b("rm", "x", pal.muted).on_click(cx.listener(move |this, _, _, cx| this.remove_job(id, cx))));
            }
            Status::Failed(_) | Status::Cancelled => {
                btns = btns.child(b("retry", "rotate-cw", pal.accent).on_click(cx.listener(move |this, _, _, cx| this.resume(id, cx))));
                btns = btns.child(b("rm", "x", pal.muted).on_click(cx.listener(move |this, _, _, cx| this.remove_job(id, cx))));
            }
        }
        div()
            .flex()
            .items_center()
            .gap_3()
            .p_3()
            .rounded_xl()
            .bg(pal.surface.opacity(0.92))
            .border_1()
            .border_color(pal.border)
            .child(thumb_tile(j.thumb.clone(), 96.0, 54.0, pal))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().font_weight(FontWeight::SEMIBOLD).truncate().child(j.title.clone()))
                    .child(div().flex().gap_2().text_xs().child(div().flex_none().text_color(pal.muted).child(j.format.label())).child(div().flex_1().min_w_0().truncate().text_color(color).child(line)))
                    .when(show_bar, |s| s.child(progress_bar(j.frac, bar_color, pal.border))),
            )
            .child(btns)
    }
}

/// ドロップダウンの 1 項目: (表示, 選択中か, 選んだときの処理)
pub type DdItem = (String, bool, std::rc::Rc<dyn Fn(&mut AppView)>);

fn fmt_items(items: Vec<(String, bool, Format)>) -> Vec<DdItem> {
    items.into_iter().map(|(l, s, f)| (l, s, std::rc::Rc::new(move |t: &mut AppView| t.set_format(f.clone())) as std::rc::Rc<dyn Fn(&mut AppView)>)).collect()
}
