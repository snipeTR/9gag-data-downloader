//! Sayfa içi `window._config = JSON.parse("…")` çözme ve post bilgisini çıkarma.
//! Regex yok: string sınırları elle taranır. Bkz. docs/INDIRME_MANTIGI.md §2.

use serde_json::Value;

use super::{MediaKind, MediaRef, PostInfo};

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MarkerNotFound,
    Unterminated,
    BadEscape(String),
    BadJson(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            ConfigError::MarkerNotFound => crate::tr!("sayfada window._config bulunamadı", "window._config not found on page"),
            ConfigError::Unterminated => crate::tr!("window._config string'i kapanmadı", "window._config string is not terminated"),
            ConfigError::BadEscape(x) => crate::tr!("window._config kaçış dizisi hatalı: {x}", "bad escape in window._config: {x}"),
            ConfigError::BadJson(x) => crate::tr!("window._config JSON hatalı: {x}", "invalid window._config JSON: {x}"),
        };
        f.write_str(&s)
    }
}

impl std::error::Error for ConfigError {}

/// `window._config` nesnesini döndürür.
pub fn extract_config(html: &str) -> Result<Value, ConfigError> {
    let raw = find_string_literal(html)?;
    let decoded = decode_js_string(raw)?;
    serde_json::from_str(&decoded).map_err(|e| ConfigError::BadJson(e.to_string()))
}

/// `window._config` `=` `JSON.parse` `(` `"` … `"` → tırnak içindeki ham metin.
fn find_string_literal(html: &str) -> Result<&str, ConfigError> {
    let mut search_from = 0;
    while let Some(rel) = html[search_from..].find("window._config") {
        let start = search_from + rel + "window._config".len();
        search_from = start;
        let mut rest = html[start..].trim_start();
        let Some(r) = rest.strip_prefix('=') else { continue };
        rest = r.trim_start();
        let Some(r) = rest.strip_prefix("JSON.parse") else { continue };
        rest = r.trim_start();
        let Some(r) = rest.strip_prefix('(') else { continue };
        rest = r.trim_start();
        let Some(body) = rest.strip_prefix('"') else { continue };

        // İlk kaçışsız `"` string'in sonu.
        let bytes = body.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => i += 2,
                b'"' => return Ok(&body[..i]),
                _ => i += 1,
            }
        }
        return Err(ConfigError::Unterminated);
    }
    Err(ConfigError::MarkerNotFound)
}

/// JS string literal içeriğini çözer. Önce standart JSON kurallarıyla dener;
/// JSON'da olmayan `\'` ve `\xHH` kaçışlarını da destekler.
fn decode_js_string(raw: &str) -> Result<String, ConfigError> {
    let quoted = format!("\"{raw}\"");
    if let Ok(s) = serde_json::from_str::<String>(&quoted) {
        return Ok(s);
    }
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let Some(e) = chars.next() else {
            return Err(ConfigError::BadEscape("trailing \\".into()));
        };
        match e {
            '"' | '\\' | '/' | '\'' => out.push(e),
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            'b' => out.push('\u{8}'),
            'f' => out.push('\u{c}'),
            'x' => {
                let h: String = chars.by_ref().take(2).collect();
                let v = u32::from_str_radix(&h, 16).map_err(|_| ConfigError::BadEscape(format!("\\x{h}")))?;
                out.push(char::from_u32(v).ok_or_else(|| ConfigError::BadEscape(format!("\\x{h}")))?);
            }
            'u' => {
                let h: String = chars.by_ref().take(4).collect();
                let v = u32::from_str_radix(&h, 16).map_err(|_| ConfigError::BadEscape(format!("\\u{h}")))?;
                if (0xD800..0xDC00).contains(&v) {
                    // Vekil çift: 😀
                    let next: String = chars.by_ref().take(6).collect();
                    let lo = next
                        .strip_prefix("\\u")
                        .and_then(|x| u32::from_str_radix(x, 16).ok())
                        .ok_or_else(|| ConfigError::BadEscape(format!("\\u{h}{next}")))?;
                    let cp = 0x10000 + ((v - 0xD800) << 10) + (lo.wrapping_sub(0xDC00) & 0x3FF);
                    out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                } else {
                    out.push(char::from_u32(v).unwrap_or('\u{FFFD}'));
                }
            }
            other => out.push(other),
        }
    }
    Ok(out)
}

