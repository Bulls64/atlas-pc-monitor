//! Conseiller d'évolution mémoire : ce qu'on peut acheter pour augmenter la RAM. Il s'appuie sur les valeurs
//! déclarées par le SMBIOS, parfois fausses ou prudentes : chaque conseil le rappelle.
//!
//! Memory upgrade advisor: what can be bought to increase the RAM. It relies on the values reported by the
//! SMBIOS, sometimes wrong or conservative: every piece of advice says so.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::collect::is_virtual;
use crate::formatting as f;
use crate::val::{get, num, rows};

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
const TARGETS: [i64; 9] = [8, 16, 32, 48, 64, 96, 128, 192, 256];

pub struct MemoryAdvice {
    pub current: String,
    pub spec: String,
    pub options: Vec<(i64, String)>,
    pub notes: Vec<String>,
    pub upgradable: bool,
    pub installed: i64,
}

fn gib(stick: &Value) -> i64 {
    (num(get(stick, "Capacity")).unwrap_or(0.0) / GIB).round_ties_even() as i64
}

fn form(stick: &Value) -> i64 {
    num(get(stick, "FormFactor")).unwrap_or(0.0) as i64
}

fn kind_of(stick: &Value) -> String {
    let kind = f::fmt_memory_type(get(stick, "SMBIOSMemoryType"));
    if f::MEMORY_TYPES.iter().any(|(_, n)| *n == kind) {
        kind
    } else {
        String::new()
    }
}

pub fn gib_text(size: i64) -> String {
    tr!("{0} Go", size)
}

fn plural(count: i64, size: i64) -> String {
    format!("{count} × {}", gib_text(size))
}

