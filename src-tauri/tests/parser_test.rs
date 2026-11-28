use std::path::PathBuf;

use indirici::model::Category;
use indirici::parser::{parse, ParseError};

fn fixture() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/ornek.html")).unwrap()
}

/// Gerçek döküm: proje kökünde `Your 9GAG data.html`. Yoksa testler atlanır.
pub fn real_export_path() -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Your 9GAG data.html");
    p.exists().then_some(p)
}

#[test]
fn fixture_counts() {
    let d = parse(&fixture()).unwrap();
    assert_eq!(d.account.len(), 13);
    assert_eq!(d.count(Category::Uploads), 2);
    assert_eq!(d.count(Category::Saved), 1);
    assert_eq!(d.count(Category::Upvotes), 3);
    assert_eq!(d.count(Category::Downvotes), 0);
    assert_eq!(d.count(Category::Comments), 2);
    assert_eq!(d.ip_addresses.len(), 2);
    assert!(d.warnings.is_empty(), "uyarı beklenmiyordu: {:?}", d.warnings);
}

#[test]
fn fixture_fields() {
    let d = parse(&fixture()).unwrap();

    assert_eq!(d.account_value("Username"), Some("sahte_kullanici"));
    assert_eq!(d.account_value("Status"), Some(""));
    assert_eq!(d.account_value("Birthday"), Some("N/A"));
    assert_eq!(d.account_value("Bio"), Some("it's a fake bio"));

    let u = &d.uploads[0];
    assert_eq!(u.post_id, "aAAAAA1");
    assert_eq!(u.url, "https://9gag.com/gag/aAAAAA1");
    assert_eq!(u.title, "Turkey\u{2019}s test & title\u{2026}");
    assert_eq!(u.time.raw, "2020-03-01 10:00:01");
    assert_eq!(u.time.date_prefix(), "2020-03-01");

    assert_eq!(d.saved[0].title, "\"Quoted\" title");
    assert_eq!(d.upvotes[1].title, "");
    // Bozuk tarih: satır kalır, parsed boş.
    assert_eq!(d.upvotes[2].time.parsed, None);
    assert_eq!(d.upvotes[2].time.raw, "not-a-date");
    assert_eq!(d.upvotes[2].time.date_prefix(), "0000-00-00");

    let c = &d.comments[0];
    assert_eq!(c.post_id, "aDDDDD1");
    assert_eq!(c.comment_id, "c_100000000000000001");
    assert_eq!(c.url, "https://9gag.com/gag/aDDDDD1#cs_comment_id=c_100000000000000001");

    assert_eq!(d.ip_addresses[1].ip, "198.51.100.20");
}

#[test]
fn bom_is_tolerated() {
    let html = format!("\u{feff}{}", fixture());
    assert_eq!(parse(&html).unwrap().count(Category::Uploads), 2);
}

#[test]
fn not_an_export() {
    assert_eq!(
        parse("<html><body><h1>Hello</h1><p>nope</p></body></html>").unwrap_err(),
        ParseError::NotAnExport
    );
    assert_eq!(parse("").unwrap_err(), ParseError::NotAnExport);
}

#[test]
fn unknown_section_warns() {
    let html = fixture().replace(
        "<h3>Recommendation System Data</h3>",
        "<h3>Brand New</h3><table><tr><td>x</td></tr></table><h3>Recommendation System Data</h3>",
    );
    let d = parse(&html).unwrap();
    assert!(d.warnings.iter().any(|w| w.contains("Brand New")));
}

#[test]
fn real_export_counts() {
    let Some(path) = real_export_path() else {
        eprintln!("gerçek döküm yok, atlandı");
        return;
    };
    // Kişisel sayılar repoda tutulmaz: sadece genel kurallar kontrol edilir.
    let d = parse(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(!d.account.is_empty());
    assert!(Category::ALL.iter().any(|&c| d.count(c) > 0));
    assert!(d.warnings.is_empty(), "uyarılar: {:?}", d.warnings);

    for c in [Category::Uploads, Category::Saved, Category::Upvotes, Category::Downvotes] {
        for p in d.posts(c).unwrap() {
            assert_eq!(p.post_id.len(), 7, "{}", p.url);
            assert!(p.time.parsed.is_some(), "{}", p.time.raw);
        }
    }
    for c in &d.comments {
        assert!(c.comment_id.starts_with("c_"), "{}", c.url);
        assert!(c.time.parsed.is_some(), "{}", c.time.raw);
    }
}
