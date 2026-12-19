//! 多言語 (日本語 / English)。日本語の文をそのままキーにして、英語を引く。
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

pub const APP_NAME: &str = "m3imdl";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Ja = 0,
    En = 1,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Ja => "ja",
            Lang::En => "en",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Lang::Ja => "日本語",
            Lang::En => "English",
        }
    }
    /// LINE Seed JP は日本語と英数字を持つ (ファイルの家族名は "LINE Seed JP_OTF")
    pub fn font_family(self) -> &'static str {
        "LINE Seed JP_OTF"
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(Lang::Ja as u8);

pub fn language() -> Lang {
    if CURRENT.load(Ordering::Relaxed) == Lang::En as u8 { Lang::En } else { Lang::Ja }
}
pub fn set_language(l: Lang) {
    CURRENT.store(l as u8, Ordering::Relaxed);
}

/// 設定値 ("auto" / "ja" / "en") から言語を決める
pub fn resolve(setting: &str) -> Lang {
    match setting {
        "ja" => Lang::Ja,
        "en" => Lang::En,
        _ => {
            let l = std::env::var("LANG").or_else(|_| std::env::var("LC_ALL")).unwrap_or_default().to_lowercase();
            if l.starts_with("en") { Lang::En } else if l.is_empty() { system_lang() } else { Lang::Ja }
        }
    }
}

#[cfg(windows)]
fn system_lang() -> Lang {
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // 下位 10 ビットが主言語。0x11 = 日本語
    let id = unsafe { GetUserDefaultUILanguage() };
    if id & 0x3FF == 0x11 { Lang::Ja } else { Lang::En }
}
#[cfg(not(windows))]
fn system_lang() -> Lang {
    Lang::Ja
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| crate::i18n_table::EN.iter().copied().collect())
}

/// 日本語の文を、現在の言語に直す
pub fn tr(ja: &'static str) -> &'static str {
    match language() {
        Lang::Ja => ja,
        Lang::En => table().get(ja).copied().unwrap_or(ja),
    }
}

/// `{}` を順に埋める。`tf!("{} 件", n)`
#[macro_export]
macro_rules! tf {
    ($ja:expr $(, $arg:expr)* $(,)?) => {{
        let mut s = $crate::i18n::tr($ja).to_string();
        $( s = s.replacen("{}", &$arg.to_string(), 1); )*
        s
    }};
}
