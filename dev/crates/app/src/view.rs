//! ルートビュー: サイドバー、ステータスバー、本文の切り替え。
use crate::state::*;
use crate::widgets::*;
use gpui_kit::prelude::*;
use gpui_kit::AnimationExt;
use gpui_kit::*;
use m3_core::i18n::tr;
use m3_core::tf;
use m3_core::model::format_bytes;

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = Pal::new(&self.palette);
        let page = match self.page {
            Page::Download => self.download_page(pal, window, cx),
            Page::History => self.history_page(pal, cx),
            Page::Settings => self.settings_page(pal, cx),
        };
        let body = div()
            .id("content")
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(page)
            // ページが切り替わるたびに、ふわっと下から現れる
            .with_animation(("page", self.page_epoch as usize), gpui_kit::Animation::new(std::time::Duration::from_millis(260)).with_easing(gpui_kit::ease_out_quint()), |el, d| el.opacity(0.15 + 0.85 * d).mt(px((1.0 - d) * 14.0)));

        div()
            .id("root")
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(pal.bg)
            .text_color(pal.text)
            .font_family(m3_core::i18n::language().font_family())
            .text_sm()
            .track_focus(&self.focus)
            .child(div().flex_1().min_h_0().flex().child(self.sidebar(pal, cx)).child(body))
            .child(self.status_bar(pal, cx))
            .when_some(self.toast.as_ref().map(|t| t.0.clone()), |this, msg| {
                this.child(div().absolute().bottom(px(52.0)).left_0().right_0().flex().justify_center().child(div().px_4().py_2().rounded_lg().bg(pal.text).text_color(pal.bg).shadow_md().max_w(px(640.0)).child(msg)))
            })
            .when(self.settings.terms_accepted && self.engine.setup.is_some(), |this| this.child(self.setup_overlay(pal, cx)))
            .when(!self.settings.terms_accepted, |this| this.child(self.terms_overlay(pal, cx)))
    }
}

impl AppView {
    fn nav_item(&self, id: &'static str, ic: &str, label: &'static str, page: Page, pal: Pal, cx: &mut Context<Self>) -> Stateful<Div> {
        let active = self.page == page;
        let color = if active { pal.accent } else { pal.text };
        div()
            .id(id)
            .flex()
            .items_center()
            .gap_3()
            .h(px(38.0))
            .px_3()
            .mx_3()
            .rounded_lg()
            .cursor_pointer()
            .text_color(color)
            .when(active, |s| s.bg(pal.accent.opacity(0.14)).font_weight(FontWeight::SEMIBOLD))
            .hover(move |s| s.bg(pal.accent.opacity(0.10)))
            .child(icon(ic, 18.0, color))
            .child(div().flex_1().truncate().child(tr(label)))
            .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
    }

    fn sidebar(&self, pal: Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let queued = self.jobs.iter().filter(|j| !j.status.is_finished()).count();
        div()
            .w(px(220.0))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .bg(pal.surface)
            .border_r_1()
            .border_color(pal.border)
            .child(
                div()
                    .h(px(68.0))
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_5()
                    .child(img(asset_path("icon.png")).size(px(34.0)).object_fit(ObjectFit::Contain))
                    .child(div().font_weight(FontWeight::BOLD).text_lg().child(m3_core::i18n::APP_NAME)),
            )
            .child(self.nav_item("nav-dl", "download", "ダウンロード", Page::Download, pal, cx).when(queued > 0, |s| {
                s.child(div().min_w(px(20.0)).h(px(20.0)).px_1p5().flex().items_center().justify_center().rounded_full().bg(pal.accent).text_color(pal.accent_fg).text_xs().child(queued.to_string()))
            }))
            .child(div().h(px(2.0)))
            .child(self.nav_item("nav-hist", "clock", "履歴", Page::History, pal, cx))
            .child(div().flex_1())
            .child(div().h(px(6.0)))
            .child(self.nav_item("nav-set", "settings", "設定", Page::Settings, pal, cx))
            .child(div().h(px(14.0)))
    }

