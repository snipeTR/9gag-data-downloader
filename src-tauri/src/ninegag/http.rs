//! HttpFetcher: post sayfasını `reqwest` ile çeker; medya dosyalarını indirir.
//! Bkz. docs/INDIRME_MANTIGI.md §1, §3, §5.

use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::StreamExt;
use reqwest::header::{CONTENT_LENGTH, CONTENT_TYPE};
use tokio::io::AsyncWriteExt;

use super::classify::{classify, PageClass};
use super::page_json::post_info;
use super::{post_url, PostResult};
use crate::media_check::{self, Sniff, SNIFF_LEN};

pub const USER_AGENT: &str = concat!(
    "9gag-veri-indirici/",
    env!("CARGO_PKG_VERSION"),
    " (personal archive tool; Windows)"
);

const RETRIES: u32 = 3;

pub struct HttpFetcher {
    client: reqwest::Client,
}

impl HttpFetcher {
    pub fn new() -> Result<Self, reqwest::Error> {
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .cookie_store(true)
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(120))
            .build()?;
        Ok(HttpFetcher { client })
    }

    pub fn client(&self) -> &reqwest::Client {
        &self.client
    }

    /// Post sayfasını çeker ve sınıflandırır. 429/5xx/ağ hatasında artan beklemeyle tekrar dener.
    pub async fn fetch_post(&self, id: &str) -> PostResult {
        let url = post_url(id);
        let mut last_err = String::new();
        for attempt in 0..=RETRIES {
            if attempt > 0 {
                tokio::time::sleep(Duration::from_secs(2u64.pow(attempt))).await;
            }
            let resp = match self.client.get(&url).send().await {
                Ok(r) => r,
                Err(e) => {
                    last_err = crate::tr!("ağ hatası: {e}", "network error: {e}");
                    continue;
                }
            };
            let status = resp.status().as_u16();
            let headers = resp.headers().clone();
            let body = match resp.text().await {
                Ok(b) => b,
                Err(e) => {
                    last_err = crate::tr!("yanıt okunamadı: {e}", "could not read response: {e}");
                    continue;
                }
            };
            let header = |k: &str| headers.get(k).and_then(|v| v.to_str().ok()).map(String::from);
            match classify(status, header, &body) {
                PageClass::Post(p) => {
                    return match post_info(&p) {
                        Some(info) if info.id == id => PostResult::Live(info),
                        Some(info) => {
                            let got = info.id;
                            PostResult::Error(crate::tr!("beklenmeyen post: {got}", "unexpected post: {got}"))
                        }
                        None => PostResult::Error(crate::tr!("post verisinde id yok", "post data has no id")),
                    }
                }
                PageClass::NotFound => return PostResult::NotFound,
                PageClass::Challenge => return PostResult::Challenge,
                PageClass::RateLimited(ra) => {
                    let wait = ra.unwrap_or(Duration::from_secs(30)).min(Duration::from_secs(300));
                    let s = wait.as_secs();
                    last_err = crate::tr!("çok fazla istek (429), {s} sn beklendi", "too many requests (429), waited {s}s");
                    tokio::time::sleep(wait).await;
                }
                PageClass::Temporary(e) => last_err = e,
                PageClass::Error(e) => return PostResult::Error(e),
            }
        }
        PostResult::Error(last_err)
    }
}

#[derive(Debug)]
pub enum DownloadError {
    /// CDN HTML/doğrulama döndürdü. Dosya kaydedilmedi.
    Challenge,
    Other(String),
}

impl std::fmt::Display for DownloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DownloadError::Challenge => f.write_str(&crate::tr!("medya sunucusu doğrulama/HTML döndürdü", "media server returned a challenge/HTML")),
            DownloadError::Other(e) => f.write_str(e),
        }
    }
}

/// Bir medya dosyasını indirir. `base` uzantısız hedef yoldur; uzantı içerikten belirlenir.
/// Önce `.part` dosyasına yazar, Content-Type + magic bytes + uzunluk doğrulanınca yeniden adlandırır.
/// `progress(indirilen, toplam)` çağrılır.
pub async fn download_media(
    client: &reqwest::Client,
    url: &str,
    base: &Path,
    mut progress: impl FnMut(u64, Option<u64>),
) -> Result<PathBuf, DownloadError> {
    let mut last = String::new();
    for attempt in 0..=RETRIES {
        if attempt > 0 {
            tokio::time::sleep(Duration::from_secs(2u64.pow(attempt))).await;
        }
        match try_download(client, url, base, &mut progress).await {
            Ok(p) => return Ok(p),
            Err(Attempt::Fatal(e)) => return Err(e),
            Err(Attempt::Retry(e)) => last = e,
        }
    }
    Err(DownloadError::Other(last))
}