pub fn memory_advice(data: &Value) -> Option<MemoryAdvice> {
    let sticks: Vec<&Value> = rows(data, "ram").into_iter().filter(|s| gib(s) != 0).collect();
    if sticks.is_empty() {
        return None;
    }
    let array = get(data, "memoryarray");
    let slots = num(get(array, "MemoryDevices")).unwrap_or(0.0) as i64;
    let max_gib = (num(get(array, "MaxCapacity")).unwrap_or(0.0) * 1024.0 / GIB) as i64;
    let total_sticks = sticks.len() as i64;
    let installed: i64 = sticks.iter().map(|s| gib(s)).sum();

    let types: BTreeSet<String> = sticks.iter().map(|s| kind_of(s)).filter(|t| !t.is_empty()).collect();
    let kind = if types.len() == 1 { types.first().unwrap().clone() } else { String::new() };
    let forms: BTreeSet<i64> = sticks.iter().map(|s| form(s)).collect();
    let socketed: Vec<&&Value> = sticks.iter().filter(|s| matches!(form(s), 8 | 12)).collect();
    let in_sockets = socketed.len() as i64;
    let socket_forms: BTreeSet<i64> = if socketed.is_empty() { forms.clone() } else { socketed.iter().map(|s| form(s)).collect() };
    let shape = match socket_forms.iter().copied().collect::<Vec<_>>()[..] {
        [12] => "SO-DIMM",
        [8] => "DIMM",
        _ => "",
    };
    let speed = sticks.iter().map(|s| num(get(s, "Speed")).unwrap_or(0.0) as i64).max().unwrap_or(0);
    let sizes: BTreeSet<i64> = sticks.iter().map(|s| gib(s)).collect();
    let layout: Vec<String> = sizes.iter().rev().map(|size| plural(sticks.iter().filter(|s| gib(s) == *size).count() as i64, *size)).collect();
    let occupancy = if slots >= total_sticks { tr!(" ; emplacements occupés : {0} sur {1}", total_sticks, slots) } else { String::new() };
    let details = f::joined(&[layout.join(" + ").as_str(), &kind, shape], " ");
    let mut advice = MemoryAdvice {
        current: tr!("{0} installés : {1}{2}.", gib_text(installed), details, occupancy),
        spec: String::new(),
        options: vec![],
        notes: vec![],
        upgradable: false,
        installed,
    };
    if is_virtual(data) {
        advice.notes.push(tr!("Machine virtuelle : la mémoire se règle dans l'hyperviseur, pas en achetant des barrettes."));
        return Some(advice);
    }
    if kind.starts_with("LPDDR") {
        advice.notes.push(tr!("Mémoire {0} soudée à la carte mère : aucune évolution possible.", kind));
        return Some(advice);
    }
    if socketed.is_empty() && forms.iter().any(|x| *x != 0) {
        advice.notes.push(tr!("Aucune barrette amovible détectée (format non DIMM/SO-DIMM) : mémoire probablement soudée."));
        return Some(advice);
    }
    advice.upgradable = true;
    let mut soldered = 0;
    if in_sockets < total_sticks {
        soldered = sticks.iter().filter(|s| !matches!(form(s), 8 | 12)).map(|s| gib(s)).sum();
        advice.notes.push(tr!("{0} semblent soudés à la carte mère : seules les barrettes amovibles se remplacent.", gib_text(soldered)));
    }
    let rate = if speed != 0 { format!("{speed} MT/s") } else { String::new() };
    let spec = f::joined(&[kind.as_str(), shape, &rate], " ");
    advice.spec = if spec.is_empty() { tr!("même type et même format que les barrettes actuelles") } else { spec };
    // SMBIOS incohérent (moins d'emplacements que de barrettes) : on s'en tient aux barrettes vues.
    // Inconsistent SMBIOS (fewer slots than modules): stick to the modules seen.
    let usable = in_sockets.max(if slots != 0 { slots - (total_sticks - in_sockets) } else { 0 });
    let free = usable - in_sockets;
    let mut available: Vec<i64> = match kind.as_str() {
        "DDR3" => vec![2, 4, 8],
        "DDR5" => vec![8, 16, 24, 32, 48, 64],
        _ => vec![4, 8, 16, 32],
    };
    if shape == "SO-DIMM" && kind == "DDR5" {
        available.retain(|s| *s <= 48); // au-delà, pas de SO-DIMM courante — beyond that, no common SO-DIMM
    }
    let ceiling = if max_gib >= installed { max_gib } else { 0 };
    let hardware = if usable > 0 { soldered + usable * available.last().unwrap() } else { 0 };
    let limit = [ceiling, hardware].into_iter().filter(|x| *x != 0).min().unwrap_or(0);

    let socket_sizes: BTreeSet<i64> = socketed.iter().map(|s| gib(s)).collect();
    let mut targets: BTreeSet<i64> = TARGETS.into_iter().collect();
    if soldered != 0 {
        // partie soudée + barrette(s) amovible(s) : les totaux courants sont décalés (8 + 16 = 24 Go…)
        // soldered part + removable module(s): the usual totals are shifted (8 + 16 = 24 GB…)
        targets.extend(available.iter().map(|size| soldered + usable * size));
        advice.notes.push(tr!("Avec une partie soudée, des capacités différentes de chaque côté donnent un double canal partiel."));
    }
    for target in targets {
        if target <= installed || (limit != 0 && target > limit) {
            continue;
        }
        let need = target - soldered;
        let mut ways = vec![];
        // 1. Compléter avec des barrettes identiques (double canal équilibré seulement).
        // 1. Add identical modules (balanced dual channel only).
        if free > 0 && socket_sizes.len() == 1 {
            let size = *socket_sizes.first().unwrap();
            let extra = need - in_sockets * size;
            let total = in_sockets + extra.div_euclid(size);
            if extra > 0 && extra % size == 0 && extra / size <= free && (total % 2 == 0 || usable == 1) {
                let count = extra / size;
                let note = if kind == "DDR5" && total >= 4 { tr!(" (4 barrettes DDR5 : vitesse souvent réduite)") } else { String::new() };
                let what = plural(count, size);
                ways.push(if count == 1 { tr!("ajouter {0} identique", what) } else { tr!("ajouter {0} identiques", what) } + &note);
            }
        }
        // 2. Kit complet de 2 (ou 4) barrettes, en remplaçant l'existant.
        // 2. Complete kit of 2 (or 4) modules, replacing the existing ones.
        let kits: &[i64] = if usable >= 2 { &[2, 4] } else { &[1] };
        for &count in kits {
            if count > usable || need % count != 0 || !available.contains(&(need / count)) {
                continue;
            }
            let kit = plural(count, need / count);
            ways.push(if soldered != 0 && count == 1 {
                tr!("remplacer la barrette amovible par {0}", kit)
            } else if !socketed.is_empty() {
                tr!("remplacer par {0}", kit)
            } else {
                tr!("installer {0}", kit)
            });
            break;
        }
        if !ways.is_empty() {
            advice.options.push((target, ways.join(&tr!(" ; ou "))));
        }
        if advice.options.len() >= 3 {
            break;
        }
    }
    if advice.options.is_empty() {
        advice.notes.push(tr!("Aucune évolution courante trouvée dans les limites déclarées par la carte mère."));
    }
    if max_gib != 0 {
        advice
            .notes
            .push(tr!("Maximum déclaré par la carte mère : {0}. Valeur souvent prudente : vérifier la fiche du fabricant.", gib_text(max_gib)));
    }
    if slots == 0 {
        advice.notes.push(tr!("Nombre d'emplacements inconnu : vérifier le manuel avant d'acheter."));
    }
    advice.notes.push(tr!("Pour un double canal stable avec un profil XMP/EXPO, préférer un kit de barrettes identiques."));
    Some(advice)
}
