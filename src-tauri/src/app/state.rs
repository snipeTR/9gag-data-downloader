//! Uygulama durumu ve ortak tipler.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::mpsc;

use super::display::{self, Settings};
use crate::model::ExportData;
use crate::ninegag::http::HttpFetcher;

/// Yüklü döküm.
pub struct Loaded {
    pub path: PathBuf,
    pub data: Arc<ExportData>,
    pub is_anon: bool,
}

/// Bağlantı modu. Bkz. docs/WEBVIEW_DOGRULAMA.md §3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Auto,
    WebView,
}

/// 9GAG penceresi görünürlük ayarları.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct WinOptions {
    pub show_always: bool,
    pub offscreen: bool,
}

/// Arayüzden indirme işçisine komutlar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Cancel,
    Resume,
    RetryLater(u32),
    PauseForLogin,
}

/// 9GAG penceresindeki betikten gelen rapor (inject.js).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub kind: String,
    #[serde(default)]
    pub expected_id: Option<String>,
    #[serde(default)]
    pub logged_in: Option<bool>,
    #[serde(default)]
    pub post: Option<Value>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

pub struct JobHandle {
    pub ctl: mpsc::UnboundedSender<Control>,
}

pub struct AppState {
    /// Exe klasörü: indirme klasörleri ve `webview-veri\` burada.
    pub base_dir: PathBuf,
    pub webview_dir: PathBuf,
    pub export: Mutex<Option<Loaded>>,
    pub job: Mutex<Option<JobHandle>>,
    pub reports_tx: mpsc::UnboundedSender<Report>,
    pub reports_rx: Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<Report>>>,
    /// Son bilinen giriş durumu: Some(true/false) ya da bilinmiyor.
    pub login: Mutex<Option<bool>>,
    pub win_opts: Mutex<WinOptions>,
    pub http: Arc<HttpFetcher>,
    /// `ayarlar.json` (monitör seçimi).
    pub settings: Mutex<Settings>,
}

impl AppState {
    pub fn new(base_dir: PathBuf) -> Result<Self, String> {
        let (tx, rx) = mpsc::unbounded_channel();
        let settings = display::load(&base_dir);
        Ok(AppState {
            webview_dir: webview_dir_in(&base_dir),
            base_dir,
            export: Mutex::new(None),
            job: Mutex::new(None),
            reports_tx: tx,
            reports_rx: Arc::new(tokio::sync::Mutex::new(rx)),
            login: Mutex::new(None),
            win_opts: Mutex::new(WinOptions::default()),
            http: Arc::new(HttpFetcher::new().map_err(|e| e.to_string())?),
            settings: Mutex::new(settings),
        })
    }

    pub fn login(&self) -> Option<bool> {
        *self.login.lock().unwrap()
    }

    /// Geçerli hız çarpanı (ayarlardan; yoksa 1).
    pub fn speed(&self) -> f64 {
        display::speed::normalize(self.settings.lock().unwrap().speed.unwrap_or(1.0))
    }
}

/// WebView2 profil klasörü: `webview-data`. Eski sürümden kalan `webview-veri` varsa
/// (giriş oturumu kaybolmasın diye) o kullanılır.
pub fn webview_dir_in(base: &std::path::Path) -> PathBuf {
    let legacy = base.join("webview-veri");
    if legacy.is_dir() {
        legacy
    } else {
        base.join("webview-data")
    }
}

/// Exe klasörü. Geliştirme için `NINEGAG_BASE_DIR` ile değiştirilebilir.
pub fn base_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("NINEGAG_BASE_DIR") {
        return PathBuf::from(d);
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}