    fn status_bar(&self, pal: Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let (n, speed) = self.active_summary();
        let ver = self.engine.versions.as_ref().and_then(|v| v.ytdlp_current.clone()).unwrap_or_else(|| "-".into());
        let outdated = self.engine.versions.as_ref().map(|v| v.ytdlp_outdated() || v.ffmpeg_outdated() || v.deno_outdated()).unwrap_or(false);
        div()
            .h(px(30.0))
            .flex_none()
            .flex()
            .items_center()
            .gap_4()
            .px_4()
            .bg(pal.surface)
            .border_t_1()
            .border_color(pal.border)
            .text_xs()
            .text_color(pal.muted)
            .child(
                div().flex().items_center().gap_1p5().child(icon("activity", 13.0, if n > 0 { pal.accent } else { pal.muted })).child(if n > 0 { tf!("実行中 {} 件 · {}/s", n, format_bytes(speed)) } else { tr("待機中").to_string() }),
            )
            .child(div().flex_1())
            .when(outdated, |s| {
                s.child(
                    div()
                        .id("upd-badge")
                        .cursor_pointer()
                        .text_color(pal.accent)
                        .child(tr("エンジンの更新があります"))
                        .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Settings, cx))),
                )
            })
            .child(format!("yt-dlp {ver}"))
    }

    fn terms_overlay(&self, pal: Pal, cx: &mut Context<Self>) -> impl IntoElement {
        div().absolute().size_full().bg(gpui_kit::hsla(0.0, 0.0, 0.0, 0.55)).flex().items_center().justify_center().child(
            div()
                .w(px(520.0))
                .p_6()
                .rounded_2xl()
                .bg(pal.surface)
                .border_1()
                .border_color(pal.border)
                .shadow_lg()
                .flex()
                .flex_col()
                .gap_4()
                .child(div().flex().items_center().gap_4().child(img(asset_path("chibi_n.png")).size(px(88.0)).object_fit(ObjectFit::Contain)).child(div().font_weight(FontWeight::BOLD).text_xl().child(tr("はじめにお読みください"))))
                .child(div().text_color(pal.muted).line_height(relative(1.6)).child(tr("m3imdl は、yt-dlp を使って動画・音声を保存するソフトです。ダウンロードするコンテンツの著作権は、それぞれの権利者にあります。私的使用の範囲など、法令と各サービスの利用規約で認められる場合に限ってお使いください。")))
                .child(div().text_color(pal.muted).child(tr("違法なダウンロードや規約違反について、作者は責任を負いません。")))
                .child(div().flex().justify_end().child(text_button("terms-ok", tr("同意して始める"), true, pal).on_click(cx.listener(|this, _, _, cx| {
                    this.settings.terms_accepted = true;
                    this.save();
                    cx.notify();
                })))),
        )
    }
}

impl AppView {
    /// 初回起動: ダウンロードに必要なエンジンを取得している間の画面
    fn setup_overlay(&self, pal: Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let st = self.engine.setup.as_ref();
        let (name, frac, err) = st.map(|s| (s.name, s.frac, s.error.clone())).unwrap_or(("", 0.0, None));
        let label = match name {
            "yt-dlp" => "yt-dlp",
            "ffmpeg" => "ffmpeg",
            "deno" => "Deno",
            _ => "",
        };
        div().absolute().size_full().bg(gpui_kit::hsla(0.0, 0.0, 0.0, 0.55)).flex().items_center().justify_center().child(
            div()
                .w(px(520.0))
                .p_6()
                .rounded_2xl()
                .bg(pal.surface)
                .border_1()
                .border_color(pal.border)
                .shadow_lg()
                .flex()
                .flex_col()
                .gap_4()
                .child(div().flex().items_center().gap_4().child(img(asset_path("chibi_n.png")).size(px(88.0)).object_fit(ObjectFit::Contain)).child(div().font_weight(FontWeight::BOLD).text_xl().child(tr("初回の準備"))))
                .child(div().text_color(pal.muted).line_height(relative(1.6)).child(tr("ダウンロードに必要なエンジン (yt-dlp / ffmpeg / Deno) を取得しています。初回だけ、数分かかることがあります。")))
                .when(err.is_none(), |s| {
                    s.child(div().flex().flex_col().gap_2().child(div().flex().items_center().gap_2().child(spinner(16.0, pal.accent)).child(div().child(tf!("{} を取得しています… {}%", label, (frac * 100.0) as u32)))).child(progress_bar(frac, pal.accent, pal.border)))
                })
                .when_some(err, |s, e| {
                    s.child(div().text_color(pal.err).child(e)).child(div().flex().justify_end().child(text_button("setup-retry", tr("再試行"), true, pal).on_click(cx.listener(|this, _, _, cx| {
                        this.start_setup();
                        cx.notify();
                    }))))
                }),
        )
    }
}
