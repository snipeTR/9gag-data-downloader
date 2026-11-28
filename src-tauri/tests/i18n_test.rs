//! Dil seçimi: mesajlar ve index.csv iki dilde. Tek test fonksiyonu (global dil durumu).

use indirici::i18n::{self, Lang};
use indirici::index_csv::{self, Appender, Row, Status};
use indirici::parser::{parse, ParseError};

fn row(id: &str, durum: Status) -> Row {
    Row {
        tarih: "2020-01-01 00:00:00".into(),
        post_id: id.into(),
        yorum_id: String::new(),
        baslik: String::new(),
        link: String::new(),
        durum,
        dosyalar: vec![],
        post_tarihi: String::new(),
        not: String::new(),
    }
}

#[test]
fn both_languages() {
    i18n::set(Lang::En);
    assert!(ParseError::NotAnExport.to_string().starts_with("This is not a 9GAG data export"));
    i18n::set(Lang::Tr);
    assert!(ParseError::NotAnExport.to_string().starts_with("Bu bir 9GAG veri dosyası değil"));
    assert!(parse("<p>x</p>").is_err());

    // index.csv: İngilizce yazılan dosya Türkçe arayüzle (ve tersi) okunabilmeli.
    let dir = tempfile::tempdir().unwrap();
    let p = index_csv::path_in(dir.path());
    i18n::set(Lang::En);
    Appender::open(&p).unwrap().append(&row("aEN0001", Status::NsfwGirisGerekli)).unwrap();
    i18n::set(Lang::Tr);
    Appender::open(&p).unwrap().append(&row("aTR0001", Status::Silinmis)).unwrap();
    let raw = std::fs::read_to_string(&p).unwrap();
    assert!(raw.contains("comment_id") && raw.contains("nsfw_login_required") && raw.contains("silinmis"));
    let m = index_csv::read_latest(&p).unwrap();
    assert_eq!(m["aEN0001"].durum, Status::NsfwGirisGerekli);
    assert_eq!(m["aTR0001"].durum, Status::Silinmis);
    i18n::set(Lang::En);
}