/// `_config.data.post`
pub fn post_value(config: &Value) -> Option<&Value> {
    config.get("data")?.get("post").filter(|p| p.is_object())
}

/// Sadece `https://*.9cache.com/...` medya adreslerine izin verilir.
pub fn is_allowed_media_url(u: &str) -> bool {
    match url::Url::parse(u) {
        Ok(url) => {
            url.scheme() == "https"
                && url
                    .host_str()
                    .map(|h| h == "9cache.com" || h.ends_with(".9cache.com"))
                    .unwrap_or(false)
        }
        Err(_) => false,
    }
}

/// Post nesnesinden [`PostInfo`]. `id` yoksa `None`.
pub fn post_info(post: &Value) -> Option<PostInfo> {
    let id = post.get("id")?.as_str()?.to_string();
    let nsfw = match post.get("nsfw") {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
        Some(Value::String(s)) => s == "1" || s.eq_ignore_ascii_case("true"),
        _ => false,
    };
    Some(PostInfo {
        id,
        title: post.get("title").and_then(Value::as_str).unwrap_or("").to_string(),
        post_type: post.get("type").and_then(Value::as_str).unwrap_or("").to_string(),
        nsfw,
        creation_ts: post.get("creationTs").and_then(Value::as_i64),
        media: select_media(post),
    })
}

/// docs/INDIRME_MANTIGI.md §3 "Hangi dosya indirilecek?"
fn select_media(post: &Value) -> Vec<MediaRef> {
    let mut out = Vec::new();

    // Article: bloklardaki medyalar sırayla.
    if let Some(blocks) = post.get("article").and_then(|a| a.get("blocks")).and_then(Value::as_array) {
        for b in blocks {
            if let Some(imgs) = b.get("images") {
                if let Some(m) = from_images(imgs) {
                    out.push(m);
                }
            } else if let Some(m) = from_single(b) {
                out.push(m);
            }
        }
    }
    if out.is_empty() {
        if let Some(m) = post.get("images").and_then(from_images) {
            out.push(m);
        }
    }
    // Aynı adres iki kez inmesin.
    let mut seen = std::collections::HashSet::new();
    out.retain(|m| seen.insert(m.url.clone()));
    out
}

/// `images` nesnesinden en iyi tek medya: video varsa H.264 mp4, yoksa en büyük resim.
fn from_images(imgs: &Value) -> Option<MediaRef> {
    let url_of = |key: &str| {
        imgs.get(key)
            .and_then(|v| v.get("url"))
            .and_then(Value::as_str)
            .filter(|u| is_allowed_media_url(u))
            .map(String::from)
    };
    if let Some(u) = url_of("image460sv") {
        return Some(MediaRef { url: u, kind: MediaKind::Video });
    }
    for key in ["image700", "image460"] {
        if let Some(u) = url_of(key) {
            return Some(MediaRef { url: u, kind: MediaKind::Image });
        }
    }
    None
}

