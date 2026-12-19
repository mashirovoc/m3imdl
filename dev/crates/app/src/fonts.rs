//! 同梱のフォントを登録する (assets/fonts/)。LINE Seed JP (SIL Open Font License) は日本語と英数字を持つ。
use crate::widgets::asset_path;
use gpui_kit::*;
use std::borrow::Cow;

const FILES: &[&str] = &["LINESeedJP_OTF_Rg.otf", "LINESeedJP_OTF_Bd.otf"];

pub fn ensure(cx: &App) {
    let mut fonts: Vec<Cow<'static, [u8]>> = vec![];
    for f in FILES {
        match std::fs::read(asset_path(&format!("fonts/{f}"))) {
            Ok(b) => fonts.push(Cow::Owned(b)),
            Err(e) => tracing::warn!("フォント {f} を読めません: {e}"),
        }
    }
    if !fonts.is_empty() {
        if let Err(e) = cx.text_system().add_fonts(fonts) {
            tracing::warn!("フォントの登録に失敗: {e}");
        }
    }
}
