//! Constats : transforme l'inventaire en verdicts (à corriger, à surveiller, à noter, OK).
//!
//! Findings: turns the inventory into verdicts (to fix, to watch, to note, OK).

use std::collections::BTreeSet;
use std::sync::OnceLock;

use chrono::{Local, NaiveDate};
use regex::Regex;
use serde_json::Value;

use crate::collect::{is_virtual, ADMIN_SECTIONS};
use crate::formatting::{self as f, EMPTY};
use crate::i18n::translate;
use crate::val::{first, get, int, num, rows, text_or_empty, truthy};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Level {
    Fix,
    Watch,
    Info,
    Ok,
}
pub use Level::{Fix as FIX, Info as INFO, Ok as OK, Watch as WATCH};

pub const LEVELS: [Level; 4] = [FIX, WATCH, INFO, OK];

impl Level {
    pub fn key(self) -> &'static str {
        ["fix", "watch", "info", "ok"][self as usize]
    }
    pub fn label(self) -> String {
        translate(["À corriger", "À surveiller", "À noter", "OK"][self as usize])
    }
}

// Seuils : ce sont des choix d'atelier, pas des normes. Les ajuster ici.
// Thresholds: these are workshop choices, not standards. Adjust them here.
pub const DISK_WEAR_FIX: f64 = 80.0; // % d'usure SSD — SSD wear %
pub const DISK_TEMP_WATCH: f64 = 60.0; // °C
pub const VOLUME_FREE_WATCH: f64 = 10.0; // % d'espace libre — % free space
pub const VOLUME_FREE_FIX: f64 = 5.0;
pub const VOLUME_FREE_FIX_BYTES: f64 = 5.0 * GIB; // en dessous, Windows Update échoue souvent — below this, Windows Update often fails
pub const VOLUME_MIN_SIZE: f64 = 20e9; // ignore les petites partitions — ignores small partitions
pub const BATTERY_WEAR_WATCH: f64 = 30.0; // %
pub const BATTERY_WEAR_FIX: f64 = 50.0;
pub const DRIVER_AGE_DAYS: i64 = 365;
pub const UPTIME_WATCH_DAYS: i64 = 14;
pub const MEMORY_PRESSURE: f64 = 90.0; // % utilisé au moment de l'analyse — % used at the time of the analysis
pub const SPEED_TOLERANCE: f64 = 0.95; // vitesse configurée / nominale — configured / rated speed

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
const SUPPORT_WATCH_DAYS: i64 = 365;
const WIN11_MIN_RAM: f64 = 4.0 * GIB;
const WIN11_MIN_DISK: f64 = 64e9;
const GENERIC_GPU: [&str; 2] = ["microsoft basic display", "microsoft basic render"];
const VIRTUAL_GPU: [&str; 6] = ["virtual", "hyper-v", "remote display", "indirect display", "parsec", "dummy"];

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub level: Level,
    pub topic: &'static str,
    pub title: String,
    pub detail: String,
    pub advice: String,
    pub page: &'static str,
}

impl Finding {
    pub fn label(&self) -> String {
        self.level.label()
    }
    pub fn is_alert(&self) -> bool {
        matches!(self.level, FIX | WATCH)
    }
}

fn finding(level: Level, topic: &'static str, page: &'static str, title: String, detail: String, advice: String) -> Finding {
    Finding { level, topic, title, detail, advice, page }
}

fn today(data: &Value) -> NaiveDate {
    get(data, "captured_at").as_str().and_then(f::parse_moment).map(|m| m.date()).unwrap_or_else(|| Local::now().date_naive())
}

/// Fin de prise en charge de cette édition de Windows 10 (les LTSC durent plus longtemps).
/// End of support for this edition of Windows 10 (LTSC editions last longer).
pub fn windows10_end(caption: &str, build: i64) -> NaiveDate {
    let lowered = caption.to_lowercase();
    let end = day(2025, 10, 14);
    if !lowered.contains("ltsc") && !lowered.contains("ltsb") {
        return end;
    }
    match build {
        19044 if lowered.contains("iot") => day(2032, 1, 13),
        14393 => day(2026, 10, 13),
        17763 => day(2029, 1, 9),
        19044 => day(2027, 1, 12),
        _ => end,
    }
}

