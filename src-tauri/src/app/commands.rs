//! Arayüz komutları. Ana pencere komutları sadece `main` penceresinden,
//! `ninegag_report` sadece `ninegag` penceresinden (ve 9gag.com adresinden) kabul edilir.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Manager, State, Webview};
use tokio::sync::mpsc;

use super::display::{self, MonitorInfo};
use super::downloader::{self, unit_count, JobSpec};
use super::events::emit_login;
use super::state::{AppState, Control, JobHandle, Loaded, Mode, Report, WinOptions};
use super::window;
use crate::anonymize::{self, AnonError};
use crate::index_csv::{self, Status};
use crate::locate::{self, Located};
use crate::model::{Category, ExportData};
use crate::parser;

type CmdResult<T> = Result<T, String>;

fn ensure_main(w: &Webview) -> CmdResult<()> {
    if w.label() == "main" {
        Ok(())
    } else {
        Err(crate::tr!("izin yok", "not allowed"))
    }
}

// ---------- Özet ----------

#[derive(Serialize)]
pub struct CatSummary {
    key: Category,
    title: &'static str,
    count: usize,
    units: usize,
    first: Option<String>,
    last: Option<String>,
    downloaded: usize,
    retryable: usize,
}

#[derive(Serialize)]
pub struct IpRow {
    ip: String,
    time: String,
}

#[derive(Serialize)]
pub struct Summary {
    file_name: String,
    file_path: PathBuf,
    is_anon: bool,
    base_dir: PathBuf,
    account: Vec<(String, String)>,
    categories: Vec<CatSummary>,
    ips: Vec<IpRow>,
    unique_ips: usize,
    warnings: Vec<String>,
    login: Option<bool>,
}

fn summarize(path: &Path, data: &ExportData, is_anon: bool, base_dir: &Path, login: Option<bool>) -> Summary {
    let categories = [Category::Uploads, Category::Saved, Category::Upvotes, Category::Downvotes, Category::Comments]
        .into_iter()
        .map(|c| {
            let times: Vec<&str> = match data.posts(c) {
                Some(p) => p.iter().filter(|e| e.time.parsed.is_some()).map(|e| e.time.raw.as_str()).collect(),
                None => data.comments.iter().filter(|e| e.time.parsed.is_some()).map(|e| e.time.raw.as_str()).collect(),
            };
            let latest = index_csv::read_latest(&index_csv::path_in(&base_dir.join(c.folder()))).unwrap_or_default();
            CatSummary {
                key: c,
                title: c.section_title(),
                count: data.count(c),
                units: unit_count(data, c),
                first: times.iter().min().map(|s| s[..10.min(s.len())].to_string()),
                last: times.iter().max().map(|s| s[..10.min(s.len())].to_string()),
                downloaded: latest.values().filter(|r| r.durum == Status::Indirildi).count(),
                retryable: latest.values().filter(|r| r.durum.is_retryable()).count(),
            }
        })
        .collect();
    let unique_ips = data.ip_addresses.iter().map(|i| &i.ip).collect::<std::collections::HashSet<_>>().len();
    Summary {
        file_name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        file_path: path.to_path_buf(),
        is_anon,
        base_dir: base_dir.to_path_buf(),
        account: data.account.clone(),
        categories,
        ips: data.ip_addresses.iter().map(|i| IpRow { ip: i.ip.clone(), time: i.time.raw.clone() }).collect(),
        unique_ips,
        warnings: data.warnings.clone(),
        login,
    }
}

fn load_into_state(state: &AppState, path: &Path) -> CmdResult<Summary> {
    let html = std::fs::read_to_string(path).map_err(|e| crate::tr!("Dosya okunamadı: {e}", "Could not read file: {e}"))?;
    let data = parser::parse(&html).map_err(|e| e.to_string())?;
    let is_anon = data.account.iter().any(|(_, v)| v == anonymize::REDACTED);
    let s = summarize(path, &data, is_anon, &state.base_dir, state.login());
    *state.export.lock().unwrap() = Some(Loaded { path: path.to_path_buf(), data: Arc::new(data), is_anon });
    Ok(s)
}

#[derive(Serialize)]
#[serde(tag = "tur", rename_all = "snake_case")]
pub enum Initial {
    Loaded { summary: Summary },
    Multiple { paths: Vec<PathBuf>, base_dir: PathBuf },
    NotFound { searched: PathBuf },
    Invalid { path: PathBuf, error: String, searched: PathBuf },
}