/// Article bloğunda doğrudan `url` alanı olan medya.
fn from_single(b: &Value) -> Option<MediaRef> {
    let u = b.get("url").and_then(Value::as_str).filter(|u| is_allowed_media_url(u))?;
    let kind = if u.ends_with(".mp4") || u.ends_with(".webm") { MediaKind::Video } else { MediaKind::Image };
    Some(MediaRef { url: u.to_string(), kind })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Gerçek sayfalardaki gibi: JSON metni bir JS string'i olarak gömülü, `/` kaçışlı.
    pub(crate) fn page_with(config: &Value) -> String {
        let inner = serde_json::to_string(config).unwrap();
        let lit = serde_json::to_string(&inner).unwrap().replace('/', "\\/");
        format!("<html><head><title>x - 9GAG</title><script>window._config = JSON.parse({lit});</script></head><body></body></html>")
    }

    fn animated() -> Value {
        json!({"config": {"page_key": "Post"}, "data": {"post": {
            "id": "aTEST01", "title": "Bir \"test\" başlığı 😀 & şey", "type": "Animated", "nsfw": 0,
            "creationTs": 1795098792,
            "images": {
                "image700": {"url": "https://img-9gag-fun.9cache.com/photo/aTEST01_460s.jpg"},
                "image460": {"url": "https://img-9gag-fun.9cache.com/photo/aTEST01_460s.jpg"},
                "imageFbThumbnail": {"url": "https://img-9gag-fun.9cache.com/photo/aTEST01_fbthumbnail.jpg"},
                "image460sv": {"url": "https://img-9gag-fun.9cache.com/photo/aTEST01_460sv.mp4", "hasAudio": 1,
                               "av1Url": "https://img-9gag-fun.9cache.com/photo/aTEST01_460svav1.mp4"}
            }}}})
    }

    #[test]
    fn extracts_and_selects_video() {
        let cfg = extract_config(&page_with(&animated())).unwrap();
        let info = post_info(post_value(&cfg).unwrap()).unwrap();
        assert_eq!(info.id, "aTEST01");
        assert_eq!(info.title, "Bir \"test\" başlığı 😀 & şey");
        assert_eq!(info.creation_ts, Some(1795098792));
        assert!(!info.nsfw);
        assert_eq!(info.media.len(), 1);
        assert_eq!(info.media[0].kind, MediaKind::Video);
        assert!(info.media[0].url.ends_with("_460sv.mp4"));
    }

    #[test]
    fn photo_selects_image700() {
        let mut v = animated();
        let imgs = v["data"]["post"]["images"].as_object_mut().unwrap();
        imgs.remove("image460sv");
        imgs.insert("image700".into(), json!({"url": "https://img-9gag-fun.9cache.com/photo/aTEST01_700b.jpg"}));
        v["data"]["post"]["type"] = json!("Photo");
        let info = post_info(post_value(&extract_config(&page_with(&v)).unwrap()).unwrap()).unwrap();
        assert_eq!(info.media[0].kind, MediaKind::Image);
        assert!(info.media[0].url.ends_with("_700b.jpg"));
    }

    #[test]
    fn article_blocks() {
        let v = json!({"data": {"post": {"id": "aART001", "type": "Article", "nsfw": 0,
            "images": {"image700": {"url": "https://img-9gag-fun.9cache.com/photo/cover.jpg"}},
            "article": {"blocks": [
                {"type": "RichText", "content": "merhaba"},
                {"type": "Media", "images": {"image700": {"url": "https://img-9gag-fun.9cache.com/photo/b1.jpg"}}},
                {"type": "Media", "images": {"image460sv": {"url": "https://img-9gag-fun.9cache.com/photo/b2.mp4"}}},
                {"type": "Media", "images": {"image700": {"url": "https://img-9gag-fun.9cache.com/photo/b1.jpg"}}}
            ]}}}});
        let info = post_info(post_value(&v).unwrap()).unwrap();
        let urls: Vec<_> = info.media.iter().map(|m| m.url.rsplit('/').next().unwrap()).collect();
        assert_eq!(urls, vec!["b1.jpg", "b2.mp4"]);
    }

    #[test]
    fn foreign_hosts_rejected() {
        let v = json!({"data": {"post": {"id": "aEVIL01", "nsfw": 1, "images": {
            "image460sv": {"url": "https://evil.example.com/x.mp4"},
            "image700": {"url": "http://img-9gag-fun.9cache.com/photo/x.jpg"}}}}});
        let info = post_info(post_value(&v).unwrap()).unwrap();
        assert!(info.nsfw);
        assert!(info.media.is_empty());
        assert!(!is_allowed_media_url("https://9cache.com.evil.net/x.jpg"));
        assert!(is_allowed_media_url("https://img-9gag-fun.9cache.com/photo/a.jpg"));
    }

    #[test]
    fn marker_variants_and_errors() {
        assert_eq!(extract_config("<html>yok</html>").unwrap_err(), ConfigError::MarkerNotFound);
        assert_eq!(
            extract_config(r#"window._config = JSON.parse("{\"a\":1}"#).unwrap_err(),
            ConfigError::Unterminated
        );
        // Boşluk farkları ve JS'e özgü \' kaçışı.
        let v = extract_config(r#"window._config=JSON.parse ( "{\"t\":\"it\'s\"}" );"#).unwrap();
        assert_eq!(v["t"], "it's");
        // Önce alakasız bir geçiş, sonra gerçek işaret.
        let v = extract_config(r#"var x = window._config; window._config = JSON.parse("{\"k\":2}");"#).unwrap();
        assert_eq!(v["k"], 2);
        assert!(matches!(extract_config(r#"window._config = JSON.parse("{bozuk");"#), Err(ConfigError::BadJson(_))));
    }
}
