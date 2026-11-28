//! 9GAG'den post bilgisi alma ve medya indirme.

pub mod classify;
pub mod http;
pub mod page_json;

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    Image,
    Video,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MediaRef {
    pub url: String,
    pub kind: MediaKind,
}

/// Sayfadan çıkarılan post bilgisi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PostInfo {
    pub id: String,
    pub title: String,
    pub post_type: String,
    pub nsfw: bool,
    /// UNIX saniye (UTC).
    pub creation_ts: Option<i64>,
    pub media: Vec<MediaRef>,
}

impl PostInfo {
    /// NSFW ve indirilebilir medya yok → büyük ihtimalle giriş gerekiyor.
    pub fn nsfw_without_media(&self) -> bool {
        self.nsfw && self.media.is_empty()
    }

    /// `post_tarihi` sütunu için `YYYY-MM-DD HH:MM:SS` (UTC).
    pub fn creation_string(&self) -> String {
        self.creation_ts
            .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
            .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_default()
    }
}

/// Bir post için getirme sonucu.
#[derive(Debug, Clone, PartialEq)]
pub enum PostResult {
    /// Post yayında. Medya listesi boş olabilir (NSFW ise ayrıca bakılır).
    Live(PostInfo),
    NotFound,
    /// Bot doğrulaması istendi.
    Challenge,
    Error(String),
}

pub fn post_url(id: &str) -> String {
    format!("https://9gag.com/gag/{id}")
}
