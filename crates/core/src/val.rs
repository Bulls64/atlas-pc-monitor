//! Lecture tolérante de l'inventaire (JSON).
//!
//! Forgiving access to the inventory (JSON).

use serde_json::Value;

static NULL: Value = Value::Null;

/// `v[key]`, ou Null si la clé manque. — `v[key]`, or Null if the key is missing.
pub fn get<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or(&NULL)
}

/// Éléments d'une section-liste ; seuls les objets sont gardés. — Items of a list section; only objects are kept.
pub fn rows<'a>(v: &'a Value, key: &str) -> Vec<&'a Value> {
    match get(v, key) {
        Value::Array(items) => items.iter().filter(|i| i.is_object()).collect(),
        _ => Vec::new(),
    }
}

/// Premier élément d'une section-liste, sinon Null. — First item of a list section, otherwise Null.
pub fn first<'a>(v: &'a Value, key: &str) -> &'a Value {
    rows(v, key).first().copied().unwrap_or(&NULL)
}

pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// Texte d'une valeur, comme l'affichait la version Python (jusqu'à la 1.3.0). — Text of a value, as shown by the Python version (up to 1.3.0).
pub fn text(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// `str(value or "")`.
pub fn text_or_empty(v: &Value) -> String {
    if truthy(v) {
        text(v)
    } else {
        String::new()
    }
}

/// Convertit en nombre, ou None si la valeur n'est pas exploitable. — Converts to a number, or None if it cannot be used.
pub fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
    .filter(|n| n.is_finite())
}

pub fn int(v: &Value) -> Option<i64> {
    num(v).map(|n| n as i64)
}
