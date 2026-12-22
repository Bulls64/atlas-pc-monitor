//! Mode partage : copie de l'inventaire sans les identifiants d'un poste précis (nom, domaine, numéros de série,
//! fin des adresses MAC et IPv4, IPv6). Tout ce qui sert au diagnostic est conservé.
//!
//! Sharing mode: copy of the inventory without the identifiers of a specific computer (name, domain, serial
//! numbers, end of MAC and IPv4 addresses, IPv6). Everything useful for diagnosis is kept.

use std::net::IpAddr;

use serde_json::Value;

use crate::val::{get, text_or_empty, truthy};

fn mask() -> String {
    tr!("[masqué]")
}

/// Garde le préfixe du fabricant (OUI). — Keeps the manufacturer prefix (OUI).
pub fn mask_mac(value: &Value) -> String {
    let raw = text_or_empty(value).trim().to_string();
    if raw.is_empty() {
        return raw;
    }
    let parts: Vec<&str> = raw.split(['-', ':']).collect();
    if parts.len() != 6 || !parts.iter().all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit())) {
        return mask();
    }
    let sep = if raw.contains('-') { "-" } else { ":" };
    [parts[0], parts[1], parts[2], "xx", "xx", "xx"].join(sep)
}

/// IPv4 : dernier octet masqué. IPv6 : masquée entièrement. — IPv4: last octet masked. IPv6: masked entirely.
pub fn mask_ip(value: &Value) -> String {
    let raw = text_or_empty(value);
    let masked: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .map(|address| match address.split('%').next().unwrap().parse::<IpAddr>() {
            Ok(IpAddr::V4(ip)) => {
                let o = ip.octets();
                format!("{}.{}.{}.x", o[0], o[1], o[2])
            }
            Ok(IpAddr::V6(ip)) if ip.segments()[0] & 0xffc0 == 0xfe80 => format!("fe80::{}", mask()),
            _ => mask(),
        })
        .collect();
    masked.join(", ")
}

fn each(data: &mut Value, section: &str, mut edit: impl FnMut(&mut Value)) {
    match data.get_mut(section) {
        Some(Value::Array(items)) => items.iter_mut().filter(|i| i.is_object()).for_each(edit),
        Some(object @ Value::Object(_)) => edit(object),
        _ => {}
    }
}

pub fn anonymize(data: &Value) -> Value {
    let mut shared = data.clone();
    if !data.is_object() || truthy(get(data, "anonymized")) {
        return shared;
    }
    shared["anonymized"] = Value::Bool(true);
    each(&mut shared, "system", |host| {
        if truthy(get(host, "computer")) {
            host["computer"] = tr!("POSTE-MASQUÉ").into();
        }
    });
    each(&mut shared, "machine", |machine| {
        if truthy(get(machine, "PartOfDomain")) && truthy(get(machine, "Domain")) {
            machine["Domain"] = mask().into();
        }
    });
    for section in ["bios", "board", "ram", "disks", "monitors"] {
        each(&mut shared, section, |row| {
            if !text_or_empty(get(row, "SerialNumber")).trim().is_empty() {
                row["SerialNumber"] = mask().into();
            }
        });
    }
    each(&mut shared, "adapters", |adapter| {
        if truthy(get(adapter, "MacAddress")) {
            adapter["MacAddress"] = mask_mac(get(adapter, "MacAddress")).into();
        }
    });
    each(&mut shared, "network", |config| {
        for key in ["IPv4", "IPv6", "Gateway", "DNS"] {
            if truthy(get(config, key)) {
                config[key] = mask_ip(get(config, key)).into();
            }
        }
    });
    shared
}
