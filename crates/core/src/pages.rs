//! Modèle des pages : transforme l'inventaire en sections de lignes « libellé / valeur » (interface, exports,
//! recherche, comparaison).
//!
//! Page model: turns the inventory into sections of "label / value" rows (interface, exports, search, comparison).

use serde_json::Value;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

use crate::collect::ADMIN_SECTIONS;
use crate::findings::{battery_wear, device_name};
use crate::formatting::{self as f, EMPTY};
use crate::i18n::translate;
use crate::upgrade::{gib_text, memory_advice};
use crate::val::{first, get, int, num, rows, text, text_or_empty, truthy};

pub const OVERVIEW: &str = "Vue d'ensemble";
pub const FINDINGS: &str = "Constats";
pub const DETAIL_PAGES: [&str; 9] = ["Système", "Processeur", "Mémoire", "Carte mère", "Graphiques", "Stockage", "Réseau", "Audio", "Batterie"];

/// AdapterRAM est un entier 32 bits : à partir de ce seuil, la valeur est plafonnée par Windows.
/// AdapterRAM is a 32-bit integer: from this threshold on, the value is capped by Windows.
const ADAPTER_RAM_CAP: f64 = 4.0 * 1024.0 * 1024.0 * 1024.0 - 2.0 * 1024.0 * 1024.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub label: String,
    pub value: String,
    /// change d'une analyse à l'autre : ignoré par la comparaison — ignored by the comparison
    pub volatile: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Section {
    pub title: String,
    pub rows: Vec<Row>,
    pub note: String,
    pub tip: String,
}

/// Lignes d'une section : une valeur vide n'est pas ajoutée. — Rows of a section: an empty value is not added.
#[derive(Default)]
struct Rows(Vec<Row>);

impl Rows {
    fn put(&mut self, label: String, value: String, volatile: bool) {
        if !value.is_empty() && value != EMPTY {
            self.0.push(Row { label, value, volatile });
        }
    }
    fn add(&mut self, label: String, value: String) {
        self.put(label, value, false);
    }
    fn live(&mut self, label: String, value: String) {
        self.put(label, value, true);
    }
    fn section(self, title: String, note: String) -> Section {
        Section { title, rows: self.0, note, tip: String::new() }
    }
}

fn error_note(data: &Value, keys: &[&str]) -> String {
    let errors = get(data, "errors");
    for key in keys {
        if let Some(error) = errors.get(key) {
            return if ADMIN_SECTIONS.contains(key) && !truthy(get(data, "admin")) {
                tr!("Source indisponible sans droits administrateur ({0})", text(error))
            } else {
                tr!("Source indisponible : {0}", text(error))
            };
        }
    }
    String::new()
}

fn numbered(title: String, index: usize, total: usize, detail: &str) -> String {
    let head = if total > 1 { format!("{title} {index}") } else { title };
    if detail.is_empty() || detail == EMPTY {
        head
    } else {
        format!("{head} — {detail}")
    }
}

fn kb(value: &Value) -> String {
    num(value).filter(|n| *n != 0.0).map(|n| f::binary(Some(n * 1024.0))).unwrap_or_else(|| EMPTY.into())
}

