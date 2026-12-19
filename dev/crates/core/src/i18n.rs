//! 多言語 (日本語・English・简体中文・繁體中文・한국어・Deutsch・Français・Italiano・Español)。
//! 日本語の文をそのままキーにして、`tr("…")` / `tf!("…", 引数)` で引く。
//! 翻訳は `i18n_table.rs` (ja | en | zh | ko | de | fr | it | es) と、繁體中文の `i18n_tw.rs`。
//! 表に無い言語・文字列は英語、英語も無ければ原文 (日本語) を返す。
use crate::i18n_table::TABLE;
use crate::i18n_tw::TW;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

pub const APP_NAME: &str = "m3imdl";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Ja = 0,
    En = 1,
    Zh = 2,
    Tw = 3,
    Ko = 4,
    De = 5,
    Fr = 6,
    It = 7,
    Es = 8,
}

/// 設定の言語の一覧に出す順番
pub const LANGS: [Lang; 9] = [Lang::Ja, Lang::En, Lang::Zh, Lang::Tw, Lang::Ko, Lang::De, Lang::Fr, Lang::It, Lang::Es];

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Ja => "ja",
            Lang::En => "en",
            Lang::Zh => "zh",
            Lang::Tw => "zh-tw",
            Lang::Ko => "ko",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::It => "it",
            Lang::Es => "es",
        }
    }

    /// その言語自身での名前
    pub fn name(self) -> &'static str {
        match self {
            Lang::Ja => "日本語",
            Lang::En => "English",
            Lang::Zh => "简体中文",
            Lang::Tw => "繁體中文",
            Lang::Ko => "한국어",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
            Lang::It => "Italiano",
            Lang::Es => "Español",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        let full = code.trim().to_ascii_lowercase().replace('_', "-");
        // 繁体字: zh-TW / zh-HK / zh-MO / zh-Hant (Windows の言語名では zh-Hant-TW など)
        if full == "zh-tw" || full.starts_with("zh-hant") || full == "zh-hk" || full == "zh-mo" {
            return Some(Lang::Tw);
        }
        let c = full.split('-').next().unwrap_or("");
        LANGS.iter().copied().find(|l| l.code() == c)
    }

    /// 表の列番号 (0 = 原文の日本語, 1.. = en zh ko de fr it es)
    fn column(self) -> usize {
        match self {
            Lang::Ja => 0,
            Lang::En => 1,
            Lang::Zh | Lang::Tw => 2,
            Lang::Ko => 3,
            Lang::De => 4,
            Lang::Fr => 5,
            Lang::It => 6,
            Lang::Es => 7,
        }
    }

    /// 文字を表示するフォント (CJK は言語ごとに合うものを使う)。ファイルの家族名で指定する。
    pub fn font_family(self) -> &'static str {
        match self {
            Lang::Zh => "Noto Sans SC",
            Lang::Tw => "LINE Seed TW_OTF",
            Lang::Ko => "LINE Seed Sans KR",
            // LINE Seed JP は日本語と英数字・ヨーロッパの文字を持つ
            _ => "LINE Seed JP_OTF",
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(Lang::Ja as u8);

pub fn language() -> Lang {
    let v = CURRENT.load(Ordering::Relaxed);
    LANGS.iter().copied().find(|l| *l as u8 == v).unwrap_or(Lang::En)
}
pub fn set_language(l: Lang) {
    CURRENT.store(l as u8, Ordering::Relaxed);
}

#[cfg(windows)]
fn system_locale() -> String {
    extern "system" {
        fn GetUserDefaultLocaleName(name: *mut u16, len: i32) -> i32;
    }
    let mut buf = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if n > 1 { String::from_utf16_lossy(&buf[..(n - 1) as usize]) } else { String::new() }
}
#[cfg(not(windows))]
fn system_locale() -> String {
    std::env::var("LANG").unwrap_or_default()
}

/// OS の表示言語から、対応している言語を選ぶ (対応外は英語)。
pub fn detect_system_language() -> Lang {
    Lang::from_code(&system_locale()).unwrap_or(Lang::En)
}

/// 設定値 ("auto" または言語コード) から言語を決める
pub fn resolve(setting: &str) -> Lang {
    if setting.is_empty() || setting == "auto" {
        detect_system_language()
    } else {
        Lang::from_code(setting).unwrap_or(Lang::En)
    }
}

type Row = [&'static str; 8];

fn index() -> &'static HashMap<&'static str, &'static Row> {
    static T: OnceLock<HashMap<&'static str, &'static Row>> = OnceLock::new();
    T.get_or_init(|| TABLE.iter().map(|r| (r[0], r)).collect())
}

fn tw_index() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| TW.iter().map(|r| (r[0], r[1])).collect())
}

fn pick(row: &'static Row, l: Lang) -> &'static str {
    let s = row[l.column()];
    if !s.is_empty() {
        return s;
    }
    let en = row[Lang::En.column()];
    if en.is_empty() { row[0] } else { en }
}

fn lookup(key: &'static str, l: Lang) -> &'static str {
    if l == Lang::Ja {
        return key;
    }
    if l == Lang::Tw {
        if let Some(s) = tw_index().get(key) {
            return s;
        }
        return index().get(key).map(|r| pick(r, Lang::En)).unwrap_or(key);
    }
    index().get(key).map(|r| pick(r, l)).unwrap_or(key)
}

/// 日本語の文を、現在の言語に直す
pub fn tr(ja: &'static str) -> &'static str {
    lookup(ja, language())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_all_languages() {
        for r in TABLE {
            for (i, s) in r.iter().enumerate() {
                assert!(!s.is_empty(), "空の訳: {} (列 {})", r[0], i);
            }
            let n = r[0].matches("{}").count();
            for s in r.iter() {
                assert_eq!(s.matches("{}").count(), n, "{{}} の数が違う: {}", r[0]);
            }
        }
        assert_eq!(TW.len(), TABLE.len());
    }

    #[test]
    fn codes() {
        assert_eq!(Lang::from_code("ja-JP"), Some(Lang::Ja));
        assert_eq!(Lang::from_code("zh-Hant-TW"), Some(Lang::Tw));
        assert_eq!(Lang::from_code("zh-CN"), Some(Lang::Zh));
        assert_eq!(Lang::from_code("pt-BR"), None);
    }
}
