//! Dökümden kişisel bilgileri temizleme. Bkz. docs/ANONIMLESTIRME.md
//!
//! Dönüşüm metin düzeyinde, bölüm bölüm yapılır; HTML'in geri kalanı birebir korunur.
//! Sonuç yazılmadan önce `parser::parse` ile yeniden okunup doğrulanır.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

use crate::model::{Category, ExportData};
use crate::parser::{self, ParseError};

pub const REDACTED: &str = "[REDACTED]";

/// Account'ta **korunan** anahtarlar. Bunların dışındaki her anahtar (bilinmeyen yeniler dahil)
/// temizlenir: güvenli taraf.
pub const KEEP_KEYS: [&str; 6] = [
    "Creation",
    "Verified",
    "Google login",
    "Facebook login",
    "Apple login",
    "Last active",
];

/// Sızıntı kontrolünde aranan Account anahtarları.
const LEAK_CHECK_KEYS: [&str; 4] = ["Email", "Username", "Full name", "Account ID"];

static RE_H3: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<h3\b[^>]*>(.*?)</h3>").unwrap());
static RE_TR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<tr\b[^>]*>.*?</tr>").unwrap());
static RE_TD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)(<td\b[^>]*>)(.*?)(</td>)").unwrap());
static RE_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>").unwrap());

#[derive(Debug)]
pub enum AnonError {
    Parse(ParseError),
    Io(std::io::Error),
    OutputExists(PathBuf),
    Verification(String),
}

impl From<ParseError> for AnonError {
    fn from(e: ParseError) -> Self {
        AnonError::Parse(e)
    }
}

impl From<std::io::Error> for AnonError {
    fn from(e: std::io::Error) -> Self {
        AnonError::Io(e)
    }
}

impl std::fmt::Display for AnonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            AnonError::Parse(e) => e.to_string(),
            AnonError::Io(e) => crate::tr!("Dosya okunamadı/yazılamadı: {e}", "Could not read/write file: {e}"),
            AnonError::OutputExists(p) => {
                let p = p.display();
                crate::tr!("Çıktı dosyası zaten var: {p}", "Output file already exists: {p}")
            }
            AnonError::Verification(m) => {
                crate::tr!("Anonimleştirme doğrulaması başarısız: {m}", "Anonymization check failed: {m}")
            }
        };
        f.write_str(&s)
    }
}

impl std::error::Error for AnonError {}

/// Anonimleştirme sonucu (dosyaya yazılmadan önce).
#[derive(Debug, Clone, Serialize)]
pub struct AnonResult {
    #[serde(skip)]
    pub html: String,
    /// `[REDACTED]` yapılan Account anahtarları.
    pub redacted_keys: Vec<String>,
    /// Silinen IP satırı sayısı.
    pub removed_ip_rows: usize,
    /// Kullanıcıya gösterilecek uyarılar (ör. kullanıcı adı bir başlıkta geçiyor).
    pub warnings: Vec<String>,
}

/// Dosyaya yazılmış sonuç.
#[derive(Debug, Clone, Serialize)]
pub struct AnonReport {
    pub output_path: PathBuf,
    #[serde(flatten)]
    pub result: AnonResult,
}

/// `<klasör>/<ad>_anon.html`
pub fn output_path_for(input: &Path) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "9GAG data".into());
    input.with_file_name(format!("{stem}_anon.html"))
}

/// HTML metnini anonimleştirir ve doğrular. Diske dokunmaz.
pub fn anonymize(html: &str) -> Result<AnonResult, AnonError> {
    let html = html.strip_prefix('\u{feff}').unwrap_or(html);
    let original = parser::parse(html)?;

    let mut out = String::with_capacity(html.len());
    let mut redacted_keys = Vec::new();
    let mut removed_ip_rows = 0usize;

    for section in split_sections(html) {
        match section.name.as_deref() {
            Some("Account") => out.push_str(&redact_account(section.text, &mut redacted_keys)),
            Some("IP Addresses") => {
                let (s, n) = strip_ip_rows(section.text);
                removed_ip_rows = n;
                out.push_str(&s);
            }
            _ => out.push_str(section.text),
        }
    }

    let warnings = verify(&original, &out)?;
    Ok(AnonResult { html: out, redacted_keys, removed_ip_rows, warnings })
}

/// Dosyayı okur, anonimleştirir, `<ad>_anon.html` olarak yazar. Orijinal dosyaya dokunmaz.
pub fn anonymize_file(input: &Path, overwrite: bool) -> Result<AnonReport, AnonError> {
    let output_path = output_path_for(input);
    if output_path.exists() && !overwrite {
        return Err(AnonError::OutputExists(output_path));
    }
    let html = fs::read_to_string(input)?;
    let result = anonymize(&html)?;

    // Önce geçici dosyaya yaz, sonra yerine taşı: yarım dosya kalmasın.
    let tmp = output_path.with_extension("html.tmp");
    fs::write(&tmp, result.html.as_bytes())?;
    if let Err(e) = fs::rename(&tmp, &output_path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(AnonReport { output_path, result })
}

struct Section<'a> {
    /// `None`: ilk `<h3>`'ten önceki kısım.
    name: Option<String>,
    text: &'a str,
}