fn page_system(data: &Value) -> Vec<Section> {
    let (host, machine, system) = (get(data, "system"), get(data, "machine"), get(data, "os"));
    let has_errors = truthy(get(data, "errors"));
    let mut r = Rows::default();
    r.add(tr!("Nom de l'ordinateur"), f::clean(get(host, "computer")));
    r.add(tr!("Fabricant"), f::clean(get(machine, "Manufacturer")));
    r.add(tr!("Modèle"), f::clean(get(machine, "Model")));
    r.add(tr!("Famille"), f::clean(get(machine, "SystemFamily")));
    r.add(tr!("Type de système"), f::clean(get(machine, "SystemType")));
    if truthy(get(machine, "PartOfDomain")) {
        r.add(tr!("Domaine"), f::clean(get(machine, "Domain")));
    }
    r.add(tr!("Hyperviseur détecté"), f::fmt_bool(get(machine, "HypervisorPresent")));
    if !truthy(machine) {
        r.add(tr!("Plateforme"), f::clean(get(host, "platform")));
        r.add(tr!("Architecture"), f::clean(get(host, "architecture")));
    }
    let mut sections = vec![r.section(tr!("Ordinateur"), error_note(data, &["machine"]))];

    let mut r = Rows::default();
    r.add(tr!("Édition"), f::clean(get(system, "Caption")));
    r.add(tr!("Version"), f::clean(get(system, "DisplayVersion")));
    r.add(tr!("Numéro de version"), f::clean(get(system, "Version")));
    r.add(tr!("Build"), f::clean(get(system, "BuildNumber")));
    r.add(tr!("Architecture"), f::clean(get(system, "OSArchitecture")));
    r.add(tr!("Installé le"), f::fmt_date(get(system, "InstallDate")));
    r.live(tr!("Dernier démarrage"), f::fmt_date(get(system, "LastBootUpTime")));
    r.live(tr!("Allumé depuis"), f::fmt_uptime(get(system, "LastBootUpTime"), get(data, "captured_at")));
    let product = first(data, "license");
    if truthy(product) {
        r.add(tr!("Activation"), f::fmt_code(get(product, "LicenseStatus"), f::LICENSE_STATUS));
        r.add(tr!("Licence"), f::clean(get(product, "Description")));
    }
    if !r.0.is_empty() || has_errors {
        sections.push(r.section(tr!("Windows"), error_note(data, &["os", "license"])));
    }
    if truthy(system) || has_errors {
        let mut r = Rows::default();
        let (boot, tpm) = (get(data, "secureboot"), get(data, "tpm"));
        let firmware = text_or_empty(get(system, "FirmwareType"));
        r.add(
            tr!("Mode de démarrage"),
            match firmware.to_lowercase().as_str() {
                "uefi" => "UEFI".into(),
                "legacy" => tr!("BIOS hérité (Legacy)"),
                _ => firmware,
            },
        );
        if let Some(enabled) = boot.get("Enabled") {
            r.add(tr!("Démarrage sécurisé"), if truthy(enabled) { tr!("Activé") } else { tr!("Désactivé") });
        }
        if truthy(tpm) {
            r.add(tr!("TPM activé"), f::fmt_bool(get(tpm, "IsEnabled_InitialValue")));
            r.add(tr!("Version de la spécification TPM"), f::clean(get(tpm, "SpecVersion")));
        }
        r.add(tr!("Session administrateur"), f::fmt_bool(get(data, "admin")));
        sections.push(r.section(tr!("Sécurité"), error_note(data, &["secureboot", "tpm"])));
    }
    if let Some(seconds) = num(get(data, "scan_seconds")) {
        let mut r = Rows::default();
        r.live(tr!("Durée de l'analyse"), tr!("{0} s", f::fmt_number(seconds, 1)));
        let mut slowest: Option<(&str, f64)> = None;
        for (name, ms) in get(data, "timings").as_object().into_iter().flatten() {
            let ms = num(ms).unwrap_or(0.0);
            if slowest.is_none_or(|(_, best)| ms > best) {
                slowest = Some((name, ms));
            }
        }
        if let Some((name, ms)) = slowest {
            r.live(tr!("Source la plus lente"), tr!("{0} ({1} s)", translate(source_label(name)), f::fmt_number(ms / 1000.0, 1)));
        }
        sections.push(r.section(tr!("Analyse"), String::new()));
    }
    let mut r = Rows::default();
    for device in rows(data, "pnp") {
        let code = int(get(device, "ConfigManagerErrorCode")).unwrap_or(0);
        if code != 0 && code != 45 {
            r.add(device_name(device), tr!("Code {0} : {1}", code, f::pnp_error(code)));
        }
    }
    let note = error_note(data, &["pnp"]);
    if !r.0.is_empty() || !note.is_empty() {
        sections.push(r.section(tr!("Périphériques en erreur"), note));
    }
    sections
}

