//! Sorties de référence : pages, constats, exports, fiche et comparaison, au caractère près, sur six inventaires et dans
//! les deux langues. Elles viennent de la version Python (1.3.0), que la version Rust reproduit. Après un changement voulu :
//!     ATLAS_UPDATE_REFERENCE=1 cargo test -p atlas-core --test reference
//! puis relire la différence avec git.
//!
//! Reference outputs: pages, findings, exports, sheet and comparison, to the character, on six inventories and in both
//! languages. They come from the Python version (1.3.0), which the Rust version reproduces. After an intended change, run
//! the command above, then review the difference with git.

use atlas_core::fiche::FicheInfo;
use atlas_core::*;
use serde_json::{json, Value};

fn snapshot(data: &Value, other: &Value) -> Value {
    let found = findings::analyze(data);
    let shared = privacy::anonymize(data);
    let info = FicheInfo {
        technician: "Chris".into(),
        client: "Mme <Dupont>".into(),
        contact: "06".into(),
        request: "PC lent\n& bruyant".into(),
        recommendations: "- a : b".into(),
        ..Default::default()
    };
    let map = |list: Vec<(String, Value)>| Value::Object(list.into_iter().collect());
    json!({
        "findings": found.iter().map(|i| json!([i.level.key(), i.topic, i.title, i.detail, i.advice, i.page])).collect::<Vec<_>>(),
        "summary": findings::summary_text(&found),
        "pages": map(pages::build_all(data).into_iter().map(|(p, secs)| (p.to_string(), json!(secs.iter().map(|s| {
            json!([s.title, s.note, s.tip, s.rows.iter().map(|r| json!([r.label, r.value, r.volatile])).collect::<Vec<_>>()])
        }).collect::<Vec<_>>()))).collect()),
        "headings": map(pages::DETAIL_PAGES.iter().map(|p| (p.to_string(), json!(model::page_heading(data, p)))).collect()),
        "chips": map(model::board_chips(data, &found).into_iter().map(|c| {
            (c.key.to_string(), json!([c.designator, c.title, c.lines, c.issue, c.level.map(|l| l.key()), c.page]))
        }).collect()),
        "labels": model::board_labels(data),
        "sticks": model::stick_views(data).iter().map(|v| json!([v.slot, v.bank, v.spec, v.odd])).collect::<Vec<_>>(),
        "table": model::stick_table(data),
        "routes": model::upgrade_routes(data).map(|r| r.1).unwrap_or_default().iter().map(|r| json!([r.0, r.1, r.2])).collect::<Vec<_>>(),
        "text": export::to_text(data), "html": export::to_html(data), "json": export::to_json(data),
        "shared_text": export::to_text(&shared), "shared": shared,
        "fiche": fiche::to_html(data, &info, &found).split("<footer>").next().unwrap(),
        "diff": pages::diff_reports(other, data),
        "search": pages::search(data, "memoire go").iter().map(|(p, s, r)| json!([p, s, r.label])).collect::<Vec<_>>(),
        "reference": fiche::default_reference(data),
    })
}