// ---------------------------------------------------------------------- mémoire / memory

/// Lettre du canal mémoire déduite des libellés SMBIOS. — Memory channel letter derived from the SMBIOS labels.
pub fn memory_channel(stick: &Value) -> Option<String> {
    static CHANNEL: OnceLock<Regex> = OnceLock::new();
    static SLOT: OnceLock<Regex> = OnceLock::new();
    let channel = CHANNEL.get_or_init(|| Regex::new(r"(?i)CHANNEL\s*([A-H])\b").unwrap());
    let slot = SLOT.get_or_init(|| Regex::new(r"(?i)DIMM[_\s-]?([A-H])\d").unwrap());
    let (bank, locator) = (text_or_empty(get(stick, "BankLabel")), text_or_empty(get(stick, "DeviceLocator")));
    channel.captures(&bank).or_else(|| channel.captures(&locator)).or_else(|| slot.captures(&locator)).map(|c| c[1].to_uppercase())
}

fn stick_name(stick: &Value) -> String {
    f::joined(&[f::fmt_binary(get(stick, "Capacity")), f::clean(get(stick, "Manufacturer")), f::clean(get(stick, "PartNumber"))], " ")
}

fn rule_memory(data: &Value) -> Vec<Finding> {
    const T: &str = "Mémoire";
    let sticks = rows(data, "ram");
    if sticks.is_empty() {
        return vec![];
    }
    if is_virtual(data) {
        // barrettes simulées par l'hyperviseur : seule l'occupation a un sens
        // modules emulated by the hypervisor: only the usage is meaningful
        return memory_pressure(data);
    }
    let mut found = vec![];
    let slots = int(get(get(data, "memoryarray"), "MemoryDevices")).unwrap_or(0);
    if sticks.len() == 1 {
        if slots == 1 {
            found.push(finding(
                INFO,
                T,
                T,
                tr!("Une seule barrette, un seul emplacement"),
                tr!("Pas d'extension possible en double canal."),
                String::new(),
            ));
        } else {
            let free = if slots > 1 { tr!(" ({0} emplacement(s) libre(s))", slots - 1) } else { String::new() };
            found.push(finding(
                WATCH,
                T,
                T,
                tr!("Mémoire en mono-canal"),
                tr!("Une seule barrette installée{0}.", free),
                tr!("Ajouter une barrette identique double la bande passante mémoire : gain net en jeu et avec une puce graphique intégrée."),
            ));
        }
    } else {
        let channels: Vec<Option<String>> = sticks.iter().map(|s| memory_channel(s)).collect();
        let known: BTreeSet<&String> = channels.iter().flatten().collect();
        if known.len() == 1 && channels.iter().all(Option::is_some) {
            found.push(finding(
                WATCH,
                T,
                T,
                tr!("Barrettes probablement sur le même canal"),
                tr!("Les {0} barrettes sont déclarées sur le canal {1}.", sticks.len(), known.iter().next().unwrap()),
                tr!("Vérifier les emplacements conseillés dans le manuel de la carte mère (souvent A2 et B2)."),
            ));
        }
        let capacities: BTreeSet<i64> = sticks.iter().filter_map(|s| int(get(s, "Capacity"))).filter(|n| *n != 0).collect();
        let parts: BTreeSet<String> = sticks.iter().map(|s| f::clean(get(s, "PartNumber")).to_uppercase()).filter(|p| p != EMPTY).collect();
        if capacities.len() > 1 || parts.len() > 1 {
            let names: Vec<String> = sticks.iter().map(|s| stick_name(s)).collect();
            found.push(finding(
                WATCH,
                T,
                T,
                tr!("Barrettes dépareillées"),
                names.join(" · "),
                tr!("Des barrettes différentes fonctionnent, mais s'alignent sur la plus lente et peuvent être instables avec un profil XMP/EXPO."),
            ));
        }
    }
    for stick in &sticks {
        let (rated, configured) = (num(get(stick, "Speed")).unwrap_or(0.0), num(get(stick, "ConfiguredClockSpeed")).unwrap_or(0.0));
        if rated != 0.0 && configured != 0.0 && configured < rated * SPEED_TOLERANCE {
            let laptop = int(get(stick, "FormFactor")) == Some(12);
            let advice = if laptop {
                tr!("Sur portable, la vitesse est souvent bridée par le processeur ou le BIOS.")
            } else {
                tr!("Vérifier le profil XMP/EXPO dans le BIOS. Des barrettes mélangées ou quatre barrettes peuvent aussi imposer une vitesse plus basse.")
            };
            found.push(finding(
                if laptop { INFO } else { WATCH },
                T,
                T,
                tr!("Mémoire sous sa vitesse nominale"),
                tr!(
                    "{0} : {1} annoncés, {2} configurés.",
                    f::clean(get(stick, "DeviceLocator")),
                    f::fmt_mts(get(stick, "Speed")),
                    f::fmt_mts(get(stick, "ConfiguredClockSpeed"))
                ),
                advice,
            ));
            break; // vitesse commune à toutes les barrettes — the speed is shared by all the modules
        }
    }
    found.extend(memory_pressure(data));
    found
}

