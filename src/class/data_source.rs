use std::path::PathBuf;

use super::DataType;

/// Un fichier validé : son type, son chemin et le ticker trouvé dedans.
#[derive(Debug, Clone)]
pub struct DataSource {
    pub data_type: DataType,
    pub path: PathBuf,
    pub ticker: String,
}