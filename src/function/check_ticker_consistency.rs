use crate::class::DataSource;
use crate::data;

/// Vérifie que tous les fichiers parlent du même ticker.
pub fn check_ticker_consistency(sources: &[DataSource]) -> Result<(), String> {
    let Some(first) = sources.first() else { return Ok(()) };
    let reference = data::normalize_ticker(&first.ticker);

    if sources
        .iter()
        .all(|s| data::normalize_ticker(&s.ticker) == reference)
    {
        return Ok(());
    }
    let detail = sources
        .iter()
        .map(|s| format!("  - {} : {}", s.data_type, s.ticker))
        .collect::<Vec<_>>()
        .join("\n");
    Err(format!(
        "Attention, le ticker n'est pas le même partout :\n{detail}\nVeuillez vérifier le jeu de données que vous avez donné au programme."
    ))
}