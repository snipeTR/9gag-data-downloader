//! İndirme işçisi. Bkz. docs/INDIRME_MANTIGI.md, docs/WEBVIEW_DOGRULAMA.md §7–8.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};
use tokio::sync::mpsc;

use super::events::{emit, CatOzet, CatPlan, DlEvent};
use super::state::{AppState, Control, Mode, Report, WinOptions};
use super::window;
use crate::index_csv::{self, Appender, Row, Status};
use crate::model::{Category, ExportData, Timestamp};
use crate::ninegag::http::{download_media, DownloadError, HttpFetcher};
use crate::ninegag::page_json::post_info;
use crate::ninegag::{post_url, PostInfo, PostResult};

const BASE_DELAY_MS: u64 = 1000;
/// "10 dk bekle" sonrası ceza çarpanı üst sınırı (bekleme × ceza).
const MAX_PENALTY: u64 = 10;
const WEB_TIMEOUT: Duration = Duration::from_secs(45);
const BREAK_EVERY: usize = 500;
const BREAK_SECS: u64 = 60;
const MAX_CONSECUTIVE_ERRORS: u32 = 10;

pub struct JobSpec {
    pub categories: Vec<Category>,
    pub mode: Mode,
    pub retry_only: bool,
    pub opts: WinOptions,
}

/// Bir indirme birimi (post). Comments'te aynı posta yapılan yorumlar birleştirilir.
struct Item {
    post_id: String,
    tarih: Timestamp,
    baslik: String,
    link: String,
    comments: Vec<(String, String, String)>, // (yorum_id, link, tarih)
}

fn items_for(data: &ExportData, c: Category) -> Vec<Item> {
    match data.posts(c) {
        Some(posts) => posts
            .iter()
            .map(|p| Item {
                post_id: p.post_id.clone(),
                tarih: p.time.clone(),
                baslik: p.title.clone(),
                link: p.url.clone(),
                comments: vec![],
            })
            .collect(),
        None => {
            let mut order: Vec<Item> = Vec::new();
            let mut idx: HashMap<String, usize> = HashMap::new();
            for cm in &data.comments {
                let entry = (cm.comment_id.clone(), cm.url.clone(), cm.time.raw.clone());
                match idx.get(&cm.post_id) {
                    Some(&i) => order[i].comments.push(entry),
                    None => {
                        idx.insert(cm.post_id.clone(), order.len());
                        order.push(Item {
                            post_id: cm.post_id.clone(),
                            tarih: cm.time.clone(),
                            baslik: String::new(),
                            link: post_url(&cm.post_id),
                            comments: vec![entry],
                        });
                    }
                }
            }
            order
        }
    }
}

/// Kategori için işlenecek post sayısı (Comments'te benzersiz post).
pub fn unit_count(data: &ExportData, c: Category) -> usize {
    match c {
        Category::Comments => {
            let s: std::collections::HashSet<_> = data.comments.iter().map(|c| &c.post_id).collect();
            s.len()
        }
        other => data.count(other),
    }
}

enum Fetched {
    Result(PostResult),
    Cancelled,
}

struct Job {
    app: AppHandle,
    spec: JobSpec,
    data: Arc<ExportData>,
    base_dir: PathBuf,
    webview_dir: PathBuf,
    http: Arc<HttpFetcher>,
    ctl: mpsc::UnboundedReceiver<Control>,
    web: bool,
    /// Doğrulama sonrası "10 dk bekle" ile büyüyen ceza çarpanı (1…10).
    penalty: u64,
    challenges: u32,
    pause_login: bool,
    giris_bildirildi: bool,
    consecutive_errors: u32,
    fetched_count: usize,
}

pub async fn run(app: AppHandle, spec: JobSpec, data: Arc<ExportData>, ctl: mpsc::UnboundedReceiver<Control>) {
    let st = app.state::<AppState>();
    let mut job = Job {
        web: spec.mode == Mode::WebView,
        app: app.clone(),
        data,
        base_dir: st.base_dir.clone(),
        webview_dir: st.webview_dir.clone(),
        http: st.http.clone(),
        ctl,
        spec,
        penalty: 1,
        challenges: 0,
        pause_login: false,
        giris_bildirildi: false,
        consecutive_errors: 0,
        fetched_count: 0,
    };
    let reports = st.reports_rx.clone();
    drop(st);
    let mut rx = reports.lock_owned().await;
    let (ozet, iptal) = job.run_all(&mut rx).await;
    drop(rx);

    if let Some(w) = app.get_webview_window(window::LABEL) {
        window::apply_visibility(&w, job.spec.opts);
    }
    emit(&app, DlEvent::Bitti { ozet, iptal });
    *app.state::<AppState>().job.lock().unwrap() = None;
}

