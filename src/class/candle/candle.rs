/// Une bougie : résumé du prix sur un intervalle de temps
#[derive(Debug, Clone, Copy)]
pub struct Candle {
    /// Date d'ouverture, timestamp Unix en secondes
    pub open_date: i64,
    /// Date de fermeture
    pub close_date: i64,
    /// Prix à l'ouverture
    pub open_price: f64,
    /// Prix à la fermeture
    pub close_price: f64,
}