//! Exports du rapport : JSON (réimportable), texte, HTML autonome et PDF (pdf.rs).
//!
//! Report exports: JSON (re-importable), text, standalone HTML and PDF (pdf.rs).

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::findings::{analyze, summary_text};
use crate::formatting::{escape as esc, fmt_stamp};
use crate::i18n::{language, translate};
use crate::pages::build_all;
use crate::val::{get, text_or_empty, truthy};

pub const FORMATS: [(&str, &str); 4] = [("json", "Rapport JSON"), ("pdf", "Document PDF"), ("html", "Page HTML"), ("txt", "Fichier texte")];

pub fn to_json(data: &Value) -> String {
    serde_json::to_string_pretty(data).unwrap_or_default()
}

pub fn header(data: &Value) -> (String, String) {
    let masked = if truthy(get(data, "anonymized")) { tr!(" · identifiants masqués (mode partage)") } else { String::new() };
    (
        tr!("Atlas PC Monitor — rapport système de {0}", text_or_empty(get(get(data, "system"), "computer"))),
        tr!("Généré le {0} · Atlas PC Monitor {1}{2}", fmt_stamp(get(data, "captured_at")), text_or_empty(get(data, "atlas_version")), masked),
    )
}

pub fn note(data: &Value) -> Option<String> {
    Some(text_or_empty(get(data, "note"))).filter(|n| !n.is_empty())
}

pub fn to_text(data: &Value) -> String {
    let (title, subtitle) = header(data);
    let bar = "=".repeat(60);
    let mut lines = vec![title.to_uppercase(), subtitle];
    if let Some(note) = note(data) {
        lines.extend([String::new(), tr!("Remarque : {0}", note)]);
    }
    let found = analyze(data);
    if !found.is_empty() {
        lines.extend([String::new(), bar.clone(), tr!("CONSTATS — {0}", summary_text(&found)).to_uppercase(), bar.clone()]);
        for item in &found {
            lines.extend([String::new(), format!("[{}] {}", item.label(), item.title)]);
            lines.extend(item.detail.lines().map(|l| format!("    {l}")));
            if !item.advice.is_empty() {
                lines.push(format!("    → {}", item.advice));
            }
        }
    }
    for (page, sections) in build_all(data) {
        lines.extend([String::new(), bar.clone(), translate(page).to_uppercase(), bar.clone()]);
        for section in sections {
            lines.extend([String::new(), section.title.clone(), "-".repeat(section.title.chars().count())]);
            let width = section.rows.iter().map(|r| r.label.chars().count()).max().unwrap_or(0);
            lines.extend(section.rows.iter().map(|r| format!("{:<width$} : {}", r.label, r.value)));
            if !section.note.is_empty() {
                lines.push(format!("({})", section.note));
            } else if section.rows.is_empty() {
                lines.push(tr!("(Aucune information détectée.)"));
            }
            if !section.tip.is_empty() {
                lines.push(section.tip);
            }
        }
    }
    lines.join("\n") + "\n"
}

pub fn to_html(data: &Value) -> String {
    let (title, subtitle) = header(data);
    let css = include_str!("../assets/report.css");
    let mut parts = vec![
        "<!DOCTYPE html>".to_string(),
        format!("<html lang=\"{}\"><head><meta charset=\"utf-8\"><title>{}</title><style>{css}</style></head><body>", language(), esc(&title)),
        format!("<h1>{}</h1><p class=\"meta\">{}</p>", esc(&title), esc(&subtitle)),
    ];
    if let Some(note) = note(data) {
        parts.push(format!("<p class=\"note\">{}</p>", esc(&note)));
    }
    let found = analyze(data);
    if !found.is_empty() {
        parts.push(format!("<h2>{}</h2><div class=\"findings\">", esc(&tr!("Constats — {0}", summary_text(&found)))));
        for item in &found {
            let detail: Vec<String> = item.detail.lines().map(esc).collect();
            let advice = if item.advice.is_empty() { String::new() } else { format!("<p class=\"advice\">→ {}</p>", esc(&item.advice)) };
            parts.push(format!(
                "<div class=\"finding {}\"><span class=\"chip\">{}</span><strong>{}</strong><p>{}</p>{advice}</div>",
                item.level.key(),
                esc(&item.label()),
                esc(&item.title),
                detail.join("<br>")
            ));
        }
        parts.push("</div>".into());
    }
    for (page, sections) in build_all(data) {
        parts.push(format!("<h2>{}</h2>", esc(&translate(page))));
        for section in sections {
            parts.push(format!("<h3>{}</h3>", esc(&section.title)));
            if !section.rows.is_empty() {
                let cells: String = section.rows.iter().map(|r| format!("<tr><td>{}</td><td>{}</td></tr>", esc(&r.label), esc(&r.value))).collect();
                parts.push(format!("<table>{cells}</table>"));
            }
            if !section.note.is_empty() || section.rows.is_empty() {
                let note = if section.note.is_empty() { tr!("Aucune information détectée.") } else { section.note.clone() };
                parts.push(format!("<p class=\"note\">{}</p>", esc(&note)));
            }
            if !section.tip.is_empty() {
                parts.push(format!("<p class=\"meta\">{}</p>", esc(&section.tip)));
            }
        }
    }
    parts.push("</body></html>".into());
    parts.join("\n") + "\n"
}

/// Contenu du rapport pour une extension (json par défaut). — Report content for an extension (json by default).
pub fn render(data: &Value, extension: &str) -> String {
    match extension {
        "txt" => to_text(data),
        "html" | "htm" => to_html(data),
        _ => to_json(data),
    }
}

pub fn extension(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// Une extension inconnue devient .json. — An unknown extension becomes .json.
pub fn resolve_path(path: &Path) -> PathBuf {
    let known = extension(path);
    if known == "htm" || FORMATS.iter().any(|(e, _)| *e == known) {
        return path.to_path_buf();
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".json");
    path.with_file_name(name)
}

pub fn save(data: &Value, path: &Path) -> std::io::Result<PathBuf> {
    let target = resolve_path(path);
    match extension(&target).as_str() {
        "pdf" => crate::pdf::write(data, &target)?,
        other => std::fs::write(&target, render(data, other))?,
    }
    Ok(target)
}

/// Relit un export JSON d'Atlas PC Monitor. — Reads back an Atlas PC Monitor JSON export.
pub fn load(path: &Path) -> Result<Value, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let data: Value = serde_json::from_str(raw.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    if data.get("system").is_some() {
        Ok(data)
    } else {
        Err(tr!("ce fichier n'est pas un rapport JSON d'Atlas PC Monitor"))
    }
}
