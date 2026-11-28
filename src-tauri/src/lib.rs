//! 9GAG Veri İndirici.
//!
//! Arayüzden bağımsız çekirdek: `model`, `parser`, `anonymize`, `index_csv`, `media_check`,
//! `locate`, `ninegag`. Tauri katmanı: `app`.

pub mod anonymize;
pub mod i18n;
pub mod app;
pub mod index_csv;
pub mod locate;
pub mod media_check;
pub mod model;
pub mod ninegag;
pub mod parser;
