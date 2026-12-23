//! Langue de l'interface : français (langue du code source) ou anglais (assets/locale_en.json).
//! La langue peut changer pendant que l'application tourne : tout texte affiché passe par `tr!`.
//!
//! Interface language: French (the language of the source code) or English (assets/locale_en.json).
//! The language can change while the application is running: every displayed text goes through `tr!`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn catalog() -> &'static HashMap<String, String> {
    static CATALOG: OnceLock<HashMap<String, String>> = OnceLock::new();
    CATALOG.get_or_init(|| serde_json::from_str(include_str!("../assets/locale_en.json")).expect("catalogue anglais"))
}

pub fn is_english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

pub fn language() -> &'static str {
    if is_english() {
        "en"
    } else {
        "fr"
    }
}

/// Code inconnu → français. — Unknown code → French.
pub fn set_language(code: &str) -> &'static str {
    ENGLISH.store(code == "en", Ordering::Relaxed);
    language()
}

pub fn translate(text: &str) -> String {
    if is_english() {
        if let Some(found) = catalog().get(text) {
            return found.clone();
        }
    }
    text.to_string()
}

/// Remplace {0}, {1}… par les valeurs (en une passe : une valeur contenant « {1} » reste telle quelle).
/// Replaces {0}, {1}… with the values (in one pass: a value containing "{1}" is left as is).
pub fn fill(text: &str, args: &[String]) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let tail = &rest[start + 1..];
        match tail.find('}').and_then(|end| tail[..end].parse::<usize>().ok().map(|i| (i, end))) {
            Some((index, end)) => {
                out.push_str(args.get(index).map(String::as_str).unwrap_or(""));
                rest = &tail[end + 1..];
            }
            None => {
                out.push('{');
                rest = tail;
            }
        }
    }
    out + rest
}

#[macro_export]
macro_rules! tr {
    ($text:expr) => { $crate::i18n::translate($text) };
    ($text:expr, $($arg:expr),+ $(,)?) => {
        $crate::i18n::fill(&$crate::i18n::translate($text), &[$($arg.to_string()),+])
    };
}

/// Langue du système : français si Windows (ou la locale) est en français, sinon anglais.
/// System language: French if Windows (or the locale) is in French, otherwise English.
pub fn system_language() -> &'static str {
    let mut names: Vec<String> = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|n| std::env::var(n).ok()).collect();
    #[cfg(windows)]
    {
        // Langue principale (10 bits de poids faible) : 0x0C = français. — Primary language (low 10 bits): 0x0C = French.
        let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
        names.push(if id & 0x3ff == 0x0c { "fr_FR".into() } else { "en_US".into() });
    }
    for name in names.iter_mut() {
        let name = name.to_lowercase();
        if !name.is_empty() && name != "c" && name != "posix" && !name.starts_with("c.") {
            return if name.starts_with("fr") { "fr" } else { "en" };
        }
    }
    "fr"
}
