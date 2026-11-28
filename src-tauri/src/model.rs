//! Döküm verisinin modeli. Bkz. docs/VERI_FORMATI.md

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

/// İndirilebilir kategoriler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Uploads,
    Saved,
    Upvotes,
    Downvotes,
    Comments,
}

impl Category {
    /// Varsayılan işlem sırası (docs/INDIRME_MANTIGI.md §7): küçükler önce, Upvotes en son.
    pub const ALL: [Category; 5] = [
        Category::Uploads,
        Category::Saved,
        Category::Downvotes,
        Category::Comments,
        Category::Upvotes,
    ];

    /// Exe yanında açılacak klasör adı.
    pub fn folder(self) -> &'static str {
        match self {
            Category::Uploads => "uploads",
            Category::Saved => "saved",
            Category::Upvotes => "upvotes",
            Category::Downvotes => "downvotes",
            Category::Comments => "comments",
        }
    }

    /// Dökümdeki `<h3>` başlığı.
    pub fn section_title(self) -> &'static str {
        match self {
            Category::Uploads => "Uploads",
            Category::Saved => "Saved",
            Category::Upvotes => "Upvotes",
            Category::Downvotes => "Downvotes",
            Category::Comments => "Comments",
        }
    }
}

/// Dökümdeki zaman damgası. Ham metin her zaman saklanır; parse edilemezse `parsed` boştur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Timestamp {
    pub raw: String,
    pub parsed: Option<NaiveDateTime>,
}

impl Timestamp {
    pub const FORMAT: &'static str = "%Y-%m-%d %H:%M:%S";

    pub fn parse(raw: &str) -> Self {
        let raw = raw.trim().to_string();
        let parsed = NaiveDateTime::parse_from_str(&raw, Self::FORMAT).ok();
        Timestamp { raw, parsed }
    }

    /// Dosya adında kullanılan `YYYY-MM-DD` kısmı. Parse edilemediyse `0000-00-00`.
    pub fn date_prefix(&self) -> String {
        match self.parsed {
            Some(t) => t.format("%Y-%m-%d").to_string(),
            None => "0000-00-00".to_string(),
        }
    }
}

/// Uploads / Saved / Upvotes / Downvotes satırı.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PostEntry {
    pub time: Timestamp,
    pub post_id: String,
    pub url: String,
    /// HTML entity'leri çözülmüş başlık. Boş olabilir.
    pub title: String,
}

/// Comments satırı. Yorum metni dökümde yok.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommentEntry {
    pub time: Timestamp,
    pub post_id: String,
    pub comment_id: String,
    pub url: String,
}

/// IP Addresses satırı.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IpEntry {
    pub ip: String,
    pub time: Timestamp,
}

/// Bütün döküm.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ExportData {
    /// Account tablosu, dosyadaki sırayla.
    pub account: Vec<(String, String)>,
    pub uploads: Vec<PostEntry>,
    pub saved: Vec<PostEntry>,
    pub upvotes: Vec<PostEntry>,
    pub downvotes: Vec<PostEntry>,
    pub comments: Vec<CommentEntry>,
    pub ip_addresses: Vec<IpEntry>,
    /// Bilinmeyen bölüm, bozuk satır vb. Program çökmez, burada toplanır.
    pub warnings: Vec<String>,
}

impl ExportData {
    /// Post tabanlı kategoriler için satırlar. Comments için `None`.
    pub fn posts(&self, c: Category) -> Option<&[PostEntry]> {
        match c {
            Category::Uploads => Some(&self.uploads),
            Category::Saved => Some(&self.saved),
            Category::Upvotes => Some(&self.upvotes),
            Category::Downvotes => Some(&self.downvotes),
            Category::Comments => None,
        }
    }

    /// Kategorideki satır sayısı (Comments için yorum sayısı).
    pub fn count(&self, c: Category) -> usize {
        match c {
            Category::Comments => self.comments.len(),
            other => self.posts(other).map_or(0, |p| p.len()),
        }
    }

    /// Account tablosunda bir anahtarın değeri.
    pub fn account_value(&self, key: &str) -> Option<&str> {
        self.account
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}
