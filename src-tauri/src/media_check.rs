//! İndirilen içeriğin gerçekten resim/video olduğunu doğrulama.
//! Bkz. docs/INDIRME_MANTIGI.md §3 "İçerik doğrulama".

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaFormat {
    Jpeg,
    Png,
    Gif,
    Webp,
    Mp4,
    Webm,
}

impl MediaFormat {
    pub fn extension(self) -> &'static str {
        match self {
            MediaFormat::Jpeg => "jpg",
            MediaFormat::Png => "png",
            MediaFormat::Gif => "gif",
            MediaFormat::Webp => "webp",
            MediaFormat::Mp4 => "mp4",
            MediaFormat::Webm => "webm",
        }
    }
}

/// Sniff sonucu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sniff {
    Media(MediaFormat),
    /// HTML (ör. doğrulama sayfası). Asla medya diye kaydedilmez.
    Html,
    /// Tanınmayan / yetersiz veri.
    Unknown,
}

/// Sniff için gereken en az bayt sayısı.
pub const SNIFF_LEN: usize = 16;

/// İlk baytlara bakarak biçimi bulur.
pub fn sniff(b: &[u8]) -> Sniff {
    let trimmed = {
        let start = b.iter().position(|c| !c.is_ascii_whitespace()).unwrap_or(b.len());
        &b[start..]
    };
    if trimmed.first() == Some(&b'<') {
        return Sniff::Html;
    }
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Sniff::Media(MediaFormat::Jpeg);
    }
    if b.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Sniff::Media(MediaFormat::Png);
    }
    if b.starts_with(b"GIF8") {
        return Sniff::Media(MediaFormat::Gif);
    }
    if b.len() >= 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        return Sniff::Media(MediaFormat::Webp);
    }
    if b.len() >= 8 && &b[4..8] == b"ftyp" {
        return Sniff::Media(MediaFormat::Mp4);
    }
    if b.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return Sniff::Media(MediaFormat::Webm);
    }
    Sniff::Unknown
}

/// Content-Type başlığı medya mı? (`image/*`, `video/*`). Başlık yoksa `None`.
pub fn content_type_is_media(ct: Option<&str>) -> Option<bool> {
    let ct = ct?.trim().to_ascii_lowercase();
    Some(ct.starts_with("image/") || ct.starts_with("video/"))
}

/// Content-Type HTML mi?
pub fn content_type_is_html(ct: Option<&str>) -> bool {
    ct.map(|c| c.to_ascii_lowercase().contains("text/html"))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 0]), Sniff::Media(MediaFormat::Jpeg));
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\n0000"), Sniff::Media(MediaFormat::Png));
        assert_eq!(sniff(b"GIF89a"), Sniff::Media(MediaFormat::Gif));
        assert_eq!(sniff(b"RIFF\x10\0\0\0WEBPVP8 "), Sniff::Media(MediaFormat::Webp));
        assert_eq!(sniff(b"\0\0\0\x20ftypisom0000"), Sniff::Media(MediaFormat::Mp4));
        assert_eq!(sniff(&[0x1A, 0x45, 0xDF, 0xA3, 1, 2]), Sniff::Media(MediaFormat::Webm));
    }

    #[test]
    fn html_is_rejected() {
        assert_eq!(sniff(b"<!DOCTYPE html><html>"), Sniff::Html);
        assert_eq!(sniff(b"\r\n  <html>"), Sniff::Html);
        assert_eq!(sniff(b"hello world....."), Sniff::Unknown);
        assert_eq!(sniff(b""), Sniff::Unknown);
    }

    #[test]
    fn content_types() {
        assert_eq!(content_type_is_media(Some("image/jpeg")), Some(true));
        assert_eq!(content_type_is_media(Some("video/mp4")), Some(true));
        assert_eq!(content_type_is_media(Some("text/html; charset=utf-8")), Some(false));
        assert_eq!(content_type_is_media(None), None);
        assert!(content_type_is_html(Some("text/html; charset=UTF-8")));
    }
}
