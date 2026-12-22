//! Ce que les écrans affichent, calculé sans interface (donc testable seul) à partir de l'inventaire.
//!
//! What the screens display, computed from the inventory without an interface (so it can be tested on its own).

use std::collections::BTreeSet;

use serde_json::Value;

use crate::findings::{battery_wear, round, Finding, Level, FIX, OK, WATCH};
use crate::formatting::{self as f, EMPTY};
use crate::i18n::{is_english, translate};
use crate::pages::{has_media, vram_text};
use crate::upgrade::{gib_text, memory_advice, MemoryAdvice};
use crate::val::{first, get, num, rows, text, truthy};

/// Pages et leur repère de sérigraphie. — Pages and their silkscreen marking.
pub const DESIGNATORS: [(&str, &str); 11] = [
    ("Vue d'ensemble", "TOP"),
    ("Constats", "TP"),
    ("Système", "U0"),
    ("Processeur", "U1"),
    ("Mémoire", "J1"),
    ("Carte mère", "PCB"),
    ("Graphiques", "U2"),
    ("Stockage", "J2"),
    ("Réseau", "J3"),
    ("Audio", "LS1"),
    ("Batterie", "BT1"),
];

pub fn designator(page: &str) -> &'static str {
    DESIGNATORS.iter().find(|(p, _)| *p == page).map(|(_, d)| *d).unwrap_or("")
}

fn worst(found: &[Finding], hit: impl Fn(&Finding) -> bool) -> Level {
    found.iter().filter(|i| hit(i) && i.is_alert()).map(|i| i.level).min().unwrap_or(OK)
}

fn first_issue(found: &[Finding], topic: &str) -> String {
    found.iter().find(|i| i.topic == topic && matches!(i.level, FIX | WATCH)).map(|i| i.title.clone()).unwrap_or_default()
}

#[derive(Clone, Debug)]
pub struct Chip {
    pub key: &'static str,
    pub designator: String,
    pub title: String,
    pub lines: Vec<String>,
    pub issue: String,
    /// None : composant absent — None: component missing
    pub level: Option<Level>,
    pub page: &'static str,
}

fn short_gpu(name: &str) -> String {
    ["NVIDIA GeForce ", "NVIDIA ", "AMD Radeon ", "Intel(R) ", "Intel "]
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .map(|rest| rest.replace(" GPU", ""))
        .unwrap_or_else(|| name.to_string())
}

fn short_nic(name: &str) -> String {
    name.replace("Intel(R) ", "").replace("(R)", "").replace("Realtek ", "").replace(" Network Adapter", "").trim().to_string()
}

