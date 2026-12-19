pub mod history;
pub mod i18n;
pub mod i18n_table;
pub mod i18n_tw;
pub mod model;
pub mod paths;
pub mod settings;
pub mod theme;

/// `i18n::tr` の String 版
pub fn tr_owned(ja: &'static str) -> String {
    i18n::tr(ja).to_string()
}
