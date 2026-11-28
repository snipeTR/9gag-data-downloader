//! HTML dökümünü bulma. Bkz. docs/MIMARI.md §4.

use std::path::{Path, PathBuf};

use serde::Serialize;

pub const DEFAULT_NAME: &str = "Your 9GAG data.html";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tur", rename_all = "snake_case")]
pub enum Located {
    Found { path: PathBuf },
    Multiple { paths: Vec<PathBuf> },
    NotFound { searched: PathBuf },
}

/// `arg`: komut satırından gelen yol (sürükle-bırak dahil). `dir`: exe klasörü.
pub fn locate(arg: Option<&str>, dir: &Path) -> Located {
    if let Some(a) = arg {
        let p = PathBuf::from(a.trim().trim_matches('"'));
        if p.is_file() {
            return Located::Found { path: p };
        }
    }
    let default = dir.join(DEFAULT_NAME);
    if default.is_file() {
        return Located::Found { path: default };
    }
    let mut matches: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && looks_like_export_name(p))
        .collect();
    matches.sort();
    match matches.len() {
        0 => Located::NotFound { searched: dir.to_path_buf() },
        1 => Located::Found { path: matches.remove(0) },
        _ => Located::Multiple { paths: matches },
    }
}

/// `*9GAG*data*.html` (büyük/küçük harf duyarsız).
pub fn looks_like_export_name(p: &Path) -> bool {
    let Some(name) = p.file_name().map(|n| n.to_string_lossy().to_lowercase()) else {
        return false;
    };
    if !(name.ends_with(".html") || name.ends_with(".htm")) {
        return false;
    }
    match name.find("9gag") {
        Some(i) => name[i..].contains("data"),
        None => false,
    }
}

/// Komut satırındaki ilk `.html` argümanı.
pub fn html_arg() -> Option<String> {
    std::env::args()
        .skip(1)
        .find(|a| {
            let l = a.to_lowercase();
            l.ends_with(".html") || l.ends_with(".htm")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert!(looks_like_export_name(Path::new("Your 9GAG data.html")));
        assert!(looks_like_export_name(Path::new("Your 9GAG data_anon.html")));
        assert!(looks_like_export_name(Path::new("my-9gag-data (1).HTM")));
        assert!(!looks_like_export_name(Path::new("data 9gag.html")));
        assert!(!looks_like_export_name(Path::new("Your 9GAG data.txt")));
    }

    #[test]
    fn locate_order() {
        let d = tempfile::tempdir().unwrap();
        assert!(matches!(locate(None, d.path()), Located::NotFound { .. }));

        std::fs::write(d.path().join("Your 9GAG data_anon.html"), "x").unwrap();
        assert!(matches!(locate(None, d.path()), Located::Found { .. }));

        std::fs::write(d.path().join("old 9gag data.html"), "x").unwrap();
        assert!(matches!(locate(None, d.path()), Located::Multiple { ref paths } if paths.len() == 2));

        std::fs::write(d.path().join(DEFAULT_NAME), "x").unwrap();
        assert_eq!(locate(None, d.path()), Located::Found { path: d.path().join(DEFAULT_NAME) });

        let other = d.path().join("baska.html");
        std::fs::write(&other, "x").unwrap();
        let arg = format!("\"{}\"", other.display());
        assert_eq!(locate(Some(&arg), d.path()), Located::Found { path: other });
    }
}
