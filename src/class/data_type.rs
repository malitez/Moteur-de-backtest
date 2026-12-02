use std::fmt;

/// Les 3 types de données possibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataType {
    Candles,   // bougies (OHLCV)
    OrderBook, // carnet d'ordres
    Trades,    // trades tick par tick
}

impl DataType {
    pub const ALL: [DataType; 3] = [DataType::Candles, DataType::OrderBook, DataType::Trades];
}

impl fmt::Display for DataType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let label = match self {
            DataType::Candles => "Bougies",
            DataType::OrderBook => "Order book",
            DataType::Trades => "Trades tick par tick",
        };
        write!(f, "{label}")
    }
}