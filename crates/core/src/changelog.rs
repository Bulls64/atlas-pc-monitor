//! Nouveautés d'une version, lues dans le CHANGELOG.md embarqué dans l'exécutable.
//!
//! What's new in a version, read from the CHANGELOG.md embedded in the executable.

use serde_json::Value;

use crate::update::notes_for;
use crate::VERSION;

pub const CHANGELOG: &str = include_str!("../../../CHANGELOG.md");

/// Section « ## [version] », sans son titre ni les liens de fin de fichier.
/// "## [version]" section, without its heading or the end-of-file links.
pub fn section(text: &str, version: &str) -> String {
    let is_link = |line: &str| line.starts_with('[') && line.contains("]: ");
    let mut inside = false;
    let mut lines = vec![];
    for line in text.lines() {
        if line.starts_with("## [") {
            if inside {
                break;
            }
            inside = line.starts_with(&format!("## [{version}]"));
        } else if inside && !is_link(line) {
            lines.push(line);
        }
    }
    lines.join("\n").trim().to_string()
}

pub fn notes(language: &str) -> String {
    let body = section(CHANGELOG, VERSION);
    if body.is_empty() {
        body
    } else {
        notes_for(&body, language)
    }
}

/// Vrai au premier lancement d'une nouvelle version ; mémorise la version vue. Rien à la première installation.
/// True at the first launch of a new version; records the version seen. Nothing on a first installation.
pub fn should_show(config: &mut Value) -> bool {
    let previous = config.get("last_version").and_then(Value::as_str).unwrap_or_default().to_string();
    config["last_version"] = VERSION.into();
    !previous.is_empty() && previous != VERSION
}
