//! 起動時のスプラッシュ: 立ち絵がふわっと現れて、本体に切り替わる。
use crate::state::AppView;
use crate::widgets::asset_path;
use gpui_kit::prelude::*;
use gpui_kit::*;
use m3_core::settings::{Settings, ThemeMode};
use m3_core::theme::Palette;
use std::time::{Duration, Instant};

const FADE_IN: Duration = Duration::from_millis(260);
const HOLD: Duration = Duration::from_millis(500);
const FADE_OUT: Duration = Duration::from_millis(220);

pub struct Shell {
    app: Option<Entity<AppView>>,
    started: Instant,
    palette: Palette,
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let dark = match Settings::load().theme_mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => AppView::is_dark_system(window),
        };
        cx.spawn_in(window, async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(16)).await;
            match this.update_in(cx, |this, window, cx| this.tick(window, cx)) {
                Ok(false) => {}
                _ => break,
            }
        })
        .detach();
        Shell { app: None, started: Instant::now(), palette: Palette::pop(dark) }
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.started.elapsed() >= FADE_IN + HOLD + FADE_OUT {
            self.app = Some(cx.new(|cx| AppView::new(window, cx)));
            cx.notify();
            return true;
        }
        cx.notify();
        false
    }
}

impl Render for Shell {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(app) = &self.app {
            return div().size_full().child(app.clone()).into_any_element();
        }
        let bg = crate::theme_bridge::hsla(self.palette.background);
        let accent = crate::theme_bridge::hsla(self.palette.accent);
        let e = self.started.elapsed();
        let fade_in = (e.as_secs_f32() / FADE_IN.as_secs_f32()).min(1.0);
        let out_t = e.saturating_sub(FADE_IN + HOLD).as_secs_f32() / FADE_OUT.as_secs_f32();
        let fade = fade_in * (1.0 - out_t.min(1.0));
        let phase = (e.as_millis() / 220) % 3;
        let dot = |i: u128| div().size(px(if phase == i { 9.0 } else { 6.0 })).rounded_full().bg(accent).opacity(if phase == i { 1.0 } else { 0.45 });
        div()
            .size_full()
            .bg(bg)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                div()
                    .opacity(fade)
                    .mt(px((1.0 - fade_in) * 12.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(img(asset_path("chibi_n.png")).size(px(320.0)).object_fit(ObjectFit::Contain))
                    .child(div().mt_2().text_xl().font_weight(FontWeight::BOLD).text_color(accent).child(m3_core::i18n::APP_NAME))
                    .child(div().mt_4().flex().items_center().gap_3().h(px(12.0)).child(dot(0)).child(dot(1)).child(dot(2))),
            )
            .into_any_element()
    }
}