impl Job {
    async fn run_all(&mut self, rx: &mut mpsc::UnboundedReceiver<Report>) -> (Vec<CatOzet>, bool) {
        let cats: Vec<Category> = Category::ALL
            .iter()
            .copied()
            .filter(|c| self.spec.categories.contains(c))
            .collect();
        emit(
            &self.app,
            DlEvent::Basladi {
                kategoriler: cats.iter().map(|&c| CatPlan { key: c, toplam: unit_count(&self.data, c) }).collect(),
                web: self.web,
            },
        );
        if self.web {
            if let Err(e) = self.window() {
                emit(&self.app, DlEvent::Hata { mesaj: crate::tr!("9GAG penceresi açılamadı: {e}", "Could not open the 9GAG window: {e}") });
            }
        }

        let mut ozetler = Vec::new();
        for c in cats {
            let (ozet, cancelled) = self.run_category(c, rx).await;
            ozetler.push(ozet);
            emit(&self.app, DlEvent::KategoriBitti { key: c });
            if cancelled {
                return (ozetler, true);
            }
        }
        (ozetler, false)
    }

    fn window(&self) -> tauri::Result<tauri::WebviewWindow> {
        window::ensure(&self.app, &self.webview_dir, self.spec.opts)
    }

    async fn run_category(&mut self, c: Category, rx: &mut mpsc::UnboundedReceiver<Report>) -> (CatOzet, bool) {
        let mut ozet = CatOzet { key: Some(c), ..Default::default() };
        let dir = self.base_dir.join(c.folder());
        if let Err(e) = std::fs::create_dir_all(&dir) {
            let d = dir.display();
            emit(&self.app, DlEvent::Hata { mesaj: crate::tr!("{d} klasörü oluşturulamadı: {e}", "Could not create folder {d}: {e}") });
            return (ozet, false);
        }
        let idx_path = index_csv::path_in(&dir);
        let latest = index_csv::read_latest(&idx_path).unwrap_or_default();
        let mut appender = match Appender::open(&idx_path) {
            Ok(a) => a,
            Err(e) => {
                emit(&self.app, DlEvent::Hata { mesaj: crate::tr!("index.csv açılamadı: {e}", "Could not open index.csv: {e}") });
                return (ozet, false);
            }
        };
        emit(&self.app, DlEvent::KategoriBasladi { key: c });

        let items = items_for(&self.data, c);
        let toplam = items.len();
        for (i, item) in items.iter().enumerate() {
            // Atlama kararı (docs/INDIRME_MANTIGI.md §6).
            let prev = latest.get(&item.post_id);
            let skip = match prev {
                Some(r) if r.durum == Status::Indirildi && r.files_exist(&dir) => true,
                Some(r) if matches!(r.durum, Status::Silinmis | Status::MedyaYok) => true,
                Some(r) if r.durum.is_retryable() => false,
                Some(_) => self.spec.retry_only, // indirildi ama dosya yok
                None => self.spec.retry_only,
            };
            if skip {
                ozet.atlandi += 1;
                emit(&self.app, DlEvent::PostBitti {
                    key: c, post_id: item.post_id.clone(), durum: "atlandi".into(), dosyalar: vec![], not: String::new(),
                });
                continue;
            }

            // Post sınırında kontrol: iptal / giriş için duraklat.
            if !self.boundary_controls().await {
                return (ozet, true);
            }

            emit(&self.app, DlEvent::PostBasladi {
                key: c, post_id: item.post_id.clone(), baslik: item.baslik.clone(), sira: i + 1, toplam,
            });

            let Fetched::Result(result) = self.fetch(&item.post_id, rx).await else {
                return (ozet, true);
            };
            self.fetched_count += 1;
            let (durum, dosyalar, post_tarihi, not) = self.handle_result(result, item, &dir).await;

            match durum {
                Status::Indirildi => ozet.indirildi += 1,
                Status::Silinmis => ozet.silinmis += 1,
                Status::NsfwGirisGerekli => ozet.giris_gerekli += 1,
                Status::MedyaYok => ozet.medya_yok += 1,
                Status::Hata => ozet.hata += 1,
            }
            if durum.is_retryable() {
                ozet.yeniden_denenebilir += 1;
            }
            if durum == Status::Hata {
                self.consecutive_errors += 1;
            } else {
                self.consecutive_errors = 0;
            }

            let rows = rows_for(item, durum, &dosyalar, &post_tarihi, &not);
            for r in &rows {
                if let Err(e) = appender.append(r) {
                    emit(&self.app, DlEvent::Hata { mesaj: crate::tr!("index.csv yazılamadı: {e}", "Could not write index.csv: {e}") });
                }
            }
            emit(&self.app, DlEvent::PostBitti {
                key: c, post_id: item.post_id.clone(), durum: durum.as_str().into(), dosyalar, not,
            });

            if self.consecutive_errors >= MAX_CONSECUTIVE_ERRORS {
                self.consecutive_errors = 0;
                emit(&self.app, DlEvent::Duraklatildi { neden: "hatalar".into() });
                if !self.wait_resume().await {
                    return (ozet, true);
                }
            }

            // Kibar bekleme + uzun oturum molası.
            // Bekleme = (taban + rastgele 0–500 ms) × ceza / hız. Hız arayüzden anında değiştirilebilir.
            let jitter = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_millis() as u64 % 500).unwrap_or(0);
            if !self.pace((BASE_DELAY_MS + jitter) * self.penalty).await {
                return (ozet, true);
            }
            if self.fetched_count % BREAK_EVERY == 0 {
                if !self.sleep_cancellable(Duration::from_secs(BREAK_SECS), Some("mola")).await {
                    return (ozet, true);
                }
            }
        }
        (ozet, false)
    }

    /// İptal/duraklatma isteklerini işler. `false` → iptal.
    async fn boundary_controls(&mut self) -> bool {
        while let Ok(c) = self.ctl.try_recv() {
            match c {
                Control::Cancel => return false,
                Control::PauseForLogin => self.pause_login = true,
                Control::Resume | Control::RetryLater(_) => {}
            }
        }
        if self.pause_login {
            self.pause_login = false;
            match self.window() {
                Ok(w) => {
                    let _ = window::navigate(&w, "https://9gag.com/login");
                    window::present(&w);
                }
                Err(e) => emit(&self.app, DlEvent::Hata { mesaj: crate::tr!("9GAG penceresi açılamadı: {e}", "Could not open the 9GAG window: {e}") }),
            }
            emit(&self.app, DlEvent::Duraklatildi { neden: "giris".into() });
            if !self.wait_resume().await {
                return false;
            }
            if let Ok(w) = self.window() {
                window::apply_visibility(&w, self.spec.opts);
            }
        }
        true
    }

    /// Devam ya da İptal gelene kadar bekler. `false` → iptal.
    async fn wait_resume(&mut self) -> bool {
        loop {
            match self.ctl.recv().await {
                Some(Control::Resume) => {
                    emit(&self.app, DlEvent::DevamEdiyor);
                    return true;
                }
                Some(Control::Cancel) | None => return false,
                Some(_) => {}
            }
        }
    }

    /// Postlar arası bekleme: `base_ms / hız`. Hız her 200 ms'de yeniden okunur, böylece
    /// arayüzdeki +/− bekleme sırasında da hemen etkili olur. İptal → `false`.
    async fn pace(&mut self, base_ms: u64) -> bool {
        let start = Instant::now();
        loop {
            let speed = self.app.state::<AppState>().speed();
            let target = Duration::from_millis((base_ms as f64 / speed) as u64);
            let elapsed = start.elapsed();
            if elapsed >= target {
                return true;
            }
            let step = (target - elapsed).min(Duration::from_millis(200));
            tokio::select! {
                _ = tokio::time::sleep(step) => {}
                c = self.ctl.recv() => match c {
                    Some(Control::Cancel) | None => return false,
                    Some(Control::PauseForLogin) => self.pause_login = true,
                    Some(_) => {}
                }
            }
        }
    }

    /// Bekler; iptal gelirse `false`. Diğer komutlar saklanır.
    async fn sleep_cancellable(&mut self, d: Duration, neden: Option<&str>) -> bool {
        if let Some(n) = neden {
            emit(&self.app, DlEvent::Bekliyor { saniye: d.as_secs(), neden: n.into() });
        }
        let end = tokio::time::sleep(d);
        tokio::pin!(end);
        loop {
            tokio::select! {
                _ = &mut end => return true,
                c = self.ctl.recv() => match c {
                    Some(Control::Cancel) | None => return false,
                    Some(Control::PauseForLogin) => self.pause_login = true,
                    Some(Control::Resume) if neden.is_some() => return true, // "şimdi dene"
                    Some(_) => {}
                }
            }
        }
    }

    async fn fetch(&mut self, id: &str, rx: &mut mpsc::UnboundedReceiver<Report>) -> Fetched {
        if !self.web {
            let r = self.http.fetch_post(id).await;
            let switch = match &r {
                PostResult::Challenge => Some("dogrulama"),
                PostResult::Live(info) if info.nsfw_without_media() && self.spec.mode == Mode::Auto => Some("nsfw"),
                _ => None,
            };
            match switch {
                None => return Fetched::Result(r),
                Some(neden) => {
                    self.web = true;
                    emit(&self.app, DlEvent::ModDegisti { web: true, neden: neden.into() });
                }
            }
        }
        self.web_fetch(id, rx).await
    }

    /// 9GAG penceresinde postu açar ve raporu bekler. Doğrulama çıkarsa kullanıcı çözene kadar bekler.
    async fn web_fetch(&mut self, id: &str, rx: &mut mpsc::UnboundedReceiver<Report>) -> Fetched {
        let w = match self.window() {
            Ok(w) => w,
            Err(e) => return Fetched::Result(PostResult::Error(crate::tr!("9GAG penceresi açılamadı: {e}", "Could not open the 9GAG window: {e}"))),
        };
        // Bu post için doğrulama gösterildi mi? Yeniden denemelerde (Şimdi dene / 10 dk bekle) korunur;
        // böylece çözülünce pencere gizlenir ve "çözüldü" bildirilir.
        let mut challenge_on = false;
        'nav: loop {
            while rx.try_recv().is_ok() {} // eski raporları at
            if let Err(e) = window::navigate(&w, &post_url(id)) {
                return Fetched::Result(PostResult::Error(crate::tr!("yönlendirme hatası: {e}", "navigation error: {e}")));
            }
            // Bu yüklemede pencere öne getirildi mi? (10 dk bekledikten sonra tekrar çıkarsa yine gösterilir.)
            let mut presented = false;
            let deadline = Instant::now() + WEB_TIMEOUT;
            loop {
                let timeout = tokio::time::sleep_until(deadline.into());
                tokio::pin!(timeout);
                tokio::select! {
                    rep = rx.recv() => {
                        let Some(rep) = rep else {
                            return Fetched::Result(PostResult::Error(crate::tr!("rapor kanalı kapandı", "report channel closed")));
                        };
                        if rep.expected_id.as_deref() != Some(id) {
                            continue;
                        }
                        if rep.kind == "challenge" {
                            if !presented {
                                presented = true;
                                if !challenge_on {
                                    challenge_on = true;
                                    self.challenges += 1;
                                }
                                window::present(&w);
                                emit(&self.app, DlEvent::DogrulamaGerekli { url: post_url(id), sayi: self.challenges });
                            }
                            continue;
                        }
                        if challenge_on {
                            window::apply_visibility(&w, self.spec.opts);
                            emit(&self.app, DlEvent::DogrulamaCozuldu);
                        }
                        return Fetched::Result(report_to_result(&rep, id));
                    }
                    _ = &mut timeout, if !challenge_on => {
                        return Fetched::Result(PostResult::Error(crate::tr!("9GAG penceresi 45 sn içinde yanıt vermedi", "9GAG window did not respond within 45s")));
                    }
                    c = self.ctl.recv() => match c {
                        Some(Control::Cancel) | None => return Fetched::Cancelled,
                        Some(Control::RetryLater(min)) => {
                            window::apply_visibility(&w, self.spec.opts);
                            self.penalty = (self.penalty * 2).min(MAX_PENALTY);
                            if !self.sleep_cancellable(Duration::from_secs(min as u64 * 60), Some("dogrulama")).await {
                                return Fetched::Cancelled;
                            }
                            continue 'nav;
                        }
                        Some(Control::Resume) => {
                            if challenge_on {
                                continue 'nav;
                            }
                        }
                        Some(Control::PauseForLogin) => self.pause_login = true,
                    }
                }
            }
        }
    }

    /// Sonucu işler, medyayı indirir. (durum, dosyalar, post_tarihi, not)
    async fn handle_result(&mut self, r: PostResult, item: &Item, dir: &Path) -> (Status, Vec<String>, String, String) {
        match r {
            PostResult::NotFound => (Status::Silinmis, vec![], String::new(), "404".into()),
            PostResult::Challenge => (Status::Hata, vec![], String::new(), "dogrulama".into()),
            PostResult::Error(e) => (Status::Hata, vec![], String::new(), e),
            PostResult::Live(info) => {
                let pt = info.creation_string();
                if info.media.is_empty() {
                    if info.nsfw {
                        if self.app.state::<AppState>().login() == Some(true) {
                            return (Status::MedyaYok, vec![], pt, crate::tr!("nsfw, girişe rağmen medya yok", "nsfw, no media even when logged in"));
                        }
                        if !self.giris_bildirildi {
                            self.giris_bildirildi = true;
                            emit(&self.app, DlEvent::GirisGerekliIlk);
                        }
                        return (Status::NsfwGirisGerekli, vec![], pt, "nsfw".into());
                    }
                    return (Status::MedyaYok, vec![], pt, { let t = &info.post_type; crate::tr!("tip: {t}", "type: {t}") });
                }
                self.download_all(&info, item, dir, pt).await
            }
        }
    }

    async fn download_all(&mut self, info: &PostInfo, item: &Item, dir: &Path, pt: String) -> (Status, Vec<String>, String, String) {
        let multi = info.media.len() > 1;
        let mut files = Vec::new();
        let mut errors = Vec::new();
        let app = self.app.clone();
        let mut last_emit = Instant::now() - Duration::from_secs(1);
        for (n, m) in info.media.iter().enumerate() {
            let suffix = if multi { format!("_{}", n + 1) } else { String::new() };
            let base = dir.join(format!("{}_{}{}", item.tarih.date_prefix(), info.id, suffix));
            let res = download_media(self.http.client(), &m.url, &base, |got, total| {
                if last_emit.elapsed() >= Duration::from_millis(150) || total == Some(got) {
                    last_emit = Instant::now();
                    emit(&app, DlEvent::Bayt { indirilen: got, toplam: total });
                }
            })
            .await;
            match res {
                Ok(p) => files.push(p.file_name().unwrap().to_string_lossy().into_owned()),
                Err(DownloadError::Challenge) => errors.push(crate::tr!("cdn_dogrulama: medya sunucusu doğrulama istedi", "cdn_challenge: media server asked for verification")),
                Err(e) => errors.push(e.to_string()),
            }
        }
        if errors.is_empty() {
            (Status::Indirildi, files, pt, String::new())
        } else {
            (Status::Hata, files, pt, errors.join(" | "))
        }
    }
}