fn memory_pressure(data: &Value) -> Vec<Finding> {
    match num(get(get(data, "memory"), "percent")) {
        Some(p) if p >= MEMORY_PRESSURE => vec![finding(
            WATCH,
            "Mémoire",
            "Mémoire",
            tr!("Mémoire presque saturée"),
            tr!("{0} % utilisés au moment de l'analyse.", p as i64),
            tr!("Repérer les programmes gourmands dans le Gestionnaire des tâches ; ajouter de la mémoire si c'est habituel."),
        )],
        _ => vec![],
    }
}

// ---------------------------------------------------------------------- stockage / storage

fn rule_storage(data: &Value) -> Vec<Finding> {
    const T: &str = "Stockage";
    let mut found = vec![];
    for disk in rows(data, "disks") {
        let name = f::clean(get(disk, "Model"));
        let health = text_or_empty(get(disk, "Health")).trim().to_lowercase();
        let status = text_or_empty(get(disk, "Status")).trim().to_lowercase();
        if health == "unhealthy" || status.contains("pred fail") || status.contains("predictive failure") {
            found.push(finding(
                FIX,
                T,
                T,
                tr!("Disque défaillant : {0}", name),
                tr!("Windows signale une panne imminente (SMART)."),
                tr!("Sauvegarder les données sans attendre, puis remplacer le disque."),
            ));
        } else if health == "warning" {
            found.push(finding(
                WATCH,
                T,
                T,
                tr!("Disque en alerte : {0}", name),
                tr!("État de santé « Avertissement » selon Windows."),
                tr!("Faire une sauvegarde et contrôler les attributs SMART avec l'outil du fabricant."),
            ));
        }
        if let Some(wear) = num(get(disk, "Wear")).filter(|w| *w >= DISK_WEAR_FIX) {
            found.push(finding(
                FIX,
                T,
                T,
                tr!("SSD très usé : {0}", name),
                tr!("Usure de {0} %.", wear as i64),
                tr!("Prévoir le remplacement et vérifier les sauvegardes."),
            ));
        }
        if let Some(t) = num(get(disk, "Temperature")).filter(|t| (DISK_TEMP_WATCH..=120.0).contains(t)) {
            found.push(finding(
                WATCH,
                T,
                T,
                tr!("Disque chaud : {0}", name),
                tr!("{0} °C au moment de l'analyse.", t as i64),
                tr!("Vérifier la ventilation, ou ajouter un dissipateur sur un SSD NVMe."),
            ));
        }
    }
    for volume in rows(data, "volumes") {
        let (Some(size), Some(free)) = (num(get(volume, "Size")), num(get(volume, "FreeSpace"))) else { continue };
        if size < VOLUME_MIN_SIZE {
            continue;
        }
        let percent = free * 100.0 / size;
        let letter = f::clean(get(volume, "DeviceID"));
        let detail = tr!("{0} libres sur {1} ({2} %).", f::decimal(Some(free)), f::decimal(Some(size)), f::fmt_number(percent, 1));
        if percent < VOLUME_FREE_FIX || free < VOLUME_FREE_FIX_BYTES {
            found.push(finding(
                FIX,
                T,
                T,
                tr!("Volume {0} presque plein", letter),
                detail,
                tr!("Libérer de l'espace (Nettoyage de disque, fichiers temporaires) : les mises à jour Windows risquent d'échouer."),
            ));
        } else if percent < VOLUME_FREE_WATCH {
            found.push(finding(
                WATCH,
                T,
                T,
                tr!("Volume {0} bien rempli", letter),
                detail,
                tr!("Prévoir un nettoyage ou plus d'espace de stockage."),
            ));
        }
    }
    let drive = match text_or_empty(get(get(data, "os"), "SystemDrive")).to_uppercase() {
        d if d.is_empty() => "C:".to_string(),
        d => d,
    };
    for volume in rows(data, "bitlocker") {
        if text_or_empty(get(volume, "MountPoint")).to_uppercase() == drive && text_or_empty(get(volume, "Protection")).to_lowercase() == "off" {
            found.push(finding(
                INFO,
                T,
                T,
                tr!("Volume système {0} non chiffré", drive),
                tr!("BitLocker n'est pas actif."),
                tr!("Sur un portable, le chiffrement protège les données en cas de vol."),
            ));
        }
    }
    found
}

