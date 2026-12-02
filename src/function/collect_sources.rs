use crate::class::{DataSource, DataType};

use super::ask_source::ask_source;
use super::{ask_data_type, ask_yes_no, check_ticker_consistency};

/// Boucle principale de la phase 1 : renvoie 1 à 3 fichiers validés et cohérents.
pub fn collect_sources() -> Vec<DataSource> {
    let mut sources: Vec<DataSource> = Vec::new();

    loop {
        let available: Vec<DataType> = DataType::ALL
            .iter()
            .copied()
            .filter(|dt| !sources.iter().any(|s| s.data_type == *dt))
            .collect();

        let data_type = ask_data_type(&available);
        let candidate = ask_source(data_type);

        // on teste la cohérence AVANT d'accepter le fichier
        let mut test = sources.clone();
        test.push(candidate.clone());
        if let Err(msg) = check_ticker_consistency(&test) {
            println!("\n{msg}\nCe fichier est refusé, recommence.");
            continue;
        }
        sources.push(candidate);

        if sources.len() == DataType::ALL.len() {
            println!("\nLes 3 types de données sont chargés.");
            break;
        }
        if !ask_yes_no("\nVoulez-vous ajouter un autre type de données ?") {
            break;
        }
    }
    sources
}