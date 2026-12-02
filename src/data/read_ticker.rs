use std::path::Path;

use crate::class::FileFormat;

use super::ticker_csv::read_ticker_csv;
use super::ticker_json::read_ticker_json;

pub fn read_ticker(path: &Path, format: FileFormat) -> Result<String, String> {
    match format {
        FileFormat::Csv => read_ticker_csv(path),
        FileFormat::Json => read_ticker_json(path),
    }
}