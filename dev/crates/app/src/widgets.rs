//! 小さな共通部品。
use crate::theme_bridge::hsla;
use gpui_kit::component::{Icon, Sizable, Size};
use gpui_kit::prelude::*;
use gpui_kit::AnimationExt;
use gpui_kit::*;
use m3_core::theme::Palette;
use std::path::PathBuf;

#[derive(Clone, Copy)]
pub struct Pal {
    pub accent: Hsla,
    pub accent2: Hsla,
    pub accent_fg: Hsla,
    pub bg: Hsla,
    pub surface: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub border: Hsla,
    pub ok: Hsla,
    pub err: Hsla,
}

impl Pal {
    pub fn new(p: &Palette) -> Pal {
        Pal {
            accent: hsla(p.accent),
            accent2: hsla(p.accent2),
            accent_fg: hsla(p.accent_foreground),
            bg: hsla(p.background),
            surface: hsla(p.surface),
            text: hsla(p.text),
            muted: hsla(p.text_muted),
            border: hsla(p.border),
            ok: hsla(p.ok),
            err: hsla(p.err),
        }
    }
}

/// Lucide アイコン (`icons/<name>.svg`)
pub fn icon(name: &str, size: f32, color: Hsla) -> Icon {
    Icon::empty().path(format!("icons/{name}.svg")).text_color(color).with_size(Size::Size(px(size)))
}

/// 実行ファイルの隣、または開発時のリポジトリの assets/ を探す。
pub fn asset_path(name: &str) -> PathBuf {
    let mut cands = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        for dir in exe.ancestors().skip(1).take(6) {
            cands.push(dir.join("assets").join(name));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        cands.push(cwd.join("assets").join(name));
        cands.push(cwd.join("dev").join("assets").join(name));
    }
    cands.iter().find(|p| p.exists()).cloned().unwrap_or_else(|| PathBuf::from("assets").join(name))
}

/// 丸いアイコンボタン。
pub fn icon_button(id: impl Into<ElementId>, name: &str, size: f32, color: Hsla, hover: Hsla) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(size + 14.0))
        .flex_none()
        .rounded_full()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(icon(name, size, color))
}

/// テキストボタン。
pub fn text_button(id: impl Into<ElementId>, label: impl Into<SharedString>, primary: bool, pal: Pal) -> Stateful<Div> {
    let b = div().id(id).flex().items_center().justify_center().gap_2().h(px(34.0)).px_4().rounded_lg().cursor_pointer().text_sm().flex_none();
    if primary {
        b.bg(pal.accent).text_color(pal.accent_fg).font_weight(FontWeight::SEMIBOLD).hover(|s| s.opacity(0.9)).child(label.into())
    } else {
        b.border_1().border_color(pal.border).bg(pal.surface).hover(move |s| s.border_color(pal.accent)).child(label.into())
    }
}


/// 選択肢のチップ (選ばれていれば塗りつぶし)
pub fn chip(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, pal: Pal) -> Stateful<Div> {
    let c = div().id(id).h(px(30.0)).px_3().flex().items_center().rounded_full().cursor_pointer().text_sm().flex_none();
    if on {
        c.bg(pal.accent.opacity(0.18)).border_1().border_color(pal.accent).text_color(pal.accent).font_weight(FontWeight::SEMIBOLD).child(label.into())
    } else {
        c.border_1().border_color(pal.border).text_color(pal.muted).hover(move |s| s.border_color(pal.accent).text_color(pal.text)).child(label.into())
    }
}

pub fn switch_toggle(id: impl Into<ElementId>, on: bool, pal: Pal) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .w(px(38.0))
        .h(px(22.0))
        .flex_none()
        .rounded_full()
        .cursor_pointer()
        .bg(if on { pal.accent } else { pal.border })
        .child(div().absolute().top(px(3.0)).left(px(if on { 19.0 } else { 3.0 })).size(px(16.0)).rounded_full().bg(if on { pal.accent_fg } else { pal.surface }))
}

/// 進捗バー
pub fn progress_bar(frac: f32, color: Hsla, track: Hsla) -> Div {
    div().w_full().h(px(6.0)).rounded_full().bg(track).overflow_hidden().child(div().h_full().w(relative(frac.clamp(0.0, 1.0))).rounded_full().bg(color))
}

/// くるくる回る読み込み表示
pub fn spinner(size: f32, color: Hsla) -> AnyElement {
    div()
        .size(px(size))
        .flex_none()
        .with_animation("spinner", gpui_kit::Animation::new(std::time::Duration::from_millis(900)).repeat(), move |el, d| {
            el.child(icon("loader-circle", size, color).rotate(gpui_kit::radians(d * std::f32::consts::TAU)))
        })
        .into_any_element()
}

/// アイコン付きテキストボタン
pub fn icon_text_button(id: impl Into<ElementId>, ic: &str, label: impl Into<SharedString>, primary: bool, pal: Pal) -> Stateful<Div> {
    let color = if primary { pal.accent_fg } else { pal.text };
    let b = div().id(id).flex().items_center().justify_center().gap_2().h(px(34.0)).px_4().rounded_lg().cursor_pointer().text_sm().flex_none();
    let b = if primary {
        b.bg(pal.accent).text_color(color).font_weight(FontWeight::SEMIBOLD).hover(|s| s.opacity(0.9))
    } else {
        b.border_1().border_color(pal.border).bg(pal.surface).hover(move |s| s.border_color(pal.accent))
    };
    b.child(icon(ic, 16.0, color)).child(label.into())
}
