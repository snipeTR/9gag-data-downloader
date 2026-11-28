//! HTTP yanıtını sınıflandırma: yayında / silinmiş / doğrulama / hata.
//! Bkz. docs/INDIRME_MANTIGI.md §1 ve §8.
//!
//! Sıra önemli: normal 9GAG sayfaları da "turnstile", "challenge-platform" gibi kelimeler
//! içerir (yapılandırma ve Cloudflare betikleri). Bu yüzden önce gerçek post verisi aranır,
//! doğrulama işaretlerine ancak post yoksa bakılır.

use std::time::Duration;

use serde_json::Value;

use super::page_json::{extract_config, post_value};

#[derive(Debug, Clone, PartialEq)]
pub enum PageClass {
    /// `_config.data.post`
    Post(Value),
    NotFound,
    Challenge,
    /// 429: biraz sonra tekrar dene.
    RateLimited(Option<Duration>),
    /// 5xx vb. geçici hata.
    Temporary(String),
    Error(String),
}

const CHALLENGE_MARKERS: [&str; 9] = [
    "<title>Just a moment",
    "cf-chl-",
    "cf_chl_opt",
    "/cdn-cgi/challenge-platform/h/",
    "Attention Required! | Cloudflare",
    "class=\"g-recaptcha\"",
    "class=\"h-captcha\"",
    "class=\"cf-turnstile\"",
    "id=\"challenge-form\"",
];

/// Gövde doğrulama sayfası işaretleri taşıyor mu?
pub fn has_challenge_markers(body: &str) -> bool {
    CHALLENGE_MARKERS.iter().any(|m| body.contains(m))
}

/// `header(ad)` küçük harfli başlık adıyla değer döndürür.
pub fn classify(status: u16, header: impl Fn(&str) -> Option<String>, body: &str) -> PageClass {
    if header("cf-mitigated").is_some_and(|v| v.eq_ignore_ascii_case("challenge")) {
        return PageClass::Challenge;
    }
    if status == 404 || status == 410 {
        return PageClass::NotFound;
    }
    if status == 200 {
        match extract_config(body) {
            Ok(cfg) => {
                if let Some(p) = post_value(&cfg) {
                    return PageClass::Post(p.clone());
                }
                if title_of(body).is_some_and(|t| t.contains("404")) {
                    return PageClass::NotFound;
                }
            }
            Err(_) if has_challenge_markers(body) => return PageClass::Challenge,
            Err(e) => {
                if title_of(body).is_some_and(|t| t.contains("404")) {
                    return PageClass::NotFound;
                }
                return PageClass::Error(crate::tr!("sayfa ayrıştırılamadı: {e}", "could not parse page: {e}"));
            }
        }
        return PageClass::Error(crate::tr!("sayfada post verisi yok", "no post data on page"));
    }
    if has_challenge_markers(body) {
        return PageClass::Challenge;
    }
    let cloudflare = header("server").is_some_and(|s| s.to_ascii_lowercase().contains("cloudflare"));
    if (status == 403 || status == 503) && cloudflare {
        return PageClass::Challenge;
    }
    if status == 429 {
        let ra = header("retry-after")
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map(Duration::from_secs);
        return PageClass::RateLimited(ra);
    }
    if status >= 500 {
        return PageClass::Temporary(format!("HTTP {status}"));
    }
    PageClass::Error(crate::tr!("beklenmeyen HTTP {status}", "unexpected HTTP {status}"))
}

fn title_of(body: &str) -> Option<&str> {
    let s = body.find("<title>")? + "<title>".len();
    let e = body[s..].find("</title>")? + s;
    Some(&body[s..e])
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn no_headers(_: &str) -> Option<String> {
        None
    }

    fn page(post: Value) -> String {
        let inner = serde_json::to_string(&json!({"config": {"turnstilePublicKey": "x", "captchaProvider": "turnstile"}, "data": {"post": post}})).unwrap();
        let lit = serde_json::to_string(&inner).unwrap().replace('/', "\\/");
        // Normal sayfalarda da Cloudflare betiği bulunabilir.
        format!("<title>t - 9GAG</title><script src=\"/cdn-cgi/challenge-platform/scripts/jsd/main.js\"></script><script>window._config = JSON.parse({lit});</script>")
    }

    #[test]
    fn live_post_even_with_cf_scripts() {
        let b = page(json!({"id": "aTEST01"}));
        assert!(matches!(classify(200, no_headers, &b), PageClass::Post(_)));
    }

    #[test]
    fn not_found() {
        assert_eq!(classify(404, no_headers, "<title>9GAG - 404 Nothing here</title>"), PageClass::NotFound);
        let b = "<title>9GAG - 404 Nothing here</title><script>window._config = JSON.parse(\"{\\\"data\\\":{}}\");</script>";
        assert_eq!(classify(200, no_headers, b), PageClass::NotFound);
    }

    #[test]
    fn challenge_variants() {
        let cf = "<!DOCTYPE html><html><head><title>Just a moment...</title></head><body><script>window._cf_chl_opt={}</script></body></html>";
        assert_eq!(classify(403, no_headers, cf), PageClass::Challenge);
        assert_eq!(classify(200, no_headers, cf), PageClass::Challenge);
        let h = |k: &str| (k == "cf-mitigated").then(|| "challenge".to_string());
        assert_eq!(classify(200, h, &page(json!({"id": "x"}))), PageClass::Challenge);
        let s = |k: &str| (k == "server").then(|| "cloudflare".to_string());
        assert_eq!(classify(503, s, "<html>error</html>"), PageClass::Challenge);
    }

    #[test]
    fn rate_limit_and_errors() {
        let h = |k: &str| (k == "retry-after").then(|| "12".to_string());
        assert_eq!(classify(429, h, ""), PageClass::RateLimited(Some(Duration::from_secs(12))));
        assert!(matches!(classify(502, no_headers, "bad gateway"), PageClass::Temporary(_)));
        assert!(matches!(classify(200, no_headers, "<title>Hi</title>"), PageClass::Error(_)));
    }
}