fn page_cpu(data: &Value) -> Vec<Section> {
    let cpus = rows(data, "cpu");
    let mut sections = vec![];
    for (i, cpu) in cpus.iter().enumerate() {
        let mut r = Rows::default();
        r.add(tr!("Modèle"), f::clean(get(cpu, "Name")));
        r.add(tr!("Fabricant"), f::clean(get(cpu, "Manufacturer")));
        r.add(tr!("Socket"), f::clean(get(cpu, "SocketDesignation")));
        r.add(tr!("Cœurs"), f::clean(get(cpu, "NumberOfCores")));
        r.add(tr!("Threads"), f::clean(get(cpu, "NumberOfLogicalProcessors")));
        r.add(tr!("Fréquence maximale"), f::fmt_mhz(get(cpu, "MaxClockSpeed")));
        r.live(tr!("Fréquence actuelle"), f::fmt_mhz(get(cpu, "CurrentClockSpeed")));
        r.add(tr!("Cache L2"), kb(get(cpu, "L2CacheSize")));
        r.add(tr!("Cache L3"), kb(get(cpu, "L3CacheSize")));
        r.add(tr!("Virtualisation activée dans le firmware"), f::fmt_bool(get(cpu, "VirtualizationFirmwareEnabled")));
        r.live(tr!("Charge"), f::fmt_percent(get(cpu, "LoadPercentage")));
        sections.push(r.section(numbered(tr!("Processeur"), i + 1, cpus.len(), ""), String::new()));
    }
    if sections.is_empty() {
        sections.push(Rows::default().section(tr!("Processeur"), error_note(data, &["cpu"])));
    }
    sections
}

fn page_memory(data: &Value) -> Vec<Section> {
    let (memory, sticks, array) = (get(data, "memory"), rows(data, "ram"), get(data, "memoryarray"));
    let mut r = Rows::default();
    r.add(tr!("Mémoire installée"), f::fmt_binary(get(memory, "installed")));
    r.add(tr!("Mémoire utilisable par Windows"), f::fmt_binary(get(memory, "total")));
    r.live(tr!("Utilisée"), f::fmt_binary(get(memory, "used")));
    r.live(tr!("Disponible"), f::fmt_binary(get(memory, "free")));
    if let Some(slots) = int(get(array, "MemoryDevices")).filter(|n| *n != 0 && !sticks.is_empty()) {
        r.add(tr!("Emplacements occupés"), tr!("{0} sur {1}", sticks.len(), slots));
    }
    r.add(tr!("Capacité maximale de la carte mère"), kb(get(array, "MaxCapacity")));
    let mut sections = vec![r.section(tr!("Synthèse"), error_note(data, &["ram", "os"]))];
    if let Some(advice) = memory_advice(data) {
        let mut r = Rows::default();
        r.add(tr!("Configuration actuelle"), advice.current);
        if advice.upgradable {
            r.add(tr!("Barrettes à acheter"), advice.spec);
            for (goal, way) in &advice.options {
                r.add(tr!("Passer à {0}", gib_text(*goal)), f::capitalize(way));
            }
        }
        let mut section = r.section(tr!("Évolution possible"), String::new());
        section.tip = advice.notes.join(" ");
        sections.push(section);
    }
    for (i, stick) in sticks.iter().enumerate() {
        let mut r = Rows::default();
        r.add(tr!("Emplacement"), f::clean(get(stick, "DeviceLocator")));
        r.add(tr!("Banque"), f::clean(get(stick, "BankLabel")));
        r.add(tr!("Type"), f::fmt_memory_type(get(stick, "SMBIOSMemoryType")));
        if num(get(stick, "FormFactor")).unwrap_or(0.0) != 0.0 {
            r.add(tr!("Format"), f::fmt_code(get(stick, "FormFactor"), f::FORM_FACTORS));
        }
        r.add(tr!("Capacité"), f::fmt_binary(get(stick, "Capacity")));
        r.add(tr!("Vitesse nominale"), f::fmt_mts(get(stick, "Speed")));
        r.add(tr!("Vitesse configurée"), f::fmt_mts(get(stick, "ConfiguredClockSpeed")));
        r.add(tr!("Fabricant"), f::clean(get(stick, "Manufacturer")));
        r.add(tr!("Référence"), f::clean(get(stick, "PartNumber")));
        r.add(tr!("Numéro de série"), f::clean(get(stick, "SerialNumber")));
        sections.push(r.section(numbered(tr!("Barrette"), i + 1, sticks.len().max(2), &f::clean(get(stick, "DeviceLocator"))), String::new()));
    }
    sections
}

