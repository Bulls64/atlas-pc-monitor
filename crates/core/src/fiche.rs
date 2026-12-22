//! Fiche d'intervention : une page HTML A4, prête à imprimer. Les champs vides s'impriment comme des zones à remplir.
//!
//! Intervention sheet: an A4 HTML page, ready to print. Empty fields print as areas to fill in by hand.

use chrono::Local;
use serde_json::Value;

use crate::findings::{battery_wear, count, round, summary_text, Finding, FIX, INFO, OK, WATCH};
use crate::formatting::{self as f, escape as esc};
use crate::i18n::language;
use crate::pages::has_media;
use crate::val::{first, get, rows, text, text_or_empty, truthy};

#[derive(Clone, Default, Debug)]
pub struct FicheInfo {
    pub technician: String,
    pub client: String,
    pub contact: String,
    pub reference: String,
    pub request: String,
    pub work: String,
    pub recommendations: String,
}

/// Référence proposée : date et heure de l'analyse. — Default reference: date and time of the analysis.
pub fn default_reference(data: &Value) -> String {
    let moment = get(data, "captured_at").as_str().and_then(f::parse_moment).unwrap_or_else(|| Local::now().naive_local());
    moment.format("INT-%Y%m%d-%H%M").to_string()
}

/// Valeurs renseignées séparées par « · ». — Filled-in values separated by "·".
fn join(parts: &[String]) -> String {
    let trimmed: Vec<&str> = parts.iter().map(|p| p.trim()).collect();
    f::dots(&trimmed)
}

fn raw(v: &Value, key: &str) -> String {
    let value = get(v, key);
    if value.is_null() {
        String::new()
    } else {
        text(value)
    }
}

pub fn machine_rows(data: &Value) -> Vec<(String, String)> {
    let (host, machine, bios, system) = (get(data, "system"), get(data, "machine"), get(data, "bios"), get(data, "os"));
    let sticks = rows(data, "ram");
    let mut list: Vec<(String, String)> = vec![];
    let mut add = |label: String, value: String| {
        if !value.is_empty() && value != f::EMPTY {
            list.push((label, value));
        }
    };
    add(tr!("Nom du poste"), f::clean(get(host, "computer")));
    add(tr!("Fabricant et modèle"), join(&[raw(machine, "Manufacturer"), raw(machine, "Model"), raw(machine, "SystemFamily")]));
    add(tr!("Numéro de série"), f::clean(get(bios, "SerialNumber")));
    let build = if truthy(get(system, "BuildNumber")) { tr!("build {0}", raw(system, "BuildNumber")) } else { String::new() };
    let mut windows = join(&[raw(system, "Caption"), raw(system, "DisplayVersion"), build]);
    let product = first(data, "license");
    if truthy(product) {
        windows = join(&[windows, f::fmt_code(get(product, "LicenseStatus"), f::LICENSE_STATUS)]);
    }
    add(tr!("Windows"), if windows.is_empty() { f::clean(get(host, "platform")) } else { windows });
    let cpu = first(data, "cpu");
    let cores = if truthy(get(cpu, "NumberOfCores")) { tr!("{0} cœurs", raw(cpu, "NumberOfCores")) } else { String::new() };
    add(tr!("Processeur"), join(&[raw(cpu, "Name"), cores]));
    let mut memory = vec![f::fmt_binary(get(get(data, "memory"), "installed"))];
    if !sticks.is_empty() {
        memory.push(tr!("{0} barrette(s)", sticks.len()));
    }
    memory.extend(f::memory_types(&sticks));
    add(tr!("Mémoire"), join(&memory));
    for disk in rows(data, "disks") {
        let kind = if has_media(disk) { f::fmt_media(get(disk, "MediaType")) } else { String::new() };
        let health = match text_or_empty(get(disk, "Health")).to_lowercase().as_str() {
            "healthy" => tr!("sain"),
            "warning" => tr!("en alerte"),
            "unhealthy" => tr!("défaillant"),
            _ => String::new(),
        };
        add(tr!("Disque"), join(&[raw(disk, "Model"), f::fmt_decimal(get(disk, "Size")), kind, health]));
    }
    let gpus: Vec<String> = rows(data, "gpu").iter().map(|g| f::clean(get(g, "Name"))).collect();
    add(if gpus.len() < 2 { tr!("Carte graphique") } else { tr!("Cartes graphiques") }, f::joined(&gpus, " + "));
    for wear in rows(data, "battery").iter().filter_map(|b| battery_wear(b)) {
        add(tr!("Batterie"), tr!("usure {0} %", round(wear)));
    }
    add(tr!("BIOS / UEFI"), join(&[raw(bios, "Version"), f::fmt_date(get(bios, "ReleaseDate"))]));
    list
}

fn text_block(value: &str) -> String {
    match value.trim() {
        "" => "<div class=\"free blank\"></div>".into(),
        filled => format!("<div class=\"free\">{}</div>", esc(filled)),
    }
}

