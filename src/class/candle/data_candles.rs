use super::Candle;

/// Liste des bougies, de la plus ancienne à la plus récente
#[derive(Debug, Clone, Default)]
pub struct DataCandles {
    pub candles: Vec<Candle>,
}