//! Dil seçimi / language selection.
//!
//! Windows UI language is Turkish → Turkish, anything else → English.
//! Override for testing: `NINEGAG_LANG=tr|en`.

use std::sync::atomic::{AtomicU8, Ordering};

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Tr,
    En,
}

// Default English (also for unit tests).
static LANG: AtomicU8 = AtomicU8::new(1);

pub fn set(l: Lang) {
    LANG.store(if l == Lang::Tr { 0 } else { 1 }, Ordering::Relaxed);
}

pub fn get() -> Lang {
    if LANG.load(Ordering::Relaxed) == 0 { Lang::Tr } else { Lang::En }
}

pub fn is_tr() -> bool {
    get() == Lang::Tr
}

/// Detects the language from the OS locale (or `NINEGAG_LANG`).
pub fn detect() -> Lang {
    let raw = std::env::var("NINEGAG_LANG")
        .ok()
        .or_else(sys_locale::get_locale)
        .unwrap_or_default()
        .to_ascii_lowercase();
    if raw.starts_with("tr") { Lang::Tr } else { Lang::En }
}

/// `tr!("Türkçe {x}", "English {x}")` → String in the current language.
/// Inline format arguments are captured from the call site.
#[macro_export]
macro_rules! tr {
    ($tr:literal, $en:literal) => {
        if $crate::i18n::is_tr() { format!($tr) } else { format!($en) }
    };
}
