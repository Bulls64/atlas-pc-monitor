//! Mise en forme des valeurs : fonctions pures, sans interface ni accès système.
//!
//! Value formatting: pure functions, with no interface and no system access.

use std::collections::BTreeSet;

use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};
use serde_json::Value;

use crate::i18n::{is_english, translate};
use crate::val::{get, num, text, truthy};

pub const EMPTY: &str = "—";
type Table = &'static [(i64, &'static str)];

pub const MEMORY_TYPES: Table = &[
    (20, "DDR"),
    (21, "DDR2"),
    (24, "DDR3"),
    (26, "DDR4"),
    (27, "LPDDR"),
    (28, "LPDDR2"),
    (29, "LPDDR3"),
    (30, "LPDDR4"),
    (34, "DDR5"),
    (35, "LPDDR5"),
];
pub const FORM_FACTORS: Table = &[(8, "DIMM"), (12, "SO-DIMM")];
const MEDIA_TYPES: Table = &[(0, "Non précisé"), (3, "Disque dur (HDD)"), (4, "SSD"), (5, "SCM")];
const BUS_TYPES: Table = &[
    (1, "SCSI"),
    (2, "ATAPI"),
    (3, "ATA"),
    (6, "Fibre Channel"),
    (7, "USB"),
    (8, "RAID"),
    (9, "iSCSI"),
    (10, "SAS"),
    (11, "SATA"),
    (12, "SD"),
    (13, "MMC"),
    (15, "Stockage virtuel"),
    (16, "Espaces de stockage"),
    (17, "NVMe"),
];
pub const BATTERY_STATUS: Table = &[
    (1, "Sur batterie"),
    (2, "Sur secteur"),
    (3, "Chargée"),
    (4, "Faible"),
    (5, "Critique"),
    (6, "En charge"),
    (7, "En charge (niveau élevé)"),
    (8, "En charge (niveau faible)"),
    (9, "En charge (niveau critique)"),
    (11, "Partiellement chargée"),
];
pub const LICENSE_STATUS: Table = &[
    (0, "Sans licence"),
    (1, "Activé"),
    (2, "Période de grâce initiale"),
    (3, "Période de grâce (matériel modifié)"),
    (4, "Période de grâce (copie non authentique)"),
    (5, "Notification"),
    (6, "Période de grâce étendue"),
];
/// Codes ConfigManagerErrorCode (les « points jaunes » du Gestionnaire de périphériques).
/// ConfigManagerErrorCode codes (the "yellow exclamation marks" of Device Manager).
const PNP_ERRORS: Table = &[
    (1, "mal configuré"),
    (3, "pilote endommagé ou mémoire insuffisante"),
    (10, "le périphérique ne peut pas démarrer"),
    (12, "ressources insuffisantes"),
    (14, "redémarrage nécessaire"),
    (18, "pilotes à réinstaller"),
    (19, "configuration du registre endommagée"),
    (21, "suppression en cours"),
    (22, "désactivé"),
    (24, "absent ou mal détecté"),
    (28, "pilote non installé"),
    (31, "Windows ne peut pas charger les pilotes"),
    (32, "service du pilote désactivé"),
    (37, "le pilote a signalé un échec"),
    (39, "pilote endommagé ou manquant"),
    (41, "pilote chargé mais matériel introuvable"),
    (43, "arrêté après avoir signalé des problèmes"),
    (45, "non connecté actuellement"),
    (47, "préparé pour un retrait sécurisé"),
    (48, "pilote bloqué (incompatible)"),
    (52, "signature du pilote non vérifiable"),
];

fn lookup(table: Table, code: i64) -> Option<&'static str> {
    table.iter().find(|(k, _)| *k == code).map(|(_, v)| *v)
}

pub fn pnp_error(code: i64) -> String {
    translate(lookup(PNP_ERRORS, code).unwrap_or("erreur inconnue"))
}

