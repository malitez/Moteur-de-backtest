use std::path::PathBuf;

use crate::class::{DataSource, DataType};
use crate::data;

use super::{read_line, validate_file};

/// Redemande le chemin tant que le fichier n'est pas valide et que le ticker n'est pas lisible.
pub fn ask_source(data_type: DataType) -> DataSource {
    loop {
        let raw = read_line(&format!("Chemin du fichier ({data_type}) : "));
        // enlève les guillemets ajoutés par un glisser-déposer dans le terminal
        let path = PathBuf::from(raw.trim_matches(|c| c == '"' || c == '\''));

        let format = match validate_file(&path) {
            Ok(f) => f,
            Err(e) => {
                println!("Fichier invalide : {e}.");
                continue;
            }
        };
        match data::read_ticker(&path, format) {
            Ok(ticker) => return DataSource { data_type, path, ticker },
            Err(e) => println!("Ticker introuvable : {e}."),
        }
    }
}