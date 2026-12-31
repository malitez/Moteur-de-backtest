#[derive(Debug, Clone)]
pub struct Orderbooks {
    /// Côté demande
    pub ask_side: Vec<ask_side> ,

    /// Côté offre
    pub bid_side: Vec<bid_side>,

    // mid_price = (best_aks - best_bid)/2
    pub mid_price: f64,

    // Spread = best_ask - best_bid
    pub spread : f64,

    //sous-jacent 
    pub underlying: String,

    pub best_ask : f64,

    pub best_bid : f64,

}


impl Orderbooks{
    pub fn calcul_spread(&mut self) {
         
        self.spread = self.best_ask - self.best_bid;

    }

    pub fn calcul_mid_price(&mut self) {

        self.mid_price = self.best_ask + self.best_bid / 2.0;

    }
}