fn finding_html(item: &Finding) -> String {
    let detail: Vec<String> = item.detail.lines().map(esc).collect();
    let advice = if item.advice.is_empty() { String::new() } else { format!("<div class=\"advice\">→ {}</div>", esc(&item.advice)) };
    format!(
        "<div class=\"finding {}\"><span class=\"chip\">{}</span><strong>{}</strong><div class=\"detail\">{}</div>{advice}</div>",
        item.level.key(),
        esc(&item.label()),
        esc(&item.title),
        detail.join("<br>")
    )
}

/// Échappe un libellé sans toucher aux guillemets. — Escapes a label without touching the quotes.
fn plain(value: String) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn to_html(data: &Value, info: &FicheInfo, found: &[Finding]) -> String {
    let stamp = f::fmt_stamp(get(data, "captured_at"));
    let reference = match info.reference.trim() {
        "" => default_reference(data),
        given => given.to_string(),
    };
    let computer = text_or_empty(get(get(data, "system"), "computer"));
    let party = |label: String, values: &[&str]| {
        let lines: Vec<String> = values.iter().map(|v| v.trim()).filter(|v| !v.is_empty()).map(esc).collect();
        format!("<div class=\"box\"><span class=\"label\">{label}</span>{}</div>", lines.join("<br>"))
    };
    let machine: String = machine_rows(data).iter().map(|(l, v)| format!("<tr><td>{}</td><td>{}</td></tr>", esc(l), esc(v))).collect();
    let titles = |level| found.iter().filter(|i| i.level == level).map(|i| i.title.clone()).collect::<Vec<_>>().join(" · ");
    let alerts: String = found.iter().filter(|i| i.is_alert()).map(finding_html).collect();
    let mut findings = if !alerts.is_empty() {
        alerts
    } else if !found.is_empty() {
        format!("<p class=\"ok-line\">{}</p>", esc(&tr!("Aucun point à corriger ni à surveiller.")))
    } else {
        format!("<p class=\"ok-line\" style=\"color:#637386\">{}</p>", esc(&tr!("Diagnostic automatique indisponible (inventaire Windows non lu).")))
    };
    let (notes, oks) = (titles(INFO), titles(OK));
    if !notes.is_empty() {
        findings += &format!("<p class=\"notes\">{}</p>", esc(&tr!("À noter : {0}", notes)));
    }
    if !oks.is_empty() {
        findings += &format!("<p class=\"ok-line\">✓ {}</p>", esc(&oks));
    }
    let verdict = if count(found, FIX) + count(found, WATCH) > 0 {
        format!(" — {}", esc(&summary_text(found)))
    } else if !found.is_empty() {
        format!(" — {}", esc(&tr!("Rien à signaler")))
    } else {
        String::new()
    };
    let note = crate::export::note(data).map(|n| format!("<p class=\"ok-line\" style=\"color:#98620a\">{}</p>", esc(&n))).unwrap_or_default();
    let masked = if truthy(get(data, "anonymized")) { format!("<br>{}", esc(&tr!("Identifiants masqués"))) } else { String::new() };
    let meta = tr!("Référence <strong>{0}</strong><br>Diagnostic du <strong>{1}</strong>", esc(&reference), esc(&stamp));
    let footer = esc(&tr!("Généré par Atlas PC Monitor {0} le {1}", crate::VERSION, f::fmt_day(Local::now().naive_local(), true)));
    format!(
        r#"<!DOCTYPE html>
<html lang="{lang}"><head><meta charset="utf-8"><title>{title} — {computer}</title><style>{css}</style></head>
<body>
<div class="toolbar"><button onclick="window.print()">{print}</button></div>
<div class="sheet">
<header>
  <h1>{heading}</h1>
  <div class="meta">{meta}{masked}</div>
</header>
<div class="parties">
  {client}
  {technician}
</div>
<h2>{request_title}</h2>
{request}
<h2>{machine_title}</h2>
<table>{machine}</table>
<h2>{diagnosis}{verdict}</h2>
{note}{findings}
<h2>{work_title}</h2>
{work}
<h2>{recommendations_title}</h2>
{recommendations}
<div class="signatures">
  <div class="box"><span class="label">{sign_tech}</span></div>
  <div class="box"><span class="label">{sign_client}</span></div>
</div>
<footer>{footer}</footer>
</div>
</body></html>
"#,
        lang = language(),
        title = esc(&tr!("Fiche d'intervention {0}", reference)),
        computer = esc(&computer),
        css = include_str!("../assets/fiche.css"),
        print = plain(tr!("Imprimer ou enregistrer en PDF")),
        heading = plain(tr!("Fiche d'intervention")),
        client = party(plain(tr!("Client")), &[&info.client, &info.contact]),
        technician = party(plain(tr!("Technicien")), &[&info.technician]),
        request_title = plain(tr!("Demande du client")),
        request = text_block(&info.request),
        machine_title = plain(tr!("Poste diagnostiqué")),
        diagnosis = plain(tr!("Diagnostic automatique")),
        work_title = plain(tr!("Travaux réalisés")),
        work = text_block(&info.work),
        recommendations_title = plain(tr!("Recommandations")),
        recommendations = text_block(&info.recommendations),
        sign_tech = plain(tr!("Signature du technicien")),
        sign_client = plain(tr!("Signature du client")),
    )
}
