use super::User;

/// Sens du trade
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    /// Achat : on gagne si le prix monte
    Long,
    /// Vente à découvert : on gagne si le prix baisse
    Short,
}

#[derive(Debug, Clone)]
pub struct Trade {
    /// Sous-jacent visé (l'actif tradé), ex : "BTCUSDT"
    pub underlying: String,
    /// Sens du trade
    pub side: Side,
    /// Taille de la position, en unités du sous-jacent
    pub size: f64,
    /// Prix d'entrée
    pub entry_price: f64,
    /// Prix de sortie (None tant que le trade est ouvert)
    pub exit_price: Option<f64>,
    /// Date d'entrée, en timestamp Unix (secondes depuis le 01/01/1970 UTC)
    pub entry_date: i64,
    /// Date de sortie (None tant que le trade est ouvert)
    pub exit_date: Option<i64>,
}

impl Trade {
    /// Ouvre un nouveau trade : pas encore de prix ni de date de sortie
    pub fn new( underlying: &str, entry_price: f64, size: f64, entry_date: i64, side: Side,) -> Self {
        Self {
            underlying: underlying.to_string(),
            side,
            size,
            entry_price,
            exit_price: None,
            entry_date,
            exit_date: None,
        }
    }

    /// Ferme le trade, met à jour le compte puis range le trade dans l'historique.
    /// `mut self` (sans &) : la méthode prend possession du trade.
    pub fn close(mut self, user: &mut User, exit_price: f64, exit_date: i64) -> f64 {
        self.exit_price = Some(exit_price);
        self.exit_date = Some(exit_date);

        let pnl = match self.side {
            Side::Long => (exit_price - self.entry_price) * self.size,
            Side::Short => (self.entry_price - exit_price) * self.size,
        };

        user.update_balance(user.balance + pnl);
        user.trade_history.push(self); // le trade est déplacé dans la liste

        pnl
    }
}