//! Vérifie un inventaire réel fait sous Windows (AtlasPCMonitor.exe --json -o scan.json) :
//!     cargo run -p atlas-core --example check_scan -- scan.json
//! Écrit un résumé Markdown et sort en erreur si la collecte a échoué, si une source indispensable est vide, si une
//! page ou un export ne se construit pas, ou si le mode partage laisse passer un identifiant.
//!
//! Checks a real inventory made on Windows (AtlasPCMonitor.exe --json -o scan.json), with the command above.
//! Writes a Markdown summary and fails if the collection failed, if a required source is empty, if a page or an export
//! cannot be built, or if sharing mode lets an identifier through.

use atlas_core::fiche::FicheInfo;
use atlas_core::val::{get, rows, text_or_empty, truthy};
use atlas_core::{export, fiche, findings, pages, privacy};
use serde_json::Value;

/// Sans elles, l'outil n'a pas de sens : bloquant. — Without them, the tool makes no sense: blocking.
const REQUIRED: [&str; 6] = ["os", "cpu", "disks", "volumes", "machine", "board"];
/// Souvent absentes sur une machine virtuelle : simple avertissement. — Often missing on a virtual machine: warning only.
const OPTIONAL: [&str; 12] =
    ["bios", "ram", "memoryarray", "gpu", "adapters", "network", "monitors", "audio", "battery", "tpm", "secureboot", "license"];
const PLACEHOLDERS: [&str; 4] = ["none", "to be filled by o.e.m.", "default string", "0"];

/// Valeurs que le mode partage doit faire disparaître. — Values that sharing mode must make disappear.
fn secrets_of(data: &Value) -> Vec<String> {
    let mut found = vec![];
    for section in ["bios", "board", "ram", "disks", "monitors"] {
        let value = get(data, section);
        let items: Vec<&Value> = value.as_array().map(|list| list.iter().collect()).unwrap_or_else(|| vec![value]);
        for key in ["SerialNumber", "Serial"] {
            let serials = items.iter().map(|item| text_or_empty(get(item, key)).trim().to_string());
            found.extend(serials.filter(|s| s.chars().count() >= 4 && !PLACEHOLDERS.contains(&s.to_lowercase().as_str())));
        }
    }
    found.extend(rows(data, "adapters").iter().map(|a| text_or_empty(get(a, "MacAddress"))));
    found.push(text_or_empty(get(get(data, "system"), "computer")));
    found.retain(|s| !s.is_empty());
    found
}

fn main() {
    let path = std::env::args().nth(1).expect("check_scan scan.json");
    let raw = std::fs::read_to_string(&path).expect("lecture — read");
    let data: Value = serde_json::from_str(&raw).expect("JSON");
    let mut problems = vec![];
    let note = text_or_empty(get(&data, "note"));
    if !note.is_empty() {
        problems.push(format!("Collecte en échec : {note}"));
    }
    problems.extend(REQUIRED.iter().filter(|k| !truthy(get(&data, k))).map(|k| format!("Source indispensable vide : {k}")));

    let os = get(&data, "os");
    let show = |value: &Value| if value.is_null() { "?".to_string() } else { text_or_empty(value) };
    println!("## Inventaire Windows réel\n");
    println!("- Windows : {} {} (build {})", show(get(os, "Caption")), show(get(os, "DisplayVersion")), show(get(os, "BuildNumber")));
    println!("- Session administrateur : {}", show(get(&data, "admin")));
    println!("- Durée totale : {} s, dont PowerShell {} ms\n", show(get(&data, "scan_seconds")), show(get(&data, "powershell_ms")));
    let mut timings: Vec<(&String, i64)> =
        get(&data, "timings").as_object().map(|t| t.iter().map(|(k, v)| (k, v.as_f64().unwrap_or(0.) as i64)).collect()).unwrap_or_default();
    if timings.is_empty() {
        problems.push("Aucun chronométrage dans le JSON".into());
    }
    timings.sort_by_key(|(_, ms)| -ms);
    println!("| Source | Durée (ms) | Éléments | Erreur |\n| --- | ---: | ---: | --- |");
    for (name, ms) in timings {
        let value = get(&data, name);
        let count = value.as_array().map(Vec::len).unwrap_or(truthy(value) as usize);
        println!("| {name} | {ms} | {count} | {} |", text_or_empty(get(get(&data, "errors"), name)));
    }

    // Une panique ici est voulue : c'est ce qui casse sur des données réelles.
    // A panic here is intended: it is what breaks on real data.
    let built = pages::build_all(&data);
    let lines: usize = built.iter().flat_map(|(_, sections)| sections).map(|s| s.rows.len()).sum();
    let found = findings::analyze(&data);
    println!("\n- Pages : {} construites, {lines} lignes", built.len());
    println!("- Constats : {} ({} au total)", findings::summary_text(&found), found.len());
    for item in &found {
        println!("  - [{}] {}", item.label(), item.title);
    }
    for extension in ["json", "txt", "html"] {
        if export::render(&data, extension).is_empty() {
            problems.push(format!("Export {extension} vide"));
        }
    }
    let shared = privacy::anonymize(&data);
    let dumped = [shared.to_string(), export::to_text(&shared), fiche::to_html(&shared, &FicheInfo::default(), &findings::analyze(&shared))].concat();
    let secrets = secrets_of(&data);
    let leaks = secrets.iter().filter(|s| dumped.contains(s.as_str())).count();
    if leaks > 0 {
        problems.push(format!("Mode partage : {leaks} identifiant(s) encore visibles"));
    } else {
        println!("- Mode partage : {} identifiant(s) masqué(s), aucune fuite", secrets.len());
    }
    let missing: Vec<&str> = OPTIONAL.into_iter().filter(|k| !truthy(get(&data, k))).collect();
    if !missing.is_empty() {
        println!("\nSources vides (normal sur une machine virtuelle) : {}", missing.join(", "));
    }
    if problems.is_empty() {
        println!("\n### Résultat : OK");
    } else {
        println!("\n### Résultat");
        problems.iter().for_each(|p| println!("- ÉCHEC : {p}"));
        std::process::exit(1);
    }
}
