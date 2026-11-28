//! 9GAG penceresi (WebView2). Bkz. docs/WEBVIEW_DOGRULAMA.md §4, §6.

use std::path::Path;

use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use super::display;
use super::state::WinOptions;

pub const LABEL: &str = "ninegag";
const INJECT_JS: &str = include_str!("inject.js");

/// WebView2 tarayıcı bayrakları. Aynı veri klasörünü paylaşan bütün pencerelerde AYNI olmalı.
/// - wry varsayılanları korunur.
/// - `--mute-audio`: 9GAG sayfaları ve reklamları ses çıkaramaz (iframe'ler dahil).
/// - `--autoplay-policy=user-gesture-required`: videolar kendiliğinden başlamaz.
pub const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
     --mute-audio --autoplay-policy=user-gesture-required";

/// Bayraklar. Sadece debug derlemede `NINEGAG_DEBUG_PORT` ile uzaktan hata ayıklama portu eklenir (test için).
pub fn browser_args() -> String {
    #[allow(unused_mut)]
    let mut a = BROWSER_ARGS.to_string();
    #[cfg(debug_assertions)]
    if let Ok(p) = std::env::var("NINEGAG_DEBUG_PORT") {
        if p.chars().all(|c| c.is_ascii_digit()) {
            a.push_str(&format!(" --remote-debugging-port={p}"));
        }
    }
    a
}

/// Açılır pencereye izin verilen giriş sağlayıcıları.
fn is_login_host(url: &url::Url) -> bool {
    let Some(h) = url.host_str() else { return false };
    let ok = |d: &str| h == d || h.ends_with(&format!(".{d}"));
    url.scheme() == "https"
        && (ok("9gag.com") || ok("facebook.com") || ok("accounts.google.com") || ok("appleid.apple.com"))
}

/// Pencereyi döndürür; yoksa oluşturur. Async bağlamdan çağrılmalı (Windows'ta senkron komutta kilitlenir).
pub fn ensure(app: &AppHandle, data_dir: &Path, opts: WinOptions) -> tauri::Result<WebviewWindow> {
    if let Some(w) = app.get_webview_window(LABEL) {
        return Ok(w);
    }
    let w = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::External("about:blank".parse().unwrap()))
        .title(crate::tr!("9GAG — doğrulama ve giriş penceresi", "9GAG — verification & login window"))
        .inner_size(1000.0, 820.0)
        .visible(false)
        .data_directory(data_dir.to_path_buf())
        .additional_browser_args(&browser_args())
        .initialization_script(INJECT_JS)
        .on_new_window(|url, _features| {
            if is_login_host(&url) {
                NewWindowResponse::Allow
            } else {
                NewWindowResponse::Deny
            }
        })
        .build()?;
    let w2 = w.clone();
    w.on_window_event(move |e| {
        // × ile kapatılırsa gerçekten kapanmaz, gizlenir.
        if let WindowEvent::CloseRequested { api, .. } = e {
            api.prevent_close();
            let _ = w2.hide();
        }
    });
    // Gösterildiğinde seçili monitörde açılsın.
    display::place(&w);
    apply_visibility(&w, opts);
    Ok(w)
}

/// Normal duruma göre görünürlük: her zaman göster / ekran dışında görünür / gizli.
pub fn apply_visibility(w: &WebviewWindow, opts: WinOptions) {
    if opts.show_always {
        let _ = w.set_skip_taskbar(false);
        let _ = w.show();
    } else if opts.offscreen {
        let _ = w.set_skip_taskbar(true);
        let _ = w.set_position(PhysicalPosition::new(-20000, -20000));
        let _ = w.show();
    } else {
        let _ = w.hide();
    }
}

/// Doğrulama/giriş için pencereyi ekranın ortasına getirir ve odaklar.
pub fn present(w: &WebviewWindow) {
    let _ = w.set_skip_taskbar(false);
    let _ = w.unminimize();
    let _ = w.show();
    display::place(&w);
    let _ = w.set_focus();
}

pub fn navigate(w: &WebviewWindow, url: &str) -> Result<(), String> {
    let u: url::Url = url.parse().map_err(|e| format!("{e}"))?;
    w.navigate(u).map_err(|e| e.to_string())
}