/// Nombre sans « ,0 » inutile : virgule en français, point en anglais.
/// Number without a useless ",0": comma in French, point in English.
pub fn fmt_number(number: f64, digits: usize) -> String {
    let mut out = format!("{number:.digits$}");
    if out.contains('.') {
        out = out.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if is_english() {
        out
    } else {
        out.replace('.', ",")
    }
}

fn fmt_bytes(value: Option<f64>, base: f64) -> String {
    let Some(mut number) = value.filter(|n| *n >= 0.0) else { return EMPTY.into() };
    let units = if is_english() { ["B", "KB", "MB", "GB", "TB", "PB"] } else { ["o", "Ko", "Mo", "Go", "To", "Po"] };
    let mut unit = 0;
    while number >= base && unit < units.len() - 1 {
        number /= base;
        unit += 1;
    }
    format!("{} {}", fmt_number(number, if unit > 0 { 1 } else { 0 }), units[unit])
}

/// Base 1024 (mémoire vive, VRAM), comme le fait Windows. — Base 1024 (RAM, VRAM), the way Windows does.
pub fn binary(value: Option<f64>) -> String {
    fmt_bytes(value, 1024.0)
}

pub fn fmt_binary(value: &Value) -> String {
    binary(num(value))
}

/// Base 1000 (capacité commerciale des disques). — Base 1000 (advertised capacity of drives).
pub fn decimal(value: Option<f64>) -> String {
    fmt_bytes(value, 1000.0)
}

pub fn fmt_decimal(value: &Value) -> String {
    decimal(num(value))
}

pub fn fmt_mhz(value: &Value) -> String {
    match num(value) {
        Some(n) if n >= 1000.0 => format!("{} GHz", fmt_number(n / 1000.0, 2)),
        Some(n) if n > 0.0 => format!("{} MHz", fmt_number(n, 0)),
        _ => EMPTY.into(),
    }
}

/// Débit mémoire : Windows dit « MHz », mais ce sont des MT/s. — Memory data rate: Windows says "MHz", but these are MT/s.
pub fn fmt_mts(value: &Value) -> String {
    match num(value) {
        Some(n) if n > 0.0 => format!("{} MT/s", n as i64),
        _ => EMPTY.into(),
    }
}

pub fn percent(value: Option<f64>) -> String {
    match value {
        Some(n) if is_english() => format!("{}%", fmt_number(n, 0)),
        Some(n) => format!("{} %", fmt_number(n, 0)),
        None => EMPTY.into(),
    }
}

pub fn fmt_percent(value: &Value) -> String {
    percent(num(value))
}

pub fn fmt_celsius(value: &Value) -> String {
    num(value).map(|n| format!("{} °C", fmt_number(n, 1))).unwrap_or_else(|| EMPTY.into())
}

pub fn fmt_bool(value: &Value) -> String {
    if value.is_null() || value.as_str() == Some("") {
        return EMPTY.into();
    }
    if truthy(value) {
        tr!("Oui")
    } else {
        tr!("Non")
    }
}

/// Traduit un code numérique CIM ; garde la valeur brute s'il est inconnu.
/// Translates a numeric CIM code; keeps the raw value if it is unknown.
pub fn fmt_code(value: &Value, table: Table) -> String {
    let Some(number) = num(value) else {
        return if value.is_null() || value.as_str() == Some("") { EMPTY.into() } else { text(value).trim().to_string() };
    };
    code_text(number as i64, table)
}

pub fn code_text(code: i64, table: Table) -> String {
    match lookup(table, code) {
        Some(name) => translate(name),
        None => tr!("Code {0}", code),
    }
}

fn word(value: &Value) -> Option<String> {
    let raw = value.as_str()?.trim();
    let digits = !raw.is_empty() && raw.chars().all(|c| c.is_ascii_digit());
    (!digits).then(|| raw.to_string())
}

pub fn fmt_media(value: &Value) -> String {
    let Some(raw) = word(value) else { return fmt_code(value, MEDIA_TYPES) };
    match raw.to_lowercase().as_str() {
        "hdd" => tr!("Disque dur (HDD)"),
        "ssd" => "SSD".into(),
        "scm" => "SCM".into(),
        "unspecified" => tr!("Non précisé"),
        "" => EMPTY.into(),
        _ => raw,
    }
}

pub fn fmt_bus(value: &Value) -> String {
    match word(value) {
        Some(raw) if raw.is_empty() => EMPTY.into(),
        Some(raw) => raw,
        None => fmt_code(value, BUS_TYPES),
    }
}

/// Date ISO, fuseau ignoré. — ISO date, time zone ignored.
pub fn parse_moment(value: &str) -> Option<NaiveDateTime> {
    if value.len() == 10 {
        return NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()?.and_hms_opt(0, 0, 0);
    }
    if !value.is_char_boundary(10) || value.len() < 16 {
        return None;
    }
    let mut time = value.get(11..)?;
    if let Some(stripped) = time.strip_suffix('Z') {
        time = stripped;
    } else if let Some(at) = time.find(['+', '-']) {
        time = &time[..at];
    }
    let day = NaiveDate::parse_from_str(value.get(..10)?, "%Y-%m-%d").ok()?;
    let parts: Vec<&str> = time.split(['.', ',']).next()?.split(':').collect();
    let n = |i: usize| parts.get(i).map_or(Some(0), |p| p.parse::<u32>().ok());
    day.and_hms_opt(n(0)?, n(1)?, n(2)?)
}

/// JJ/MM/AAAA [HH:MM] ; en anglais, AAAA-MM-JJ [HH:MM]. — DD/MM/YYYY [HH:MM]; in English, YYYY-MM-DD [HH:MM].
pub fn fmt_date(value: &Value) -> String {
    match value.as_str() {
        None | Some("") => EMPTY.into(),
        Some(raw) => match parse_moment(raw) {
            Some(moment) => fmt_day(moment, raw.chars().count() > 10),
            None => raw.to_string(),
        },
    }
}

pub fn fmt_day(day: NaiveDateTime, with_time: bool) -> String {
    let date = if is_english() {
        format!("{:04}-{:02}-{:02}", day.year(), day.month(), day.day())
    } else {
        format!("{:02}/{:02}/{:04}", day.day(), day.month(), day.year())
    };
    if with_time {
        format!("{date} {:02}:{:02}", day.hour(), day.minute())
    } else {
        date
    }
}

pub fn fmt_uptime(boot: &Value, now: &Value) -> String {
    let (Some(boot), Some(now)) = (boot.as_str().and_then(parse_moment), now.as_str().and_then(parse_moment)) else {
        return EMPTY.into();
    };
    let minutes = (now - boot).num_seconds().div_euclid(60);
    if minutes < 0 {
        return EMPTY.into();
    }
    let (days, hours, mins) = (minutes / 1440, minutes % 1440 / 60, minutes % 60);
    if days > 0 {
        tr!("{0} j {1} h", days, hours)
    } else if hours > 0 {
        tr!("{0} h {1} min", hours, mins)
    } else {
        tr!("{0} min", mins)
    }
}

/// Diagonale en pouces depuis les dimensions EDID en cm. — Diagonal in inches from the EDID dimensions in cm.
pub fn fmt_diagonal(width: &Value, height: &Value) -> String {
    let (Some(w), Some(h)) = (num(width).filter(|n| *n != 0.0), num(height).filter(|n| *n != 0.0)) else { return EMPTY.into() };
    let inches = (w * w + h * h).sqrt() / 2.54;
    tr!("{0} pouces ({1} × {2} cm)", fmt_number(inches, 1), fmt_number(w, 0), fmt_number(h, 0))
}

/// Horodatage « captured_at » dans la langue courante. — "captured_at" timestamp in the current language.
pub fn fmt_stamp(value: &Value) -> String {
    let raw: String = crate::val::text_or_empty(value).chars().take(19).collect();
    fmt_date(&Value::String(raw))
}

pub fn fmt_memory_type(value: &Value) -> String {
    match num(value) {
        Some(n) if n as i64 > 2 => code_text(n as i64, MEMORY_TYPES),
        _ => EMPTY.into(),
    }
}

pub fn memory_types(sticks: &[&Value]) -> Vec<String> {
    let set: BTreeSet<String> = sticks.iter().map(|s| fmt_memory_type(get(s, "SMBIOSMemoryType"))).filter(|t| t != EMPTY).collect();
    set.into_iter().collect()
}

pub fn memory_forms(sticks: &[&Value]) -> Vec<String> {
    let set: BTreeSet<String> = sticks
        .iter()
        .filter_map(|s| num(get(s, "FormFactor")).filter(|n| n.fract() == 0.0).and_then(|n| lookup(FORM_FACTORS, n as i64)))
        .map(String::from)
        .collect();
    set.into_iter().collect()
}

const PLACEHOLDERS: &[&str] =
    &["none", "null", "n/a", "not specified", "not available", "not applicable", "to be filled by o.e.m.", "default string", "undefined"];

/// Texte brut nettoyé, ou tiret si vide ou bouche-trou SMBIOS. — Cleaned raw text, or a dash if empty or an SMBIOS placeholder.
pub fn clean(value: &Value) -> String {
    if value.is_null() {
        return EMPTY.into();
    }
    let raw = text(value).trim().to_string();
    if raw.is_empty() || PLACEHOLDERS.contains(&raw.to_lowercase().as_str()) {
        EMPTY.into()
    } else {
        raw
    }
}

/// Valeurs renseignées séparées par « · ». — Filled-in values separated by "·".
pub fn dots<S: AsRef<str>>(parts: &[S]) -> String {
    joined(parts, " · ")
}

pub fn joined<S: AsRef<str>>(parts: &[S], separator: &str) -> String {
    let kept: Vec<&str> = parts.iter().map(|p| p.as_ref()).filter(|p| !p.is_empty() && *p != EMPTY).collect();
    kept.join(separator)
}

pub fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

pub fn escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;")
}
