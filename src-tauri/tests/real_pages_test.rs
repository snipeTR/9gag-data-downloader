//! Kaydedilmiş gerçek 9GAG sayfalarıyla doğrulama. Sayfalar kişisel olabileceği için repoda yok:
//! `NINEGAG_SAMPLE_DIR` ortam değişkeni bir klasörü gösteriyorsa çalışır, yoksa atlanır.
//! Dosya adı biçimi: `<Tip>_<nsfw>_<postId>.html` (ör. `Photo_0_aXXXXXX.html`) ve `404.html`.

use indirici::ninegag::classify::{classify, PageClass};
use indirici::ninegag::page_json::post_info;
use indirici::ninegag::MediaKind;

#[test]
fn real_pages() {
    let Some(dir) = std::env::var_os("NINEGAG_SAMPLE_DIR") else {
        eprintln!("NINEGAG_SAMPLE_DIR yok, atlandı");
        return;
    };
    let mut n = 0;
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        let name = p.file_stem().unwrap().to_string_lossy().into_owned();
        if p.extension().map(|x| x != "html").unwrap_or(true) {
            continue;
        }
        let body = std::fs::read_to_string(&p).unwrap();
        if name == "404" {
            assert_eq!(classify(404, |_| None, &body), PageClass::NotFound, "{name}");
            n += 1;
            continue;
        }
        let parts: Vec<&str> = name.splitn(3, '_').collect();
        if parts.len() != 3 {
            continue;
        }
        let PageClass::Post(post) = classify(200, |_| None, &body) else {
            panic!("{name}: post olarak sınıflanmadı");
        };
        let info = post_info(&post).unwrap();
        assert_eq!(info.id, parts[2]);
        assert_eq!(info.post_type, parts[0]);
        assert_eq!(info.nsfw, parts[1] == "1");
        assert!(info.creation_ts.is_some());
        assert_eq!(info.media.len(), 1, "{name}");
        let want = if parts[0] == "Animated" { MediaKind::Video } else { MediaKind::Image };
        assert_eq!(info.media[0].kind, want, "{name}");
        n += 1;
    }
    eprintln!("{n} gerçek sayfa doğrulandı");
    assert!(n > 0);
}