// ---------------------------------------------------------------------- Windows

/// Critères matériels de Windows 11 : (libellé, respecté / non / inconnu).
/// Windows 11 hardware requirements: (label, met / not met / unknown).
pub fn windows11_checks(data: &Value) -> Vec<(String, Option<bool>)> {
    let (tpm, system, cpu) = (get(data, "tpm"), get(data, "os"), first(data, "cpu"));
    let nonzero = |v: &Value| num(v).filter(|n| *n != 0.0);
    let firmware = text_or_empty(get(system, "FirmwareType")).to_lowercase();
    let sizes: Vec<f64> = rows(data, "disks").iter().map(|d| num(get(d, "Size")).unwrap_or(0.0)).collect();
    let arch = [get(system, "OSArchitecture"), get(get(data, "machine"), "SystemType")].iter().map(|v| text_or_empty(v)).find(|t| !t.is_empty());
    vec![
        (tr!("TPM 2.0"), truthy(tpm).then(|| text_or_empty(get(tpm, "SpecVersion")).starts_with("2.0"))),
        (
            tr!("démarrage UEFI"),
            match firmware.as_str() {
                "uefi" => Some(true),
                "legacy" => Some(false),
                _ => None,
            },
        ),
        (tr!("4 Go de mémoire"), nonzero(get(get(data, "memory"), "installed")).map(|n| n >= WIN11_MIN_RAM)),
        (tr!("64 Go de stockage"), (!sizes.is_empty()).then(|| sizes.iter().any(|s| *s >= WIN11_MIN_DISK))),
        (
            tr!("processeur 64 bits, 2 cœurs, 1 GHz"),
            match (nonzero(get(cpu, "NumberOfCores")), nonzero(get(cpu, "MaxClockSpeed"))) {
                (Some(cores), Some(clock)) => Some(cores >= 2.0 && clock >= 1000.0 && arch.unwrap_or_default().contains("64")),
                _ => None,
            },
        ),
    ]
}