enum Attempt {
    Fatal(DownloadError),
    Retry(String),
}

async fn try_download(
    client: &reqwest::Client,
    url: &str,
    base: &Path,
    progress: &mut impl FnMut(u64, Option<u64>),
) -> Result<PathBuf, Attempt> {
    let resp = client.get(url).send().await.map_err(|e| Attempt::Retry(crate::tr!("ağ hatası: {e}", "network error: {e}")))?;
    let status = resp.status();
    if status.as_u16() == 429 || status.is_server_error() {
        return Err(Attempt::Retry(format!("HTTP {status}")));
    }
    let ct = resp.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).map(String::from);
    if media_check::content_type_is_html(ct.as_deref()) {
        return Err(Attempt::Fatal(DownloadError::Challenge));
    }
    if !status.is_success() {
        return Err(Attempt::Fatal(DownloadError::Other(format!("HTTP {status}"))));
    }
    if media_check::content_type_is_media(ct.as_deref()) == Some(false) {
        let ct = ct.unwrap_or_default();
        return Err(Attempt::Fatal(DownloadError::Other(crate::tr!(
            "medya değil (Content-Type: {ct})",
            "not media (Content-Type: {ct})"
        ))));
    }
    let total = resp
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok());

    let part = base.with_extension("part");
    let mut file = tokio::fs::File::create(&part)
        .await
        .map_err(|e| Attempt::Fatal(DownloadError::Other(crate::tr!("dosya açılamadı: {e}", "could not open file: {e}"))))?;

    let result: Result<(u64, Option<Sniff>), Attempt> = async {
        let mut stream = resp.bytes_stream();
        let mut head: Vec<u8> = Vec::with_capacity(SNIFF_LEN);
        let mut sniffed: Option<Sniff> = None;
        let mut written = 0u64;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| Attempt::Retry(crate::tr!("indirme kesildi: {e}", "download interrupted: {e}")))?;
            if sniffed.is_none() {
                head.extend_from_slice(&chunk[..chunk.len().min(SNIFF_LEN - head.len().min(SNIFF_LEN))]);
                if head.len() >= SNIFF_LEN {
                    let s = media_check::sniff(&head);
                    if s == Sniff::Html {
                        return Err(Attempt::Fatal(DownloadError::Challenge));
                    }
                    sniffed = Some(s);
                }
            }
            file.write_all(&chunk)
                .await
                .map_err(|e| Attempt::Fatal(DownloadError::Other(crate::tr!("diske yazılamadı: {e}", "could not write to disk: {e}"))))?;
            written += chunk.len() as u64;
            progress(written, total);
        }
        if sniffed.is_none() {
            sniffed = Some(media_check::sniff(&head));
        }
        Ok((written, sniffed))
    }
    .await;

    let _ = file.flush().await;
    drop(file);

    let cleanup = |e: Attempt| {
        let _ = std::fs::remove_file(&part);
        e
    };
    let (written, sniffed) = result.map_err(cleanup)?;
    if let Some(t) = total {
        if t != written {
            return Err(cleanup(Attempt::Retry(crate::tr!("eksik indirme ({written}/{t} bayt)", "incomplete download ({written}/{t} bytes)"))));
        }
    }
    let format = match sniffed {
        Some(Sniff::Media(f)) => f,
        Some(Sniff::Html) => return Err(cleanup(Attempt::Fatal(DownloadError::Challenge))),
        _ => return Err(cleanup(Attempt::Fatal(DownloadError::Other(crate::tr!("tanınmayan dosya biçimi", "unrecognized file format"))))),
    };
    let final_path = base.with_extension(format.extension());
    if final_path.exists() {
        let _ = std::fs::remove_file(&final_path);
    }
    std::fs::rename(&part, &final_path)
        .map_err(|e| cleanup(Attempt::Fatal(DownloadError::Other(crate::tr!("yeniden adlandırılamadı: {e}", "could not rename: {e}")))))?;
    Ok(final_path)
}