fn page_board(data: &Value) -> Vec<Section> {
    let (board, bios) = (get(data, "board"), get(data, "bios"));
    let mut r = Rows::default();
    r.add(tr!("Fabricant"), f::clean(get(board, "Manufacturer")));
    r.add(tr!("Modèle"), f::clean(get(board, "Product")));
    r.add(tr!("Révision"), f::clean(get(board, "Version")));
    r.add(tr!("Numéro de série"), f::clean(get(board, "SerialNumber")));
    let mut sections = vec![r.section(tr!("Carte mère"), error_note(data, &["board"]))];
    let mut r = Rows::default();
    r.add(tr!("Fabricant"), f::clean(get(bios, "Manufacturer")));
    r.add(tr!("Version"), f::clean(get(bios, "Version")));
    r.add(tr!("Date"), f::fmt_date(get(bios, "ReleaseDate")));
    r.add(tr!("Numéro de série de la machine"), f::clean(get(bios, "SerialNumber")));
    sections.push(r.section(tr!("BIOS / UEFI"), error_note(data, &["bios"])));
    let zones: Vec<Row> = rows(data, "temperatures")
        .iter()
        .map(|z| Row { label: f::clean(get(z, "Name")), value: f::fmt_celsius(get(z, "Celsius")), volatile: true })
        .collect();
    let mut note = error_note(data, &["temperatures"]);
    if zones.is_empty() && note.is_empty() && truthy(get(data, "os")) {
        note = tr!("Aucune zone thermique ACPI exposée par ce matériel.");
    }
    sections.push(Rows(zones).section(tr!("Zones thermiques ACPI"), note));
    sections
}

pub fn vram_text(gpu: &Value) -> String {
    match num(get(gpu, "VRAM")).filter(|n| *n > 0.0) {
        None => EMPTY.into(),
        Some(n) if get(gpu, "VRAMSource").as_str() != Some("registre") && n >= ADAPTER_RAM_CAP => {
            tr!("4 Go ou plus (valeur plafonnée par Windows)")
        }
        some => f::binary(some),
    }
}

fn page_graphics(data: &Value) -> Vec<Section> {
    let (gpus, monitors) = (rows(data, "gpu"), rows(data, "monitors"));
    let mut sections = vec![];
    for (i, gpu) in gpus.iter().enumerate() {
        let mut r = Rows::default();
        r.add(tr!("Modèle"), f::clean(get(gpu, "Name")));
        r.add(tr!("Mémoire dédiée"), vram_text(gpu));
        r.add(tr!("Version du pilote"), f::clean(get(gpu, "DriverVersion")));
        r.add(tr!("Date du pilote"), f::fmt_date(get(gpu, "DriverDate")));
        r.live(tr!("Mode vidéo"), f::clean(get(gpu, "VideoModeDescription")));
        if let Some(rate) = num(get(gpu, "RefreshRate")).filter(|n| *n != 0.0) {
            r.live(tr!("Fréquence de rafraîchissement"), tr!("{0} Hz", rate as i64));
        }
        sections.push(r.section(numbered(tr!("Carte graphique"), i + 1, gpus.len(), ""), String::new()));
    }
    if gpus.is_empty() {
        sections.push(Rows::default().section(tr!("Carte graphique"), error_note(data, &["gpu"])));
    }
    for (i, monitor) in monitors.iter().enumerate() {
        let mut r = Rows::default();
        r.add(tr!("Nom"), f::clean(get(monitor, "Name")));
        r.add(tr!("Code fabricant"), f::clean(get(monitor, "Manufacturer")));
        r.add(tr!("Diagonale"), f::fmt_diagonal(get(monitor, "WidthCm"), get(monitor, "HeightCm")));
        if let Some(year) = num(get(monitor, "Year")).filter(|n| *n != 0.0) {
            r.add(tr!("Année de fabrication"), (year as i64).to_string());
        }
        r.add(tr!("Numéro de série"), f::clean(get(monitor, "SerialNumber")));
        sections.push(r.section(numbered(tr!("Écran"), i + 1, monitors.len(), ""), String::new()));
    }
    let note = error_note(data, &["monitors"]);
    if monitors.is_empty() && !note.is_empty() {
        sections.push(Rows::default().section(tr!("Écrans"), note));
    }
    sections
}