fn rule_windows(data: &Value) -> Vec<Finding> {
    const T: &str = "Windows";
    const PAGE: &str = "Système";
    let system = get(data, "os");
    if !truthy(system) {
        return vec![];
    }
    let mut found = vec![];
    let caption = text_or_empty(get(system, "Caption"));
    let build = int(get(system, "BuildNumber")).unwrap_or(0);
    if build != 0 && build < 22000 && caption.to_lowercase().contains("windows 10") {
        let end = windows10_end(&caption, build);
        let left = (end - today(data)).num_days();
        let (level, title) = if left <= 0 {
            (FIX, tr!("Windows 10 n'est plus pris en charge"))
        } else if left <= SUPPORT_WATCH_DAYS {
            (WATCH, tr!("Fin de prise en charge de Windows 10 proche"))
        } else {
            (INFO, tr!("Windows 10 pris en charge jusqu'en {0}", end.format("%Y")))
        };
        found.push(finding(
            level,
            T,
            PAGE,
            title,
            tr!(
                "Fin du support le {0} : ensuite, plus de correctifs de sécurité hors programme ESU.",
                f::fmt_day(end.and_hms_opt(0, 0, 0).unwrap(), false)
            ),
            tr!("Passer à Windows 11 si la machine est éligible, sinon envisager le programme ESU ou un remplacement."),
        ));
        let checks = windows11_checks(data);
        let pick = |state: Option<bool>| checks.iter().filter(|(_, ok)| *ok == state).map(|(l, _)| l.clone()).collect::<Vec<_>>().join(", ");
        let (failed, unknown) = (pick(Some(false)), pick(None));
        if !failed.is_empty() {
            found.push(finding(
                WATCH,
                T,
                PAGE,
                tr!("Non éligible à Windows 11 en l'état"),
                format!("{}{failed}.", tr!("Manque : ")),
                tr!("Le TPM et l'UEFI s'activent souvent dans le BIOS (fTPM, PTT, mode UEFI) avant de conclure à un remplacement."),
            ));
        } else if !unknown.is_empty() {
            found.push(finding(
                INFO,
                T,
                PAGE,
                tr!("Éligibilité à Windows 11 à confirmer"),
                format!("{}{unknown}.", tr!("Non vérifiable ici : ")),
                tr!("Relancer en administrateur pour lire le TPM."),
            ));
        } else {
            found.push(finding(
                OK,
                T,
                PAGE,
                tr!("Configuration minimale de Windows 11 respectée"),
                tr!("TPM 2.0, UEFI, mémoire, stockage et processeur conformes."),
                tr!("Vérifier encore que le processeur figure dans la liste de Microsoft."),
            ));
        }
    }
    if let Some(status) = int(get(first(data, "license"), "LicenseStatus")).filter(|s| *s != 1) {
        found.push(finding(
            FIX,
            T,
            PAGE,
            tr!("Windows n'est pas activé"),
            f::code_text(status, f::LICENSE_STATUS) + ".",
            tr!("Paramètres › Système › Activation."),
        ));
    }
    if get(get(data, "secureboot"), "Enabled") == &Value::Bool(false) {
        found.push(finding(
            WATCH,
            T,
            PAGE,
            tr!("Démarrage sécurisé désactivé"),
            tr!("Secure Boot est coupé dans le firmware."),
            tr!("Le réactiver dans le BIOS sauf besoin particulier (autre système, pilote non signé)."),
        ));
    }
    let moment = |v: &Value| v.as_str().and_then(f::parse_moment);
    if let (Some(now), Some(boot)) = (moment(get(data, "captured_at")), moment(get(system, "LastBootUpTime"))) {
        let days = (now - boot).num_seconds().div_euclid(86400);
        if days >= UPTIME_WATCH_DAYS {
            found.push(finding(
                WATCH,
                T,
                PAGE,
                tr!("Pas de redémarrage depuis {0} jours", days),
                tr!("Des mises à jour peuvent attendre un redémarrage."),
                tr!("Utiliser « Redémarrer » : avec le démarrage rapide, « Arrêter » ne remet pas ce compteur à zéro."),
            ));
        }
    }
    found
}

// ---------------------------------------------------------------------- pilotes et périphériques / drivers and devices

/// Nom du périphérique ; sans pilote il n'en a souvent pas. — Device name; without a driver it often has none.
pub fn device_name(device: &Value) -> String {
    let name = f::clean(get(device, "Name"));
    if name != EMPTY {
        return name;
    }
    let kind = f::clean(get(device, "PNPClass"));
    tr!("Périphérique inconnu") + &if kind != EMPTY { tr!(" (classe {0})", kind) } else { String::new() }
}