/// 9GAG penceresi raporunu sonuca çevirir (gelen veri güvenilmez: id ve medya adresleri doğrulanır).
fn report_to_result(rep: &Report, id: &str) -> PostResult {
    match rep.kind.as_str() {
        "post" => match rep.post.as_ref().and_then(post_info) {
            Some(info) if info.id == id => PostResult::Live(info),
            Some(info) => {
                let got = info.id;
                PostResult::Error(crate::tr!("beklenmeyen post: {got}", "unexpected post: {got}"))
            }
            None => PostResult::Error(crate::tr!("rapordaki post verisi geçersiz", "invalid post data in report")),
        },
        "not_found" => PostResult::NotFound,
        "unknown" => {
            let t = rep.title.clone().unwrap_or_default();
            PostResult::Error(crate::tr!("sayfa tanınmadı: {t}", "page not recognized: {t}"))
        },
        other => PostResult::Error(crate::tr!("beklenmeyen rapor: {other}", "unexpected report: {other}")),
    }
}

fn rows_for(item: &Item, durum: Status, files: &[String], post_tarihi: &str, not: &str) -> Vec<Row> {
    let base = Row {
        tarih: item.tarih.raw.clone(),
        post_id: item.post_id.clone(),
        yorum_id: String::new(),
        baslik: item.baslik.clone(),
        link: item.link.clone(),
        durum,
        dosyalar: files.to_vec(),
        post_tarihi: post_tarihi.to_string(),
        not: not.to_string(),
    };
    if item.comments.is_empty() {
        return vec![base];
    }
    item.comments
        .iter()
        .map(|(cid, link, t)| Row { yorum_id: cid.clone(), link: link.clone(), tarih: t.clone(), ..base.clone() })
        .collect()
}