#[tauri::command]
pub async fn initial_state(webview: Webview, state: State<'_, AppState>) -> CmdResult<Initial> {
    ensure_main(&webview)?;
    let arg = locate::html_arg();
    Ok(match locate::locate(arg.as_deref(), &state.base_dir) {
        Located::Found { path } => match load_into_state(&state, &path) {
            Ok(summary) => Initial::Loaded { summary },
            Err(error) => Initial::Invalid { path, error, searched: state.base_dir.clone() },
        },
        Located::Multiple { paths } => Initial::Multiple { paths, base_dir: state.base_dir.clone() },
        Located::NotFound { searched } => Initial::NotFound { searched },
    })
}

#[tauri::command]
pub async fn load_export(webview: Webview, state: State<'_, AppState>, path: String) -> CmdResult<Summary> {
    ensure_main(&webview)?;
    if state.job.lock().unwrap().is_some() {
        return Err(crate::tr!("İndirme sürerken dosya değiştirilemez.", "Can't switch files while a download is running."));
    }
    let p = PathBuf::from(path.trim().trim_matches('"'));
    if !p.is_file() {
        let p = p.display();
        return Err(crate::tr!("Dosya bulunamadı: {p}", "File not found: {p}"));
    }
    load_into_state(&state, &p)
}

#[tauri::command]
pub async fn summary(webview: Webview, state: State<'_, AppState>) -> CmdResult<Summary> {
    ensure_main(&webview)?;
    let g = state.export.lock().unwrap();
    let l = g.as_ref().ok_or_else(|| crate::tr!("Dosya yüklenmedi", "No file loaded"))?;
    Ok(summarize(&l.path, &l.data, l.is_anon, &state.base_dir, state.login()))
}

// ---------- Anonimleştirme ----------

#[derive(Serialize)]
#[serde(tag = "tur", rename_all = "snake_case")]
pub enum AnonOutcome {
    Ok { output_path: PathBuf, redacted_keys: Vec<String>, removed_ip_rows: usize, warnings: Vec<String> },
    Exists { output_path: PathBuf },
}

#[tauri::command]
pub async fn anonymize_export(
    webview: Webview,
    state: State<'_, AppState>,
    overwrite: bool,
    path: Option<String>,
) -> CmdResult<AnonOutcome> {
    ensure_main(&webview)?;
    // Kaynak: verilen dosya, yoksa yüklü döküm.
    let path = match path {
        Some(p) => {
            let p = PathBuf::from(p.trim().trim_matches('"'));
            if !p.is_file() {
                let p = p.display();
                return Err(crate::tr!("Dosya bulunamadı: {p}", "File not found: {p}"));
            }
            p
        }
        None => state.export.lock().unwrap().as_ref().map(|l| l.path.clone()).ok_or_else(|| crate::tr!("Dosya yüklenmedi", "No file loaded"))?,
    };
    let res = tauri::async_runtime::spawn_blocking(move || anonymize::anonymize_file(&path, overwrite))
        .await
        .map_err(|e| e.to_string())?;
    match res {
        Ok(r) => Ok(AnonOutcome::Ok {
            output_path: r.output_path,
            redacted_keys: r.result.redacted_keys,
            removed_ip_rows: r.result.removed_ip_rows,
            warnings: r.result.warnings,
        }),
        Err(AnonError::OutputExists(p)) => Ok(AnonOutcome::Exists { output_path: p }),
        Err(e) => Err(e.to_string()),
    }
}

// ---------- İndirme ----------

#[tauri::command]
pub async fn start_download(
    app: AppHandle,
    webview: Webview,
    state: State<'_, AppState>,
    categories: Vec<Category>,
    mode: Mode,
    retry_only: bool,
    opts: WinOptions,
) -> CmdResult<()> {
    ensure_main(&webview)?;
    if categories.is_empty() {
        return Err(crate::tr!("Kategori seçilmedi.", "No category selected."));
    }
    let data = state.export.lock().unwrap().as_ref().map(|l| l.data.clone()).ok_or_else(|| crate::tr!("Dosya yüklenmedi", "No file loaded"))?;
    let mut job = state.job.lock().unwrap();
    if job.is_some() {
        return Err(crate::tr!("Zaten bir indirme sürüyor.", "A download is already running."));
    }
    *state.win_opts.lock().unwrap() = opts;
    let (tx, rx) = mpsc::unbounded_channel();
    *job = Some(JobHandle { ctl: tx });
    drop(job);
    let spec = JobSpec { categories, mode, retry_only, opts };
    tauri::async_runtime::spawn(downloader::run(app, spec, data, rx));
    Ok(())
}