/// Les puces du plan de carte de la vue d'ensemble. — The chips of the board map on the overview.
pub fn board_chips(data: &Value, found: &[Finding]) -> Vec<Chip> {
    let topic = |name: &'static str| worst(found, move |i: &Finding| i.topic == name);
    let line = |s: String| if s.is_empty() { vec![] } else { vec![s] };
    let sticks = rows(data, "ram");
    let (types, forms) = (f::memory_types(&sticks), f::memory_forms(&sticks));
    let sizes: BTreeSet<String> = sticks.iter().map(|s| f::fmt_binary(get(s, "Capacity"))).collect();
    let layout = if sizes.len() == 1 { tr!("{0} × {1}", sticks.len(), sizes.first().unwrap()) } else { tr!("{0} barrette(s)", sticks.len()) };
    let with = |head: String, extra: &[String]| extra.first().map(|e| format!("{head} {e}")).unwrap_or(head);
    let ram = Chip {
        key: "ram",
        designator: tr!("J1 · MÉMOIRE"),
        title: with(f::fmt_binary(get(get(data, "memory"), "installed")), &types),
        lines: if sticks.is_empty() { vec![] } else { vec![with(layout, &forms)] },
        issue: first_issue(found, "Mémoire"),
        level: (!sticks.is_empty()).then(|| topic("Mémoire")),
        page: "Mémoire",
    };

    let disks = rows(data, "disks");
    let total: f64 = disks.iter().map(|d| num(get(d, "Size")).unwrap_or(0.0)).sum();
    let kinds: Vec<String> = disks
        .iter()
        .take(2)
        .map(|disk| {
            let kind = if has_media(disk) { f::fmt_media(get(disk, "MediaType")) } else { tr!("Disque") };
            let kind = if kind == tr!("Disque dur (HDD)") {
                "HDD".into()
            } else if kind == tr!("Non précisé") {
                tr!("Disque")
            } else {
                kind
            };
            format!("{kind} {}", f::fmt_decimal(get(disk, "Size")))
        })
        .collect();
    let storage = Chip {
        key: "disks",
        designator: tr!("J2 · STOCKAGE"),
        title: if total != 0.0 { f::decimal(Some(total)) } else { EMPTY.into() },
        lines: line(kinds.join(" + ")),
        issue: first_issue(found, "Stockage"),
        level: (!disks.is_empty()).then(|| topic("Stockage")),
        page: "Stockage",
    };

    let gpu = first(data, "gpu");
    let graphics = if truthy(gpu) {
        let driver = if truthy(get(gpu, "DriverDate")) { tr!("pilote du {0}", f::fmt_date(get(gpu, "DriverDate"))) } else { String::new() };
        Chip {
            key: "gpu",
            designator: tr!("U2 · GRAPHIQUES"),
            title: short_gpu(&f::clean(get(gpu, "Name"))),
            lines: line(f::dots(&[vram_text(gpu), driver])),
            issue: String::new(),
            level: Some(worst(found, |i| i.page == "Graphiques")),
            page: "Graphiques",
        }
    } else {
        Chip {
            key: "gpu",
            designator: tr!("U2 · GRAPHIQUES"),
            title: tr!("Non détectée"),
            lines: vec![],
            issue: String::new(),
            level: None,
            page: "Graphiques",
        }
    };

    let adapters = rows(data, "adapters");
    let up = adapters.iter().find(|a| get(a, "Status").as_str().is_some_and(|s| s.eq_ignore_ascii_case("up")));
    let net = if let Some(nic) = up.or(adapters.first()) {
        let mut speed = String::new();
        if up.is_some() {
            speed = f::clean(get(nic, "LinkSpeed")).replace("bps", "b/s");
            if !is_english() {
                speed = speed.replace('.', ",");
            }
        }
        let name = if truthy(get(nic, "InterfaceDescription")) { get(nic, "InterfaceDescription") } else { get(nic, "Name") };
        let state = if up.is_some() { tr!("connecté") } else { tr!("déconnecté") };
        Chip {
            key: "net",
            designator: tr!("J3 · RÉSEAU"),
            title: short_nic(&f::clean(name)),
            lines: vec![f::dots(&[speed, state])],
            issue: String::new(),
            level: up.map(|_| OK),
            page: "Réseau",
        }
    } else {
        Chip {
            key: "net",
            designator: tr!("J3 · RÉSEAU"),
            title: tr!("Non détecté"),
            lines: vec![],
            issue: String::new(),
            level: None,
            page: "Réseau",
        }
    };

    let pack = first(data, "battery");
    let battery = if truthy(pack) {
        let wear = battery_wear(pack).map(|w| tr!("usure {0} %", round(w))).unwrap_or_default();
        (f::dots(&[f::fmt_percent(get(pack, "Charge")), wear]), Some(topic("Batterie")))
    } else {
        (if truthy(get(data, "os")) { tr!("Sur secteur") } else { EMPTY.into() }, None)
    };
    let battery = Chip {
        key: "battery",
        designator: tr!("BT1 · BATTERIE"),
        title: battery.0,
        lines: vec![],
        issue: String::new(),
        level: battery.1,
        page: "Batterie",
    };

    let firmware = get(data, "bios");
    let bios = Chip {
        key: "bios",
        designator: tr!("U3 · BIOS"),
        title: f::clean(get(firmware, "Version")),
        lines: vec![],
        issue: String::new(),
        level: truthy(firmware).then_some(OK),
        page: "Carte mère",
    };

    let cpu = first(data, "cpu");
    let name = [" with Radeon Graphics", "(R)", "(TM)", " Processor"].iter().fold(f::clean(get(cpu, "Name")), |n, cut| n.replace(cut, ""));
    let mut lines = vec![];
    if truthy(get(cpu, "NumberOfCores")) {
        let (cores, threads) = (text(get(cpu, "NumberOfCores")), get(cpu, "NumberOfLogicalProcessors"));
        lines.push(if truthy(threads) { tr!("{0} cœurs · {1} threads", cores, text(threads)) } else { tr!("{0} cœurs", cores) });
    }
    if num(get(cpu, "MaxClockSpeed")).unwrap_or(0.0) != 0.0 {
        lines.push(tr!("{0} max.", f::fmt_mhz(get(cpu, "MaxClockSpeed"))));
    }
    let processor = Chip {
        key: "cpu",
        designator: tr!("U1 · PROCESSEUR"),
        title: name,
        lines,
        issue: String::new(),
        level: truthy(cpu).then_some(OK),
        page: "Processeur",
    };
    vec![ram, storage, graphics, net, battery, bios, processor]
}

