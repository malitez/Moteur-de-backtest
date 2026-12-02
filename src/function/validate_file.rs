use std::path::Path;

use crate::class::FileFormat;

/// Vérifie : le chemin existe, c'est un fichier, l'extension est csv ou json.
pub fn validate_file(path: &Path) -> Result<FileFormat, String> {
    if !path.exists() {
        return Err("le chemin n'existe pas".to_string());
    }
    if !path.is_file() {
        return Err("ce chemin n'est pas un fichier".to_string());
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase());

    match ext.as_deref() {
        Some("csv") => Ok(FileFormat::Csv),
        Some("json") => Ok(FileFormat::Json),
        _ => Err("l'extension doit être .csv ou .json".to_string()),
    }
}