fn rule_devices(data: &Value) -> Vec<Finding> {
    const T: &str = "Pilotes";
    let mut found = vec![];
    let now = today(data);
    for gpu in rows(data, "gpu") {
        let name = text_or_empty(get(gpu, "Name"));
        let lowered = name.to_lowercase();
        if GENERIC_GPU.iter().any(|w| lowered.contains(w)) {
            found.push(finding(
                FIX,
                T,
                "Graphiques",
                tr!("Pilote graphique générique"),
                tr!("{0} : aucun pilote du fabricant installé.", name),
                tr!("Installer le pilote NVIDIA, AMD ou Intel : sans lui, ni accélération 3D ni bonne résolution."),
            ));
            continue;
        }
        if VIRTUAL_GPU.iter().any(|w| lowered.contains(w)) {
            continue;
        }
        let raw: String = text_or_empty(get(gpu, "DriverDate")).chars().take(10).collect();
        // 21/06/2006 : date conventionnelle des pilotes fournis avec Windows. — Conventional date of the drivers shipped with Windows.
        if let Some(released) = f::parse_moment(&raw).map(|m| m.date()).filter(|d| *d != day(2006, 6, 21)) {
            let age = (now - released).num_days();
            if age > DRIVER_AGE_DAYS {
                found.push(finding(
                    WATCH,
                    T,
                    "Graphiques",
                    tr!("Pilote graphique ancien"),
                    tr!("{0} : pilote du {1} (environ {2} mois).", name, f::fmt_day(released.and_hms_opt(0, 0, 0).unwrap(), false), age / 30),
                    tr!("Mettre à jour depuis le site du fabricant de la carte ou de l'ordinateur."),
                ));
            }
        }
    }
    let (mut broken, mut disabled) = (vec![], vec![]);
    for device in rows(data, "pnp") {
        let code = int(get(device, "ConfigManagerErrorCode")).unwrap_or(0);
        if code == 0 || code == 45 {
            continue; // 45 : simplement débranché — 45: simply unplugged
        }
        let line = tr!("{0} — code {1} : {2}", device_name(device), code, f::pnp_error(code));
        if code == 22 {
            disabled.push(line)
        } else {
            broken.push(line)
        }
    }
    if !broken.is_empty() {
        found.push(finding(
            FIX,
            T,
            "Système",
            tr!("{0} périphérique(s) en erreur", broken.len()),
            broken.join("\n"),
            tr!("Ouvrir le Gestionnaire de périphériques (devmgmt.msc) : réinstaller le pilote ou le mettre à jour."),
        ));
    }
    if !disabled.is_empty() {
        found.push(finding(
            INFO,
            T,
            "Système",
            tr!("{0} périphérique(s) désactivé(s)", disabled.len()),
            disabled.join("\n"),
            tr!("Normal s'ils ont été coupés volontairement."),
        ));
    }
    found
}

// ---------------------------------------------------------------------- batterie et portée / battery and scope

pub fn battery_wear(battery: &Value) -> Option<f64> {
    let full = num(get(battery, "FullCapacity")).filter(|n| *n != 0.0)?;
    let design = num(get(battery, "DesignCapacity")).filter(|n| *n != 0.0)?;
    Some((100.0 - full * 100.0 / design).max(0.0))
}

pub fn round(value: f64) -> i64 {
    value.round_ties_even() as i64
}

fn rule_battery(data: &Value) -> Vec<Finding> {
    const T: &str = "Batterie";
    let mut found = vec![];
    for wear in rows(data, "battery").iter().filter_map(|b| battery_wear(b)) {
        let detail = tr!("Usure de {0} % : capacité ramenée à {1} % de l'origine.", round(wear), round(100.0 - wear));
        if wear >= BATTERY_WEAR_FIX {
            found.push(finding(
                FIX,
                T,
                T,
                tr!("Batterie à remplacer"),
                detail,
                tr!("L'autonomie a fortement baissé ; une batterie très usée peut aussi gonfler."),
            ));
        } else if wear >= BATTERY_WEAR_WATCH {
            found.push(finding(WATCH, T, T, tr!("Batterie usée"), detail, tr!("Générer un rapport détaillé avec powercfg /batteryreport.")));
        }
    }
    found
}

