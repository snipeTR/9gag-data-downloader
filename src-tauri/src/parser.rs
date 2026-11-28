//! `Your 9GAG data.html` → [`ExportData`]. Bkz. docs/VERI_FORMATI.md
//!
//! Kural: her `<h3>` başlığından sonra, bir sonraki `<h2>`/`<h3>`'e kadar gelen ilk
//! `<table>` o bölüme aittir. `<td>` içermeyen satırlar (başlık satırı) atlanır.

use std::sync::LazyLock;

use regex::Regex;
use scraper::{ElementRef, Html, Selector};

use crate::model::{CommentEntry, ExportData, IpEntry, PostEntry, Timestamp};

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    NotAnExport,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&crate::tr!(
            "Bu bir 9GAG veri dosyası değil (\"Your 9GAG data\" başlığı ve bilinen bölümler bulunamadı).",
            "This is not a 9GAG data export (no \"Your 9GAG data\" title and no known sections found)."
        ))
    }
}

impl std::error::Error for ParseError {}

/// Bilinen `<h3>` bölüm adları.
pub const KNOWN_SECTIONS: [&str; 8] = [
    "Account",
    "Uploads",
    "Saved",
    "Upvotes",
    "Downvotes",
    "Comments",
    "IP Addresses",
    "Recommendation System Data",
];

static SEL_H1: LazyLock<Selector> = LazyLock::new(|| Selector::parse("h1").unwrap());
static SEL_H3: LazyLock<Selector> = LazyLock::new(|| Selector::parse("h3").unwrap());
static SEL_TR: LazyLock<Selector> = LazyLock::new(|| Selector::parse("tr").unwrap());
static SEL_TD: LazyLock<Selector> = LazyLock::new(|| Selector::parse("td").unwrap());
static SEL_A: LazyLock<Selector> = LazyLock::new(|| Selector::parse("a[href]").unwrap());

/// `/gag/<id>` — post ID.
static RE_POST_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"/gag/([A-Za-z0-9_-]+)").unwrap());
/// `/gag/<id>#cs_comment_id=<cid>` — post ve yorum ID.
static RE_COMMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"/gag/([A-Za-z0-9_-]+)#cs_comment_id=([A-Za-z0-9_]+)").unwrap()
});

/// Post ID'sini linkten çıkarır.
pub fn post_id_from_url(url: &str) -> Option<String> {
    RE_POST_ID.captures(url).map(|c| c[1].to_string())
}

/// HTML metnini ayrıştırır. Baştaki BOM tolere edilir.
pub fn parse(html: &str) -> Result<ExportData, ParseError> {
    let html = html.strip_prefix('\u{feff}').unwrap_or(html);
    let doc = Html::parse_document(html);
    let mut data = ExportData::default();

    let has_title = doc
        .select(&SEL_H1)
        .any(|h| text_of(h).contains("Your 9GAG data"));

    let mut known_found = 0usize;

    for h3 in doc.select(&SEL_H3) {
        let name = text_of(h3);
        if KNOWN_SECTIONS.contains(&name.as_str()) {
            known_found += 1;
        }
        let Some(table) = section_table(h3) else {
            if name != "Recommendation System Data" && KNOWN_SECTIONS.contains(&name.as_str()) {
                data.warnings
                    .push(crate::tr!("\"{name}\" bölümünde tablo bulunamadı.", "No table found in section \"{name}\"."));
            }
            continue;
        };
        let rows = data_rows(table);

        match name.as_str() {
            "Account" => {
                for (i, cells) in rows.iter().enumerate() {
                    if cells.len() < 2 {
                        data.warnings
                            .push(row_warn("Account", i));
                        continue;
                    }
                    data.account.push((text_of(cells[0]), text_of(cells[1])));
                }
            }
            "Uploads" | "Saved" | "Upvotes" | "Downvotes" => {
                let list = parse_posts(&name, &rows, &mut data.warnings);
                match name.as_str() {
                    "Uploads" => data.uploads = list,
                    "Saved" => data.saved = list,
                    "Upvotes" => data.upvotes = list,
                    _ => data.downvotes = list,
                }
            }
            "Comments" => data.comments = parse_comments(&rows, &mut data.warnings),
            "IP Addresses" => {
                for (i, cells) in rows.iter().enumerate() {
                    if cells.len() < 2 {
                        data.warnings.push(row_warn("IP Addresses", i));
                        continue;
                    }
                    data.ip_addresses.push(IpEntry {
                        ip: text_of(cells[0]),
                        time: Timestamp::parse(&text_of(cells[1])),
                    });
                }
            }
            "Recommendation System Data" => {}
            other => data
                .warnings
                .push({
                    let n = rows.len();
                    crate::tr!("Bilinmeyen bölüm \"{other}\" ({n} satır), yok sayıldı.", "Unknown section \"{other}\" ({n} rows), ignored.")
                }),
        }
    }

    if !has_title && known_found == 0 {
        return Err(ParseError::NotAnExport);
    }
    if !has_title {
        data.warnings
            .push(crate::tr!(
                "\"Your 9GAG data\" başlığı bulunamadı, bölümlere göre okundu.",
                "No \"Your 9GAG data\" title found; read by sections."
            ));
    }
    Ok(data)
}