fn chip_title(data: &Value, key: &str) -> String {
    board_chips(data, &[]).into_iter().find(|c| c.key == key).map(|c| c.title).unwrap_or_default()
}

pub fn board_labels(data: &Value) -> (String, String) {
    let board = get(data, "board");
    let left = f::joined(&[f::clean(get(board, "Manufacturer")), f::clean(get(board, "Product"))], " ");
    let right = f::clean(get(board, "Version"));
    (if left.is_empty() { "PCB".into() } else { format!("PCB · {left}") }, if right == EMPTY { String::new() } else { format!("REV {right}") })
}

/// Titre et sous-titre d'une page de détail. — Title and subtitle of a detail page.
pub fn page_heading(data: &Value, page: &str) -> (String, String) {
    let (machine, system, host) = (get(data, "machine"), get(data, "os"), get(data, "system"));
    let or = |a: String, b: String| if a.is_empty() { b } else { a };
    let count = |key: &str| rows(data, key).len();
    let (mut title, sub) = match page {
        "Système" => (
            or(f::joined(&[f::clean(get(machine, "Manufacturer")), f::clean(get(machine, "Model"))], " "), f::clean(get(host, "computer"))),
            or(f::dots(&[f::clean(get(system, "Caption")), f::clean(get(system, "DisplayVersion"))]), f::clean(get(host, "platform"))),
        ),
        "Processeur" => {
            let cpu = first(data, "cpu");
            let n = |key: &str| cpu.get(key).map(text).unwrap_or_else(|| "?".into());
            let sub = if truthy(cpu) { tr!("{0} cœurs · {1} threads", n("NumberOfCores"), n("NumberOfLogicalProcessors")) } else { String::new() };
            (f::clean(get(cpu, "Name")), sub)
        }
        "Mémoire" => {
            let sticks = rows(data, "ram");
            let mut title = chip_title(data, "ram");
            if let Some(form) = f::memory_forms(&sticks).first() {
                title = format!("{title} {form}");
            }
            let slots = num(get(get(data, "memoryarray"), "MemoryDevices")).unwrap_or(0.0) as i64;
            let sub =
                if slots != 0 { tr!("{0} emplacement(s) sur {1} occupé(s)", sticks.len(), slots) } else { tr!("{0} barrette(s)", sticks.len()) };
            (title, sub)
        }
        "Carte mère" => {
            let board = get(data, "board");
            let title = f::joined(&[f::clean(get(board, "Manufacturer")), f::clean(get(board, "Product"))], " ");
            (title, format!("BIOS {}", f::clean(get(get(data, "bios"), "Version"))))
        }
        "Graphiques" => {
            let gpu = first(data, "gpu");
            (f::clean(get(gpu, "Name")), tr!("{0} adaptateur(s) · {1} écran(s)", count("gpu"), count("monitors")))
        }
        "Stockage" => {
            let total = chip_title(data, "disks");
            let title = if total == EMPTY { total } else { tr!("{0} de stockage", total) };
            (title, tr!("{0} disque(s) · {1} volume(s)", count("disks"), count("volumes")))
        }
        "Réseau" => (chip_title(data, "net"), tr!("{0} carte(s) réseau", count("adapters"))),
        "Audio" if count("audio") > 0 => (tr!("{0} périphérique(s) audio", count("audio")), String::new()),
        "Batterie" => (chip_title(data, "battery"), String::new()),
        _ => (String::new(), String::new()),
    };
    if title.is_empty() || title == EMPTY {
        title = translate(page);
    }
    (title, if sub == EMPTY { String::new() } else { sub })
}