/// Un seul test : la langue est globale. — A single test: the language is global.
#[test]
fn same_output_as_reference() {
    std::env::set_var("ATLAS_FORCE_WINDOWS", "1");
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/reference");
    let load = |name: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(format!("{folder}/{name}.json")).unwrap()).unwrap() };
    let reference = load("portable")["data"].clone();
    let update = std::env::var_os("ATLAS_UPDATE_REFERENCE").is_some();
    let mut problems = vec![];
    let mut compared = 0;
    for name in ["portable", "abime", "virtuelle", "tour", "soude", "lpddr"] {
        let mut golden = load(name);
        let payload = golden["payload"].to_string();
        i18n::set_language("fr");
        let mut scanned = collect::scan_with(|| Ok((0, payload, String::new())));
        for key in ["captured_at", "scan_seconds", "system"] {
            scanned[key] = golden["data"][key].clone();
        }
        if scanned != golden["data"] {
            problems.push(format!("{name} : inventaire normalisé différent"));
        }
        for language in ["fr", "en"] {
            i18n::set_language(language);
            let mine = snapshot(&scanned, &reference);
            if update {
                golden[language] = mine;
                continue;
            }
            for (key, expected) in golden[language].as_object().unwrap() {
                compared += 1;
                if &mine[key] != expected {
                    let (a, b) = (expected.to_string(), mine[key].to_string());
                    let at = a.chars().zip(b.chars()).position(|(x, y)| x != y).unwrap_or(0).saturating_sub(60);
                    let cut = |s: &str| s.chars().skip(at).take(170).collect::<String>();
                    problems.push(format!("{name}/{language}/{key}\n   attendu : {}\n   obtenu :  {}", cut(&a), cut(&b)));
                }
            }
        }
        if update {
            std::fs::write(format!("{folder}/{name}.json"), serde_json::to_string_pretty(&golden).unwrap() + "\n").unwrap();
        }
    }
    println!("{compared} sorties comparées");
    assert!(problems.is_empty(), "{} différences :\n{}", problems.len(), problems.join("\n"));
}

/// Tous les textes passés à tr! existent dans le catalogue anglais. — Every text given to tr! exists in the English catalog.
#[test]
fn every_text_is_translated() {
    let mut missing = vec![];
    let call = regex::Regex::new(r#"\btr!\(\s*"((?:[^"\\]|\\.)*)""#).unwrap();
    for folder in ["src", "../gui/src", "../gui/src/ui", "../cli/src"] {
        let Ok(files) = std::fs::read_dir(format!("{}/{folder}", env!("CARGO_MANIFEST_DIR"))) else { continue };
        for file in files.flatten().filter(|f| f.path().extension().is_some_and(|e| e == "rs")) {
            let source = std::fs::read_to_string(file.path()).unwrap();
            for found in call.captures_iter(&source) {
                let text = found[1].replace("\\\"", "\"").replace("\\n", "\n");
                if !i18n::catalog().contains_key(&text) {
                    missing.push(format!("{} : {text}", file.path().display()));
                }
            }
        }
    }
    assert!(missing.is_empty(), "textes absents du catalogue :\n{}", missing.join("\n"));
}

/// La version du code a sa section datée dans le CHANGELOG, dans les deux langues.
/// The version in the code has its dated section in the CHANGELOG, in both languages.
#[test]
fn changelog_describes_this_version() {
    let heading = format!("## [{VERSION}] - ");
    assert!(changelog::CHANGELOG.lines().any(|l| l.strip_prefix(&heading).is_some_and(|date| date.len() == 10)), "{heading}");
    let (french, english) = (changelog::notes("fr"), changelog::notes("en"));
    assert!(!french.is_empty() && !english.is_empty() && french != english);
}

/// Une collecte en échec garde l'application utilisable et explique pourquoi. — A failed collection keeps the app usable and says why.
#[test]
fn failed_collection_is_explained() {
    for output in [(1, String::new(), "accès refusé".to_string()), (0, "pas du JSON".into(), String::new()), (0, "[]".into(), String::new())] {
        let data = collect::scan_with(|| Ok(output));
        assert!(data["note"].as_str().is_some_and(|n| !n.is_empty()));
        assert!(!export::to_text(&data).is_empty() && export::to_html(&data).contains("<html"));
        findings::analyze(&data);
    }
}

/// Le PDF est écrit en entier, polices comprises. — The PDF is written in full, fonts included.
#[test]
fn pdf_is_written() {
    let data = export::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/exemple.json"))).unwrap();
    let path = std::env::temp_dir().join(format!("atlas-test-{}.pdf", std::process::id()));
    export::save(&data, &path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert!(bytes.starts_with(b"%PDF") && bytes.len() > 10_000);
}
