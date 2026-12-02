use std::path::Path;

use super::ticker_keys::TICKER_KEYS;

pub fn read_ticker_csv(path: &Path) -> Result<String, String> {
    let mut reader = csv::Reader::from_path(path).map_err(|e| format!("CSV illisible : {e}"))?;

    let headers = reader
        .headers()
        .map_err(|e| format!("En-tête CSV illisible : {e}"))?
        .clone();
    let col = headers
        .iter()
        .position(|h| TICKER_KEYS.contains(&h.trim().to_lowercase().as_str()))
        .ok_or("aucune colonne ticker/symbol trouvée dans l'en-tête du CSV")?;

    let first_row = reader
        .records()
        .next()
        .ok_or("le CSV ne contient aucune ligne de données")?
        .map_err(|e| format!("Ligne CSV illisible : {e}"))?;

    match first_row.get(col).map(str::trim) {
        Some(t) if !t.is_empty() => Ok(t.to_string()),
        _ => Err("la colonne ticker est vide sur la première ligne".to_string()),
    }
}