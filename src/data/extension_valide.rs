use std::path::Path;

/// Vérifie que le chemin a une extension .json ou .csv (insensible à la casse).
pub fn extension_valide(chemin: &str) -> bool {
    matches!(
        Path::new(chemin)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_lowercase())
            .as_deref(),
        Some("json") | Some("csv")
    )
}