/// `action`: cancel | resume | retry_later
#[tauri::command]
pub fn control(webview: Webview, state: State<'_, AppState>, action: String, minutes: Option<u32>) -> CmdResult<()> {
    ensure_main(&webview)?;
    let c = match action.as_str() {
        "cancel" => Control::Cancel,
        "resume" => Control::Resume,
        "retry_later" => Control::RetryLater(minutes.unwrap_or(10).clamp(1, 120)),
        _ => return Err(crate::tr!("bilinmeyen komut", "unknown command")),
    };
    match state.job.lock().unwrap().as_ref() {
        Some(j) => j.ctl.send(c).map_err(|_| crate::tr!("indirme bitmiş", "download already finished")),
        None => Err(crate::tr!("Süren indirme yok.", "No download is running.")),
    }
}

// ---------- 9GAG penceresi ----------

#[tauri::command]
pub async fn open_login(app: AppHandle, webview: Webview, state: State<'_, AppState>) -> CmdResult<()> {
    ensure_main(&webview)?;
    // İndirme sürüyorsa işçi o anki posttan sonra duraklayıp giriş sayfasını kendisi açar.
    if let Some(j) = state.job.lock().unwrap().as_ref() {
        let _ = j.ctl.send(Control::PauseForLogin);
        return Ok(());
    }
    let opts = *state.win_opts.lock().unwrap();
    let w = window::ensure(&app, &state.webview_dir, opts).map_err(|e| e.to_string())?;
    window::navigate(&w, "https://9gag.com/login")?;
    window::present(&w);
    Ok(())
}

#[tauri::command]
pub async fn show_ninegag_window(app: AppHandle, webview: Webview, state: State<'_, AppState>) -> CmdResult<()> {
    ensure_main(&webview)?;
    let opts = *state.win_opts.lock().unwrap();
    let w = window::ensure(&app, &state.webview_dir, opts).map_err(|e| e.to_string())?;
    if w.url().map(|u| u.as_str() == "about:blank").unwrap_or(true) {
        window::navigate(&w, "https://9gag.com/")?;
    }
    window::present(&w);
    Ok(())
}

/// Tarayıcı profilini tamamen sıfırlar: bütün çerezler, önbellek, yerel depolama
/// (9GAG, Facebook, Google… hepsi). `webview-veri\` klasörü kalır ama içi temizlenir.
#[tauri::command]
pub async fn reset_browser_profile(app: AppHandle, webview: Webview, state: State<'_, AppState>) -> CmdResult<()> {
    ensure_main(&webview)?;
    if state.job.lock().unwrap().is_some() {
        return Err(crate::tr!("İndirme sürerken tarayıcı profili sıfırlanamaz.", "Can't reset the browser profile while a download is running."));
    }
    let opts = *state.win_opts.lock().unwrap();
    let w = window::ensure(&app, &state.webview_dir, opts).map_err(|e| e.to_string())?;
    let _ = window::navigate(&w, "about:blank");
    w.clear_all_browsing_data().map_err(|e| e.to_string())?;
    *state.login.lock().unwrap() = Some(false);
    emit_login(&app, Some(false));
    Ok(())
}

