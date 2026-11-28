//! Pencerelerin açılacağı monitör ve kalıcı ayarlar (`<exe>\ayarlar.json`).
//!
//! Monitör sırası: 1 = birincil, sonrakiler konuma göre (soldan sağa, yukarıdan aşağı).
//! Ayar yoksa: 2. monitör varsa 2, yoksa 1.

use std::path::Path;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Monitor, PhysicalPosition, Runtime, WebviewWindow};

use super::state::AppState;

pub const SETTINGS_FILE: &str = "settings.json";
/// Eski sürümün ayar dosyası: varsa okunur.
const LEGACY_SETTINGS_FILE: &str = "ayarlar.json";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Settings {
    /// 1 tabanlı monitör numarası.
    #[serde(default)]
    pub monitor: Option<usize>,
    /// İndirme hızı çarpanı (1 = varsayılan). Bkz. `speed`.
    #[serde(default)]
    pub speed: Option<f64>,
    /// İlk açılış tanıtımı gösterildi mi?
    #[serde(default)]
    pub intro_seen: bool,
}

/// Hız çarpanı sınırları ve normalleştirme: 2'nin kuvvetine yuvarlanır (⅛× … 16×).
pub mod speed {
    pub const MIN: f64 = 0.125;
    pub const MAX: f64 = 16.0;

    pub fn normalize(f: f64) -> f64 {
        if !f.is_finite() || f <= 0.0 {
            return 1.0;
        }
        let f = f.clamp(MIN, MAX);
        2f64.powi(f.log2().round() as i32)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn norm() {
            assert_eq!(normalize(1.0), 1.0);
            assert_eq!(normalize(3.0), 4.0);
            assert_eq!(normalize(100.0), 16.0);
            assert_eq!(normalize(0.01), 0.125);
            assert_eq!(normalize(f64::NAN), 1.0);
            assert_eq!(normalize(-2.0), 1.0);
        }
    }
}

pub fn load(base: &Path) -> Settings {
    std::fs::read_to_string(base.join(SETTINGS_FILE))
        .or_else(|_| std::fs::read_to_string(base.join(LEGACY_SETTINGS_FILE)))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(base: &Path, s: &Settings) -> std::io::Result<()> {
    let txt = serde_json::to_string_pretty(s).map_err(std::io::Error::other)?;
    std::fs::write(base.join(SETTINGS_FILE), txt)
}

#[derive(Debug, Clone, Serialize)]
pub struct MonitorInfo {
    pub index: usize,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub primary: bool,
}

fn ordered<R: Runtime>(app: &AppHandle<R>) -> Vec<(Monitor, bool)> {
    let all = app.available_monitors().unwrap_or_default();
    let primary = app.primary_monitor().ok().flatten();
    let is_primary = |m: &Monitor| {
        primary
            .as_ref()
            .map(|p| p.position() == m.position() && p.size() == m.size())
            .unwrap_or(false)
    };
    let mut v: Vec<(Monitor, bool)> = all.into_iter().map(|m| { let p = is_primary(&m); (m, p) }).collect();
    v.sort_by_key(|(m, p)| (!*p, m.position().x, m.position().y));
    v
}

pub fn list<R: Runtime>(app: &AppHandle<R>) -> Vec<MonitorInfo> {
    ordered(app)
        .into_iter()
        .enumerate()
        .map(|(i, (m, p))| MonitorInfo {
            index: i + 1,
            name: m.name().cloned().unwrap_or_else(|| {
                let n = i + 1;
                crate::tr!("Ekran {n}", "Display {n}")
            }),
            width: m.size().width,
            height: m.size().height,
            primary: p,
        })
        .collect()
}

/// Geçerli monitör numarası (ayar geçersizse varsayılana düşer).
pub fn effective_index<R: Runtime>(app: &AppHandle<R>) -> usize {
    let n = ordered(app).len().max(1);
    let wanted = app
        .try_state::<AppState>()
        .and_then(|s| s.settings.lock().unwrap().monitor);
    match wanted {
        Some(i) if (1..=n).contains(&i) => i,
        _ if n >= 2 => 2,
        _ => 1,
    }
}

/// Pencereyi seçili monitörün çalışma alanının ortasına taşır.
pub fn place<R: Runtime>(w: &WebviewWindow<R>) {
    let app = w.app_handle();
    let mons = ordered(app);
    let idx = effective_index(app);
    let Some((m, _)) = mons.get(idx - 1) else {
        let _ = w.center();
        return;
    };
    let area = m.work_area();
    let Ok(size) = w.outer_size() else {
        let _ = w.center();
        return;
    };
    let ww = size.width.min(area.size.width) as i32;
    let wh = size.height.min(area.size.height) as i32;
    let x = area.position.x + (area.size.width as i32 - ww) / 2;
    let y = area.position.y + (area.size.height as i32 - wh) / 2;
    let _ = w.set_position(PhysicalPosition::new(x, y));
}