fn volume_text(volume: &Value) -> String {
    let name = if truthy(get(volume, "VolumeName")) { f::clean(get(volume, "VolumeName")) } else { tr!("Disque local") };
    let parts =
        [name, f::fmt_decimal(get(volume, "Size")), tr!("{0} libres", f::fmt_decimal(get(volume, "FreeSpace"))), f::clean(get(volume, "FileSystem"))];
    f::dots(&parts)
}

pub fn has_media(disk: &Value) -> bool {
    !get(disk, "MediaType").is_null() && get(disk, "MediaType").as_str() != Some("")
}

fn page_storage(data: &Value) -> Vec<Section> {
    let disks = rows(data, "disks");
    let mut sections = vec![];
    for (i, disk) in disks.iter().enumerate() {
        let mut r = Rows::default();
        r.add(tr!("Modèle"), f::clean(get(disk, "Model")));
        if has_media(disk) {
            r.add(tr!("Type"), f::fmt_media(get(disk, "MediaType")));
        }
        r.add(tr!("Interface"), f::fmt_bus(get(disk, "BusType")));
        r.add(tr!("Capacité"), f::fmt_decimal(get(disk, "Size")));
        let health = f::clean(get(disk, "Health"));
        r.add(
            tr!("État de santé"),
            match health.to_lowercase().as_str() {
                "healthy" => tr!("Sain"),
                "warning" => tr!("Avertissement"),
                "unhealthy" => tr!("Défaillant"),
                "unknown" => tr!("Inconnu"),
                _ => health,
            },
        );
        r.add(tr!("État opérationnel"), f::clean(get(disk, "Status")));
        if num(get(disk, "Temperature")).is_some_and(|t| t > 0.0 && t <= 120.0) {
            r.live(tr!("Température"), f::fmt_celsius(get(disk, "Temperature")));
        }
        if let Some(hours) = int(get(disk, "PowerOnHours")) {
            r.live(tr!("Heures de fonctionnement"), tr!("{0} h", hours));
        }
        r.live(tr!("Usure"), f::fmt_percent(get(disk, "Wear")));
        if let Some(errors) = int(get(disk, "ReadErrors")) {
            r.live(tr!("Erreurs de lecture"), errors.to_string());
        }
        r.add(tr!("Firmware"), f::clean(get(disk, "Firmware")));
        r.add(tr!("Numéro de série"), f::clean(get(disk, "SerialNumber")));
        let note = if disk.get("PowerOnHours").is_some_and(Value::is_null) && !truthy(get(data, "admin")) {
            tr!("Compteurs de fiabilité (heures, usure, température) disponibles en session administrateur.")
        } else {
            String::new()
        };
        sections.push(r.section(numbered(tr!("Disque"), i + 1, disks.len(), &f::clean(get(disk, "Model"))), note));
    }
    if disks.is_empty() {
        sections.push(Rows::default().section(tr!("Disques physiques"), error_note(data, &["disks", "disks_fallback"])));
    }
    let volumes: Vec<Row> = rows(data, "volumes")
        .iter()
        .map(|v| Row { label: tr!("Volume {0}", f::clean(get(v, "DeviceID"))), value: volume_text(v), volatile: true })
        .collect();
    if !volumes.is_empty() || truthy(get(data, "errors")) {
        sections.push(Rows(volumes).section(tr!("Volumes"), error_note(data, &["volumes"])));
    }
    let mut r = Rows::default();
    for volume in rows(data, "bitlocker") {
        let raw = f::clean(get(volume, "Protection"));
        let state = match raw.to_lowercase().as_str() {
            "on" => tr!("Protection activée"),
            "off" => tr!("Protection désactivée"),
            "unknown" => tr!("État inconnu"),
            _ => raw,
        };
        let value = match int(get(volume, "Percent")) {
            Some(percent) => tr!("{0} · chiffré à {1} %", state, percent),
            None => state,
        };
        r.add(tr!("Volume {0}", f::clean(get(volume, "MountPoint"))), value);
    }
    let note = error_note(data, &["bitlocker"]);
    if !r.0.is_empty() || !note.is_empty() {
        sections.push(r.section(tr!("BitLocker"), note));
    }
    sections
}