#[tauri::command]
pub fn open_folder(webview: Webview, state: State<'_, AppState>, category: Option<Category>) -> CmdResult<()> {
    ensure_main(&webview)?;
    let dir = match category {
        Some(c) => state.base_dir.join(c.folder()),
        None => state.base_dir.clone(),
    };
    if !dir.is_dir() {
        let d = dir.display();
        return Err(crate::tr!("Klasör yok: {d}", "Folder doesn't exist: {d}"));
    }
    std::process::Command::new("explorer").arg(&dir).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn quit(app: AppHandle, webview: Webview) -> CmdResult<()> {
    ensure_main(&webview)?;
    app.exit(0);
    Ok(())
}

// ---------- Monitör ----------

#[derive(Serialize)]
pub struct Monitors {
    list: Vec<MonitorInfo>,
    selected: usize,
}

#[tauri::command]
pub fn monitors(app: AppHandle, webview: Webview) -> CmdResult<Monitors> {
    ensure_main(&webview)?;
    Ok(Monitors { list: display::list(&app), selected: display::effective_index(&app) })
}

/// Monitörü kaydeder ve açık pencereleri oraya taşır.
#[tauri::command]
pub fn set_monitor(app: AppHandle, webview: Webview, state: State<'_, AppState>, index: usize) -> CmdResult<()> {
    ensure_main(&webview)?;
    let n = display::list(&app).len();
    if index == 0 || index > n {
        return Err(crate::tr!("Geçersiz monitör", "Invalid monitor"));
    }
    let s = {
        let mut g = state.settings.lock().unwrap();
        g.monitor = Some(index);
        g.clone()
    };
    display::save(&state.base_dir, &s).map_err(|e| crate::tr!("Ayarlar kaydedilemedi: {e}", "Could not save settings: {e}"))?;
    if let Some(w) = app.get_webview_window("main") {
        display::place(&w);
    }
    if let Some(w) = app.get_webview_window(window::LABEL) {
        if w.is_visible().unwrap_or(false) && !state.win_opts.lock().unwrap().offscreen {
            display::place(&w);
        }
    }
    Ok(())
}

// ---------- Uygulama bilgisi / tanıtım ----------

#[derive(Serialize)]
pub struct AppInfo {
    lang: crate::i18n::Lang,
    version: &'static str,
    intro_seen: bool,
}

#[tauri::command]
pub fn app_info(webview: Webview, state: State<'_, AppState>) -> CmdResult<AppInfo> {
    ensure_main(&webview)?;
    Ok(AppInfo {
        lang: crate::i18n::get(),
        version: env!("CARGO_PKG_VERSION"),
        intro_seen: state.settings.lock().unwrap().intro_seen,
    })
}

#[tauri::command]
pub fn set_intro_seen(webview: Webview, state: State<'_, AppState>, seen: bool) -> CmdResult<()> {
    ensure_main(&webview)?;
    let s = {
        let mut g = state.settings.lock().unwrap();
        g.intro_seen = seen;
        g.clone()
    };
    display::save(&state.base_dir, &s).map_err(|e| crate::tr!("Ayarlar kaydedilemedi: {e}", "Could not save settings: {e}"))?;
    Ok(())
}

// ---------- Hız ----------

#[tauri::command]
pub fn speed(webview: Webview, state: State<'_, AppState>) -> CmdResult<f64> {
    ensure_main(&webview)?;
    Ok(state.speed())
}

/// Hız çarpanını ayarlar (2'nin kuvvetine yuvarlanır, ⅛×…16×), kaydeder ve uygulanan değeri döndürür.
/// Süren indirmede bir sonraki bekleme yeni hızla yapılır.
#[tauri::command]
pub fn set_speed(webview: Webview, state: State<'_, AppState>, factor: f64) -> CmdResult<f64> {
    ensure_main(&webview)?;
    let f = display::speed::normalize(factor);
    let s = {
        let mut g = state.settings.lock().unwrap();
        g.speed = Some(f);
        g.clone()
    };
    display::save(&state.base_dir, &s).map_err(|e| crate::tr!("Ayarlar kaydedilemedi: {e}", "Could not save settings: {e}"))?;
    Ok(f)
}

// ---------- 9GAG penceresinden gelen rapor ----------

const MAX_POST_JSON: usize = 1_000_000;

#[tauri::command]
pub fn ninegag_report(app: AppHandle, webview: Webview, state: State<'_, AppState>, payload: Report) -> CmdResult<()> {
    if webview.label() != window::LABEL {
        return Err(crate::tr!("izin yok", "not allowed"));
    }
    let from_9gag = webview
        .url()
        .ok()
        .and_then(|u| u.host_str().map(|h| h == "9gag.com" || h.ends_with(".9gag.com")))
        .unwrap_or(false);
    if !from_9gag {
        return Err(crate::tr!("izin yok", "not allowed"));
    }
    if let Some(p) = &payload.post {
        if serde_json::to_string(p).map(|s| s.len()).unwrap_or(usize::MAX) > MAX_POST_JSON {
            return Err(crate::tr!("rapor çok büyük", "report too large"));
        }
    }
    if let Some(v) = payload.logged_in {
        let mut g = state.login.lock().unwrap();
        if *g != Some(v) {
            *g = Some(v);
            drop(g);
            emit_login(&app, Some(v));
        }
    }
    if payload.kind != "status" {
        let _ = state.reports_tx.send(payload);
    }
    let _ = app.get_webview_window("main"); // ana pencere kapalıysa da sorun değil
    Ok(())
}
