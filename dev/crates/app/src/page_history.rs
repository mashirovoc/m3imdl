//! 履歴画面。
use crate::state::*;
use crate::widgets::*;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::*;
use m3_core::history::fmt_ts;
use m3_core::i18n::tr;
use m3_core::model::format_bytes;

impl AppView {
    pub fn history_page(&mut self, pal: Pal, cx: &mut Context<Self>) -> AnyElement {
        let q = self.search_input.read(cx).value().to_lowercase();
        let items: Vec<m3_core::history::HistoryItem> = self.history.iter().filter(|h| q.is_empty() || h.title.to_lowercase().contains(&q) || h.url.to_lowercase().contains(&q)).cloned().collect();
        let mut rows = div().flex().flex_col().gap_2();
        for (i, h) in items.iter().enumerate() {
            let exists = h.path.exists();
            let (p1, p2, p3, ts, h2) = (h.path.clone(), h.path.clone(), h.path.clone(), h.ts, h.clone());
            let hover = pal.accent.opacity(0.12);
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .p_3()
                    .rounded_xl()
                    .bg(pal.surface)
                    .border_1()
                    .border_color(pal.border)
                    .child(div().size(px(40.0)).flex_none().rounded_lg().bg(pal.accent.opacity(0.10)).flex().items_center().justify_center().child(icon(if h.format.starts_with("MP3") || ["M4A", "OPUS", "FLAC", "WAV"].iter().any(|x| h.format.starts_with(x)) { "music" } else { "video" }, 20.0, pal.accent)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().font_weight(FontWeight::SEMIBOLD).truncate().text_color(if exists { pal.text } else { pal.muted }).child(h.title.clone()))
                            .child(
                                div()
                                    .flex()
                                    .gap_3()
                                    .text_xs()
                                    .text_color(pal.muted)
                                    .child(h.format.clone())
                                    .child(format_bytes(h.size as f64))
                                    .child(fmt_ts(h.ts))
                                    .when(!exists, |s| s.child(div().text_color(pal.err).child(tr("ファイルが見つかりません")))),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .flex_none()
                            .when(exists, |s| s.child(icon_button(("h-open", i), "play", 16.0, pal.accent, hover).on_click(move |_, _, _| open_file(&p1))).child(icon_button(("h-dir", i), "folder-open", 16.0, pal.text, hover).on_click(move |_, _, _| open_folder(&p2))))
                            .child(icon_button(("h-re", i), "rotate-cw", 16.0, pal.text, hover).on_click(cx.listener(move |this, _, _, cx| this.redownload(&h2, cx))))
                            .child(icon_button(("h-rm", i), "trash", 16.0, pal.muted, hover).on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_history(ts, &p3);
                                cx.notify();
                            }))),
                    ),
            );
        }
        let empty = items.is_empty();
        let content = div()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .child(div().font_weight(FontWeight::BOLD).text_xl().child(tr("履歴")))
            .child(
                div()
                    .h(px(40.0))
                    .px_4()
                    .flex()
                    .items_center()
                    .gap_3()
                    .rounded_xl()
                    .bg(pal.surface)
                    .border_1()
                    .border_color(pal.border)
                    .child(icon("search", 16.0, pal.muted))
                    .child(div().flex_1().child(Input::new(&self.search_input).appearance(false).bordered(false).cleanable(true))),
            )
            .child(rows)
            .when(empty, |s| s.child(div().py_10().flex().flex_col().items_center().gap_3().text_color(pal.muted).child(img(asset_path("chibi_n.png")).size(px(140.0)).object_fit(ObjectFit::Contain)).child(tr("履歴はまだありません"))));
        div().id("hist-scroll").flex_1().min_h_0().overflow_y_scroll().child(content).into_any_element()
    }
}
