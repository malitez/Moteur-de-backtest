use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use serde_json::Value;

use super::find_ticker::find_ticker;

pub fn read_ticker_json(path: &Path) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("Ouverture impossible : {e}"))?;
    let value: Value = serde_json::from_reader(BufReader::new(file))
        .map_err(|e| format!("JSON invalide : {e}"))?;

    find_ticker(&value)
        .ok_or_else(|| "aucune clé ticker/symbol/instId trouvée dans le JSON".to_string())
}