//! Kategori klasöründeki `index.csv`: hangi post indirildi, silinmiş, giriş istiyor.
//! Bkz. docs/INDIRME_MANTIGI.md §6.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;

pub const FILE_NAME: &str = "index.csv";
const HEADER_TR: [&str; 9] = [
    "tarih", "post_id", "yorum_id", "baslik", "link", "durum", "dosyalar", "post_tarihi", "not",
];
const HEADER_EN: [&str; 9] = [
    "date", "post_id", "comment_id", "title", "link", "status", "files", "post_date", "note",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Indirildi,
    Silinmis,
    Hata,
    NsfwGirisGerekli,
    MedyaYok,
}

impl Status {
    /// Sabit iç anahtar (olaylarda ve arayüzde kullanılır; dile göre değişmez).
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Indirildi => "indirildi",
            Status::Silinmis => "silinmis",
            Status::Hata => "hata",
            Status::NsfwGirisGerekli => "nsfw_giris_gerekli",
            Status::MedyaYok => "medya_yok",
        }
    }

    /// index.csv'ye yazılan değer (arayüz diline göre).
    pub fn label(self) -> &'static str {
        if crate::i18n::is_tr() {
            return self.as_str();
        }
        match self {
            Status::Indirildi => "downloaded",
            Status::Silinmis => "deleted",
            Status::Hata => "error",
            Status::NsfwGirisGerekli => "nsfw_login_required",
            Status::MedyaYok => "no_media",
        }
    }

    /// Türkçe ve İngilizce değerlerin ikisini de okur.
    pub fn parse(s: &str) -> Option<Status> {
        Some(match s.trim() {
            "indirildi" | "downloaded" => Status::Indirildi,
            "silinmis" | "deleted" => Status::Silinmis,
            "hata" | "error" => Status::Hata,
            "nsfw_giris_gerekli" | "nsfw_login_required" => Status::NsfwGirisGerekli,
            "medya_yok" | "no_media" => Status::MedyaYok,
            _ => return None,
        })
    }

    /// "Hataları / giriş isteyenleri yeniden dene" kapsamında mı?
    pub fn is_retryable(self) -> bool {
        matches!(self, Status::Hata | Status::NsfwGirisGerekli)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub tarih: String,
    pub post_id: String,
    pub yorum_id: String,
    pub baslik: String,
    pub link: String,
    pub durum: Status,
    pub dosyalar: Vec<String>,
    pub post_tarihi: String,
    pub not: String,
}

impl Row {
    fn to_record(&self) -> [String; 9] {
        [
            self.tarih.clone(),
            self.post_id.clone(),
            self.yorum_id.clone(),
            self.baslik.clone(),
            self.link.clone(),
            self.durum.label().to_string(),
            self.dosyalar.join(";"),
            self.post_tarihi.clone(),
            self.not.clone(),
        ]
    }

    /// Kayıtlı bütün dosyalar klasörde duruyor mu?
    pub fn files_exist(&self, dir: &Path) -> bool {
        !self.dosyalar.is_empty() && self.dosyalar.iter().all(|f| dir.join(f).is_file())
    }
}

pub fn path_in(dir: &Path) -> PathBuf {
    dir.join(FILE_NAME)
}

/// Her post için **son** satırı döndürür. Dosya yoksa boş harita.
pub fn read_latest(path: &Path) -> io::Result<HashMap<String, Row>> {
    let mut map = HashMap::new();
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(map),
        Err(e) => return Err(e),
    };
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(text.as_bytes());
    for rec in rdr.records() {
        let Ok(rec) = rec else { continue };
        let get = |i: usize| rec.get(i).unwrap_or("").to_string();
        let Some(durum) = Status::parse(&get(5)) else { continue };
        let post_id = get(1);
        if post_id.is_empty() {
            continue;
        }
        let dosyalar = get(6)
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        map.insert(
            post_id.clone(),
            Row {
                tarih: get(0),
                post_id,
                yorum_id: get(2),
                baslik: get(3),
                link: get(4),
                durum,
                dosyalar,
                post_tarihi: get(7),
                not: get(8),
            },
        );
    }
    Ok(map)
}

/// `index.csv`'ye satır ekleyen yazıcı. Her satırdan sonra diske yazar.
pub struct Appender {
    file: File,
}

impl Appender {
    pub fn open(path: &Path) -> io::Result<Self> {
        let is_new = fs::metadata(path).map(|m| m.len() == 0).unwrap_or(true);
        let mut file = OpenOptions::new().create(true).append(true).open(path)?;
        if is_new {
            // Excel'in UTF-8 olarak açması için BOM.
            file.write_all("\u{feff}".as_bytes())?;
            let header = if crate::i18n::is_tr() { HEADER_TR } else { HEADER_EN };
            file.write_all(&encode(&header.map(String::from))?)?;
            file.flush()?;
        }
        Ok(Appender { file })
    }

    pub fn append(&mut self, row: &Row) -> io::Result<()> {
        self.file.write_all(&encode(&row.to_record())?)?;
        self.file.flush()?;
        self.file.sync_data()
    }
}

fn encode(fields: &[String; 9]) -> io::Result<Vec<u8>> {
    let mut w = csv::WriterBuilder::new()
        .has_headers(false)
        .terminator(csv::Terminator::CRLF)
        .from_writer(Vec::new());
    w.write_record(fields).map_err(io::Error::other)?;
    w.into_inner().map_err(|e| io::Error::other(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, durum: Status, files: &[&str]) -> Row {
        Row {
            tarih: "2026-01-02 03:04:05".into(),
            post_id: id.into(),
            yorum_id: String::new(),
            baslik: "Başlık, \"tırnaklı\"".into(),
            link: format!("https://9gag.com/gag/{id}"),
            durum,
            dosyalar: files.iter().map(|s| s.to_string()).collect(),
            post_tarihi: String::new(),
            not: String::new(),
        }
    }

    #[test]
    fn roundtrip_last_row_wins() {
        let dir = tempfile::tempdir().unwrap();
        let p = path_in(dir.path());
        {
            let mut a = Appender::open(&p).unwrap();
            a.append(&row("aAAAAA1", Status::Hata, &[])).unwrap();
            a.append(&row("aBBBBB1", Status::Silinmis, &[])).unwrap();
        }
        {
            let mut a = Appender::open(&p).unwrap(); // başlık tekrar yazılmamalı
            a.append(&row("aAAAAA1", Status::Indirildi, &["x.jpg", "y.mp4"])).unwrap();
        }
        let raw = fs::read_to_string(&p).unwrap();
        assert!(raw.starts_with('\u{feff}'));
        assert_eq!(raw.matches("post_id").count(), 1);

        let m = read_latest(&p).unwrap();
        assert_eq!(m.len(), 2);
        assert_eq!(m["aAAAAA1"].durum, Status::Indirildi);
        assert_eq!(m["aAAAAA1"].dosyalar, vec!["x.jpg", "y.mp4"]);
        assert_eq!(m["aAAAAA1"].baslik, "Başlık, \"tırnaklı\"");
        assert_eq!(m["aBBBBB1"].durum, Status::Silinmis);
    }

    #[test]
    fn missing_file_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        assert!(read_latest(&path_in(dir.path())).unwrap().is_empty());
    }
}