/// `<h3>`'ten sonraki kardeşler içinde, bir sonraki başlığa kadar ilk `<table>`.
fn section_table(h3: ElementRef<'_>) -> Option<ElementRef<'_>> {
    for sib in h3.next_siblings() {
        let Some(el) = ElementRef::wrap(sib) else { continue };
        match el.value().name() {
            "table" => return Some(el),
            "h1" | "h2" | "h3" => return None,
            _ => {}
        }
    }
    None
}

/// `<td>` içeren satırların hücreleri.
fn data_rows(table: ElementRef<'_>) -> Vec<Vec<ElementRef<'_>>> {
    table
        .select(&SEL_TR)
        .map(|tr| tr.select(&SEL_TD).collect::<Vec<_>>())
        .filter(|cells| !cells.is_empty())
        .collect()
}

fn parse_posts(section: &str, rows: &[Vec<ElementRef<'_>>], warnings: &mut Vec<String>) -> Vec<PostEntry> {
    let mut out = Vec::with_capacity(rows.len());
    for (i, cells) in rows.iter().enumerate() {
        if cells.len() < 2 {
            warnings.push(row_warn(section, i));
            continue;
        }
        let url = link_of(cells[1]);
        let Some(post_id) = post_id_from_url(&url) else {
            let n = i + 1;
            warnings.push(crate::tr!("{section}: {n}. satırda post linki yok ({url}), atlandı.", "{section}: row {n} has no post link ({url}), skipped."));
            continue;
        };
        out.push(PostEntry {
            time: Timestamp::parse(&text_of(cells[0])),
            post_id,
            url,
            title: cells.get(2).map(|c| text_of(*c)).unwrap_or_default(),
        });
    }
    out
}

fn parse_comments(rows: &[Vec<ElementRef<'_>>], warnings: &mut Vec<String>) -> Vec<CommentEntry> {
    let mut out = Vec::with_capacity(rows.len());
    for (i, cells) in rows.iter().enumerate() {
        if cells.len() < 2 {
            warnings.push(row_warn("Comments", i));
            continue;
        }
        let url = link_of(cells[1]);
        let Some(c) = RE_COMMENT.captures(&url) else {
            let n = i + 1;
            warnings.push(crate::tr!("Comments: {n}. satırda yorum linki çözülemedi ({url}), atlandı.", "Comments: row {n} has an unreadable comment link ({url}), skipped."));
            continue;
        };
        out.push(CommentEntry {
            time: Timestamp::parse(&text_of(cells[0])),
            post_id: c[1].to_string(),
            comment_id: c[2].to_string(),
            url,
        });
    }
    out
}

fn row_warn(section: &str, i: usize) -> String {
    let n = i + 1;
    crate::tr!("{section}: {n}. satır eksik hücreli, atlandı.", "{section}: row {n} has missing cells, skipped.")
}

/// Hücredeki ilk `<a href>`; yoksa hücre metni.
fn link_of(cell: ElementRef<'_>) -> String {
    cell.select(&SEL_A)
        .next()
        .and_then(|a| a.value().attr("href"))
        .map(|h| h.trim().to_string())
        .unwrap_or_else(|| text_of(cell))
}

/// Öğenin metni (entity'ler çözülmüş), baş/son boşluk kırpılmış.
fn text_of(el: ElementRef<'_>) -> String {
    el.text().collect::<String>().trim().to_string()
}
