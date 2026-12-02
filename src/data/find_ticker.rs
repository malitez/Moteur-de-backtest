use serde_json::Value;

use super::ticker_keys::TICKER_KEYS;

/// Cherche récursivement une clé "ticker" dans le JSON (objets et tableaux).
pub fn find_ticker(value: &Value) -> Option<String> {
    match value {
        Value::Object(map) => {
            for (key, val) in map {
                if TICKER_KEYS.contains(&key.to_lowercase().as_str()) {
                    if let Some(s) = val.as_str() {
                        return Some(s.to_string());
                    }
                }
            }
            map.values().find_map(find_ticker)
        }
        Value::Array(items) => items.iter().find_map(find_ticker),
        _ => None,
    }
}