pub struct StickView {
    pub slot: String,
    pub bank: String,
    pub spec: String,
    /// différente de la première barrette — different from the first module
    pub odd: bool,
}

pub fn stick_views(data: &Value) -> Vec<StickView> {
    let sticks = rows(data, "ram");
    let identity = |s: &Value| (crate::val::text_or_empty(get(s, "PartNumber")).trim().to_uppercase(), num(get(s, "Capacity")));
    let Some(reference) = sticks.first().map(|s| identity(s)) else { return vec![] };
    sticks
        .iter()
        .map(|stick| {
            let (rated, configured) = (get(stick, "Speed"), get(stick, "ConfiguredClockSpeed"));
            let live = |v: &Value| num(v).filter(|n| *n != 0.0);
            let speed = match (live(rated), live(configured)) {
                (Some(a), Some(b)) if a != b => tr!("{0} annoncés, {1} configurés", f::fmt_mts(rated), f::fmt_mts(configured)),
                _ => f::fmt_mts(rated),
            };
            StickView {
                slot: f::clean(get(stick, "DeviceLocator")),
                bank: f::clean(get(stick, "BankLabel")),
                spec: f::dots(&[
                    f::clean(get(stick, "Manufacturer")),
                    f::clean(get(stick, "PartNumber")),
                    f::fmt_binary(get(stick, "Capacity")),
                    speed,
                ]),
                odd: identity(stick) != reference,
            }
        })
        .collect()
}

/// Comparatif des barrettes : une colonne par barrette. — Module comparison: one column per module.
pub fn stick_table(data: &Value) -> (Vec<String>, Vec<Vec<String>>) {
    let sticks = rows(data, "ram");
    let mut headers = vec![tr!("Propriété")];
    headers.extend(sticks.iter().map(|s| f::clean(get(s, "DeviceLocator"))));
    let form = |s: &Value| {
        let value = get(s, "FormFactor");
        if num(value).unwrap_or(0.0) != 0.0 {
            f::fmt_code(value, f::FORM_FACTORS)
        } else {
            EMPTY.into()
        }
    };
    type Getter<'a> = Box<dyn Fn(&Value) -> String + 'a>;
    let spec: Vec<(String, Getter)> = vec![
        (tr!("Type"), Box::new(|s| f::fmt_memory_type(get(s, "SMBIOSMemoryType")))),
        (tr!("Format"), Box::new(form)),
        (tr!("Capacité"), Box::new(|s| f::fmt_binary(get(s, "Capacity")))),
        (tr!("Vitesse nominale"), Box::new(|s| f::fmt_mts(get(s, "Speed")))),
        (tr!("Vitesse configurée"), Box::new(|s| f::fmt_mts(get(s, "ConfiguredClockSpeed")))),
        (tr!("Fabricant"), Box::new(|s| f::clean(get(s, "Manufacturer")))),
        (tr!("Référence"), Box::new(|s| f::clean(get(s, "PartNumber")))),
        (tr!("Numéro de série"), Box::new(|s| f::clean(get(s, "SerialNumber")))),
        (tr!("Banque"), Box::new(|s| f::clean(get(s, "BankLabel")))),
    ];
    let table = spec
        .into_iter()
        .map(|(label, value)| std::iter::once(label).chain(sticks.iter().map(|s| value(s))).collect::<Vec<_>>())
        .filter(|row| row[1..].iter().any(|v| v != EMPTY))
        .collect();
    (headers, table)
}

/// (conseil, [(départ, cible, action)]) pour le conseiller d'évolution. — (advice, [(start, target, action)]) for the upgrade advisor.
pub fn upgrade_routes(data: &Value) -> Option<(MemoryAdvice, Vec<(String, String, String)>)> {
    let advice = memory_advice(data)?;
    let routes = advice.options.iter().map(|(goal, way)| (gib_text(advice.installed), gib_text(*goal), f::capitalize(way))).collect();
    Some((advice, routes))
}