fn add_ip(r: &mut Rows, ip: &Value) {
    r.live(tr!("Adresse IPv4"), f::clean(get(ip, "IPv4")));
    r.live(tr!("Adresse IPv6"), f::clean(get(ip, "IPv6")));
    r.live(tr!("Passerelle"), f::clean(get(ip, "Gateway")));
    r.live(tr!("Serveurs DNS"), f::clean(get(ip, "DNS")));
}

fn page_network(data: &Value) -> Vec<Section> {
    let mut config: Vec<(String, &Value)> = vec![];
    for item in rows(data, "network") {
        let name = text(get(item, "Name"));
        match config.iter_mut().find(|(n, _)| *n == name) {
            Some(slot) => slot.1 = item,
            None => config.push((name, item)),
        }
    }
    let mut sections = vec![];
    for adapter in rows(data, "adapters") {
        let name = f::clean(get(adapter, "Name"));
        let mut r = Rows::default();
        r.add(tr!("Description"), f::clean(get(adapter, "InterfaceDescription")));
        let status = f::clean(get(adapter, "Status"));
        r.live(
            tr!("État"),
            match status.to_lowercase().as_str() {
                "up" => tr!("Connecté"),
                "disconnected" => tr!("Déconnecté"),
                "disabled" => tr!("Désactivé"),
                "not present" => tr!("Absent"),
                _ => status,
            },
        );
        r.live(tr!("Débit"), f::clean(get(adapter, "LinkSpeed")));
        r.add(tr!("Adresse MAC"), f::clean(get(adapter, "MacAddress")));
        if let Some(at) = config.iter().position(|(n, _)| *n == name) {
            add_ip(&mut r, config.remove(at).1);
        }
        sections.push(r.section(name, String::new()));
    }
    for (name, ip) in config {
        // interfaces actives non physiques (VPN, virtuelles) — active non-physical interfaces (VPN, virtual)
        let mut r = Rows::default();
        add_ip(&mut r, ip);
        if !r.0.is_empty() {
            sections.push(r.section(tr!("{0} (interface virtuelle)", name), String::new()));
        }
    }
    if sections.is_empty() {
        sections.push(Rows::default().section(tr!("Interfaces réseau"), error_note(data, &["adapters", "network"])));
    }
    sections
}

fn page_audio(data: &Value) -> Vec<Section> {
    let mut r = Rows::default();
    for device in rows(data, "audio") {
        let value = f::dots(&[f::clean(get(device, "Manufacturer")), f::clean(get(device, "Status"))]);
        r.add(f::clean(get(device, "Name")), if value.is_empty() { tr!("Détecté") } else { value });
    }
    vec![r.section(tr!("Périphériques audio"), error_note(data, &["audio"]))]
}

fn page_battery(data: &Value) -> Vec<Section> {
    let batteries = rows(data, "battery");
    let mut sections = vec![];
    for (i, battery) in batteries.iter().enumerate() {
        let mut r = Rows::default();
        let amount = |key: &str| num(get(battery, key)).filter(|n| *n != 0.0);
        r.add(tr!("Nom"), f::clean(get(battery, "Name")));
        r.live(tr!("Charge"), f::fmt_percent(get(battery, "Charge")));
        if amount("Status").is_some() {
            r.live(tr!("État"), f::fmt_code(get(battery, "Status"), f::BATTERY_STATUS));
        }
        if let Some(design) = amount("DesignCapacity") {
            r.add(tr!("Capacité d'origine"), tr!("{0} mWh", design as i64));
        }
        if let Some(full) = amount("FullCapacity") {
            r.live(tr!("Capacité à pleine charge"), tr!("{0} mWh", full as i64));
        }
        r.live(tr!("Usure"), f::percent(battery_wear(battery)));
        sections.push(r.section(numbered(tr!("Batterie"), i + 1, batteries.len(), ""), String::new()));
    }
    if sections.is_empty() {
        let mut note = error_note(data, &["battery"]);
        if note.is_empty() && truthy(get(data, "os")) {
            note = tr!("Aucune batterie détectée.");
        }
        sections.push(Rows::default().section(tr!("Batterie"), note));
    }
    sections
}

