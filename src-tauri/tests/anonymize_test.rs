use std::path::PathBuf;

use indirici::anonymize::{anonymize, anonymize_file, output_path_for, AnonError, KEEP_KEYS, REDACTED};
use indirici::model::Category;
use indirici::parser::parse;

fn fixture() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/ornek.html")).unwrap()
}

#[test]
fn redacts_account_and_ips() {
    let r = anonymize(&fixture()).unwrap();
    let d = parse(&r.html).unwrap();

    for (k, v) in &d.account {
        if KEEP_KEYS.contains(&k.as_str()) {
            assert_ne!(v, REDACTED, "{k} korunmalıydı");
        } else {
            assert_eq!(v, REDACTED, "{k} temizlenmeliydi");
        }
    }
    // Bilinmeyen yeni alan da temizlenir.
    assert_eq!(d.account_value("Some Future Field"), Some(REDACTED));
    assert_eq!(d.account_value("Creation"), Some("2015-01-02 03:04:05"));
    assert_eq!(d.account_value("Facebook login"), Some("Connected"));

    assert!(d.ip_addresses.is_empty());
    assert_eq!(r.removed_ip_rows, 2);
    assert!(r.redacted_keys.contains(&"Email".to_string()));
}

#[test]
fn content_is_unchanged() {
    let src = fixture();
    let a = parse(&src).unwrap();
    let r = anonymize(&src).unwrap();
    let b = parse(&r.html).unwrap();
    for c in Category::ALL {
        assert_eq!(a.count(c), b.count(c));
    }
    assert_eq!(a.uploads, b.uploads);
    assert_eq!(a.comments, b.comments);
}

#[test]
fn secrets_do_not_leak() {
    let r = anonymize(&fixture()).unwrap();
    for s in ["sahte.kisi@example.com", "11112222", "Sahte Kisi", "192.0.2.10", "198.51.100.20", "Ornekistan", "fake bio", "gizli deger"] {
        assert!(!r.html.contains(s), "{s} sızdı");
    }
}

#[test]
fn username_in_title_is_a_warning_not_error() {
    let r = anonymize(&fixture()).unwrap();
    // "Hello from sahte_kullanici" upload başlığı korunur, uyarı verilir.
    assert!(r.html.contains("Hello from sahte_kullanici"));
    assert_eq!(r.warnings.len(), 1, "{:?}", r.warnings);
}

#[test]
fn output_path() {
    assert_eq!(
        output_path_for(&PathBuf::from(r"C:\x\Your 9GAG data.html")),
        PathBuf::from(r"C:\x\Your 9GAG data_anon.html")
    );
}

#[test]
fn file_roundtrip_and_no_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("Your 9GAG data.html");
    std::fs::write(&input, fixture()).unwrap();

    let rep = anonymize_file(&input, false).unwrap();
    assert!(rep.output_path.exists());
    assert_eq!(std::fs::read_to_string(&input).unwrap(), fixture(), "orijinal değişmemeli");

    assert!(matches!(anonymize_file(&input, false), Err(AnonError::OutputExists(_))));
    assert!(anonymize_file(&input, true).is_ok());
}

#[test]
fn not_an_export_is_rejected() {
    assert!(matches!(anonymize("<html><p>x</p></html>"), Err(AnonError::Parse(_))));
}

#[test]
fn real_export() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Your 9GAG data.html");
    if !p.exists() {
        eprintln!("gerçek döküm yok, atlandı");
        return;
    }
    let src = std::fs::read_to_string(&p).unwrap();
    let orig = parse(&src).unwrap();
    let r = anonymize(&src).unwrap();
    let d = parse(&r.html).unwrap();
    assert!(d.ip_addresses.is_empty());
    for c in Category::ALL {
        assert_eq!(orig.count(c), d.count(c));
    }
    for key in ["Email", "Username", "Account ID", "Full name"] {
        if let Some(v) = orig.account_value(key) {
            if v.len() >= 4 && v != "N/A" {
                assert_eq!(d.account_value(key), Some(REDACTED));
            }
        }
    }
    for ip in &orig.ip_addresses {
        assert!(!r.html.contains(&ip.ip), "IP sızdı");
    }
    eprintln!("uyarılar: {}", r.warnings.len());
}