/// Des sources réservées aux administrateurs manquent-elles ? — Are administrator-only sources missing?
pub fn lacks_admin(data: &Value) -> bool {
    !truthy(get(data, "admin")) && ADMIN_SECTIONS.iter().any(|k| get(data, "errors").get(k).is_some())
}

fn rule_scope(data: &Value) -> Vec<Finding> {
    if !lacks_admin(data) {
        return vec![];
    }
    vec![finding(
        INFO,
        "Analyse",
        "Système",
        tr!("Analyse partielle sans droits administrateur"),
        tr!("TPM, démarrage sécurisé, BitLocker et compteurs de fiabilité des disques ne sont pas lus."),
        tr!("Relancer en administrateur pour des constats complets."),
    )]
}

/// Une ligne OK par thème analysé sans problème : « rien à signaler » n'est pas « pas vérifié ».
/// One OK line per topic analyzed without problems: "nothing to report" is not "not checked".
fn all_clear(data: &Value, found: &[Finding]) -> Vec<Finding> {
    let flagged = |topic: &str| found.iter().any(|i| i.topic == topic && i.is_alert());
    let (sticks, disks, system) = (rows(data, "ram"), rows(data, "disks"), get(data, "os"));
    let mut clear = vec![];
    let mut ok = |topic, page, title, detail| clear.push(finding(OK, topic, page, title, detail, String::new()));
    if !sticks.is_empty() && !flagged("Mémoire") {
        let mut parts = vec![f::fmt_binary(get(get(data, "memory"), "installed")), tr!("{0} barrette(s)", sticks.len())];
        parts.extend(f::memory_types(&sticks));
        ok("Mémoire", "Mémoire", tr!("Mémoire : rien à signaler"), parts.join(" · "));
    }
    if !disks.is_empty() && !flagged("Stockage") {
        ok("Stockage", "Stockage", tr!("Stockage : rien à signaler"), tr!("{0} disque(s) sain(s), espace libre suffisant.", disks.len()));
    }
    if truthy(system) && !flagged("Windows") {
        ok("Windows", "Système", tr!("Windows : rien à signaler"), f::clean(get(system, "Caption")));
    }
    if truthy(system) && get(data, "errors").get("pnp").is_none() && !flagged("Pilotes") {
        ok("Pilotes", "Système", tr!("Aucun périphérique en erreur"), tr!("Gestionnaire de périphériques sans point jaune."));
    }
    let worst = rows(data, "battery").iter().filter_map(|b| battery_wear(b)).fold(None, |m: Option<f64>, w| Some(m.map_or(w, |m| m.max(w))));
    if let Some(wear) = worst.filter(|_| !flagged("Batterie")) {
        ok("Batterie", "Batterie", tr!("Batterie en bon état"), tr!("Usure de {0} %.", round(wear)));
    }
    clear
}

/// Tous les constats, du plus urgent au plus anodin. — All findings, from the most urgent to the most harmless.
pub fn analyze(data: &Value) -> Vec<Finding> {
    if !truthy(get(data, "os")) {
        return vec![];
    }
    let rules = [rule_windows, rule_memory, rule_storage, rule_devices, rule_battery, rule_scope];
    let mut found: Vec<Finding> = rules.iter().flat_map(|rule| rule(data)).collect();
    let clear = all_clear(data, &found);
    found.extend(clear);
    found.sort_by_key(|item| item.level);
    found
}

pub fn count(found: &[Finding], level: Level) -> usize {
    found.iter().filter(|i| i.level == level).count()
}

pub fn summary_text(found: &[Finding]) -> String {
    let (fix, watch) = (count(found, FIX), count(found, WATCH));
    if found.is_empty() {
        return tr!("Aucun constat");
    }
    if fix + watch == 0 {
        return tr!("Rien à corriger");
    }
    let parts =
        [if fix > 0 { tr!("{0} à corriger", fix) } else { String::new() }, if watch > 0 { tr!("{0} à surveiller", watch) } else { String::new() }];
    f::dots(&parts)
}