/// Nom lisible (à traduire) d'une source de la collecte. — Readable name (to translate) of a collection source.
pub fn source_label(key: &str) -> &str {
    match key {
        "machine" => "modèle de l'ordinateur",
        "bios" => "BIOS",
        "secureboot" => "démarrage sécurisé",
        "os" => "Windows",
        "cpu" => "processeur",
        "board" => "carte mère",
        "ram" => "mémoire",
        "memoryarray" => "emplacements mémoire",
        "vram" => "mémoire vidéo",
        "gpu" => "carte graphique",
        "disks" | "disks_fallback" => "disques",
        "bitlocker" => "BitLocker",
        "adapters" => "cartes réseau",
        "network" => "configuration IP",
        "temperatures" => "températures",
        "battery" => "batterie",
        "monitors" => "écrans",
        "tpm" => "TPM",
        "pnp" => "périphériques en erreur",
        "license" => "activation Windows",
        other => other,
    }
}

pub fn build_page(data: &Value, page: &str) -> Vec<Section> {
    match page {
        "Système" => page_system(data),
        "Processeur" => page_cpu(data),
        "Mémoire" => page_memory(data),
        "Carte mère" => page_board(data),
        "Graphiques" => page_graphics(data),
        "Stockage" => page_storage(data),
        "Réseau" => page_network(data),
        "Audio" => page_audio(data),
        "Batterie" => page_battery(data),
        _ => vec![],
    }
}

pub fn build_all(data: &Value) -> Vec<(&'static str, Vec<Section>)> {
    DETAIL_PAGES.iter().map(|page| (*page, build_page(data, page))).collect()
}

/// Minuscules sans accents, pour une recherche tolérante. — Lowercase without accents, for a forgiving search.
pub fn fold(value: &str) -> String {
    value.to_lowercase().replace('ß', "ss").nfd().filter(|c| !is_combining_mark(*c)).collect()
}

/// Lignes dont la page, la section, le libellé ou la valeur contiennent tous les mots cherchés.
/// Rows whose page, section, label or value contain all the words searched for.
pub fn search(data: &Value, query: &str) -> Vec<(&'static str, String, Row)> {
    let folded = fold(query);
    let words: Vec<&str> = folded.split_whitespace().collect();
    if words.is_empty() {
        return vec![];
    }
    let mut hits = vec![];
    for (page, sections) in build_all(data) {
        for section in sections {
            for row in section.rows {
                let haystack = fold(&format!("{} {} {} {}", translate(page), section.title, row.label, row.value));
                if words.iter().all(|w| haystack.contains(w)) {
                    hits.push((page, section.title.clone(), row));
                }
            }
        }
    }
    hits
}

/// Différences stables entre deux inventaires : [page › section, libellé, avant, après].
/// Stable differences between two inventories: [page › section, label, before, after].
pub fn diff_reports(before: &Value, after: &Value) -> Vec<[String; 4]> {
    type Entry = ((&'static str, String, String), String);
    fn index(data: &Value) -> Vec<Entry> {
        let mut found: Vec<Entry> = vec![];
        for (page, sections) in build_all(data) {
            for section in sections {
                for row in section.rows.into_iter().filter(|r| !r.volatile) {
                    // Deux périphériques du même nom : numérotés, sinon le second écrase le premier.
                    // Two devices with the same name: numbered, otherwise the second overwrites the first.
                    let (mut key, mut rank) = ((page, section.title.clone(), row.label.clone()), 1);
                    while found.iter().any(|(k, _)| *k == key) {
                        rank += 1;
                        key.2 = format!("{} ({rank})", row.label);
                    }
                    found.push((key, row.value));
                }
            }
        }
        found
    }
    let (old, new) = (index(before), index(after));
    let find = |list: &[Entry], key: &(&'static str, String, String)| list.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone());
    let added = new.iter().filter(|(k, _)| find(&old, k).is_none());
    old.iter()
        .chain(added)
        .filter_map(|(key, _)| {
            let (was, now) = (find(&old, key), find(&new, key));
            (was != now).then(|| {
                let or_dash = |v: Option<String>| v.unwrap_or_else(|| EMPTY.into());
                [format!("{} › {}", translate(key.0), key.1), key.2.clone(), or_dash(was), or_dash(now)]
            })
        })
        .collect()
}