/// Metni `<h3>` başlıklarından bölümlere ayırır. Parçalar birleşince orijinal metin elde edilir.
fn split_sections(html: &str) -> Vec<Section<'_>> {
    let mut sections = Vec::new();
    let mut last_start = 0usize;
    let mut last_name: Option<String> = None;
    for cap in RE_H3.captures_iter(html) {
        let m = cap.get(0).unwrap();
        sections.push(Section { name: last_name.take(), text: &html[last_start..m.start()] });
        last_start = m.start();
        last_name = Some(plain_text(&cap[1]));
    }
    sections.push(Section { name: last_name, text: &html[last_start..] });
    sections
}

fn redact_account(section: &str, redacted: &mut Vec<String>) -> String {
    RE_TR
        .replace_all(section, |tr: &regex::Captures| {
            let row = &tr[0];
            let cells: Vec<_> = RE_TD.captures_iter(row).collect();
            if cells.len() < 2 {
                return row.to_string();
            }
            let key = plain_text(&cells[0][2]);
            if KEEP_KEYS.contains(&key.as_str()) {
                return row.to_string();
            }
            redacted.push(key);
            let value = cells[1].get(2).unwrap();
            format!("{}{}{}", &row[..value.start()], REDACTED, &row[value.end()..])
        })
        .into_owned()
}

fn strip_ip_rows(section: &str) -> (String, usize) {
    let mut n = 0;
    let s = RE_TR
        .replace_all(section, |tr: &regex::Captures| {
            if RE_TD.is_match(&tr[0]) {
                n += 1;
                String::new()
            } else {
                tr[0].to_string()
            }
        })
        .into_owned();
    (s, n)
}

fn plain_text(fragment: &str) -> String {
    RE_TAG.replace_all(fragment, "").trim().to_string()
}

/// docs/ANONIMLESTIRME.md §3. Hata → yazma; uyarılar → kullanıcıya göster.
fn verify(original: &ExportData, out_html: &str) -> Result<Vec<String>, AnonError> {
    let fail = |m: String| Err(AnonError::Verification(m));
    let anon = parser::parse(out_html)?;

    for (k, v) in &anon.account {
        if !KEEP_KEYS.contains(&k.as_str()) && v != REDACTED {
            return fail(crate::tr!("Account alanı temizlenmedi: {k}", "Account field not redacted: {k}"));
        }
    }
    if anon.account.len() != original.account.len() {
        return fail(crate::tr!("Account satır sayısı değişti", "Account row count changed"));
    }
    if !anon.ip_addresses.is_empty() {
        let n = anon.ip_addresses.len();
        return fail(crate::tr!("{n} IP satırı kaldı", "{n} IP rows left"));
    }
    for c in Category::ALL {
        if anon.count(c) != original.count(c) {
            let (t, a, b) = (c.section_title(), original.count(c), anon.count(c));
            return fail(crate::tr!("{t} sayısı değişti ({a} → {b})", "{t} count changed ({a} → {b})"));
        }
    }

    // Sızıntı kontrolü.
    let mut secrets: Vec<(String, String)> = LEAK_CHECK_KEYS
        .iter()
        .filter_map(|k| original.account_value(k).map(|v| (k.to_string(), v.to_string())))
        .collect();
    let mut seen_ips = std::collections::HashSet::new();
    for ip in &original.ip_addresses {
        if seen_ips.insert(ip.ip.clone()) {
            secrets.push(("IP".into(), ip.ip.clone()));
        }
    }
    secrets.retain(|(_, v)| v.chars().count() >= 4 && v != "N/A" && v != REDACTED);

    let sensitive_parts: String = split_sections(out_html)
        .into_iter()
        .filter(|s| matches!(s.name.as_deref(), Some("Account") | Some("IP Addresses")))
        .map(|s| s.text)
        .collect();

    let mut warnings = Vec::new();
    for (key, value) in &secrets {
        if sensitive_parts.contains(value.as_str()) {
            return fail(crate::tr!(
                "{key} değeri Account/IP bölümünde hâlâ geçiyor",
                "{key} value still present in the Account/IP section"
            ));
        }
        let n = out_html.matches(value.as_str()).count();
        if n > 0 {
            let label = match (key.as_str(), crate::i18n::is_tr()) {
                ("Username", true) => "Kullanıcı adın",
                ("Email", true) => "E-posta adresin",
                ("Full name", true) => "Tam adın",
                ("Account ID", true) => "Hesap ID'n",
                (_, true) => "Bir IP adresin",
                ("Username", false) => "Your username",
                ("Email", false) => "Your email",
                ("Full name", false) => "Your full name",
                ("Account ID", false) => "Your account ID",
                (_, false) => "One of your IP addresses",
            };
            warnings.push(crate::tr!(
                "{label} dosyanın başka bir yerinde {n} kez geçiyor (ör. post başlığı). İndirilecek içerik olduğu için değiştirilmedi.",
                "{label} still appears {n} time(s) elsewhere in the file (e.g. a post title). Left as-is because it is part of the content to download."
            ));
        }
    }
    Ok(warnings)
}
