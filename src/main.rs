// Déclare le dossier models (Rust lit models/mod.rs)
mod class;

use class::{Side, Trade, User};
use class::DataCandles;
use class::Candle;

fn main() {
    let mut user = User::new(10_000.0);
    // Au plus un trade ouvert à la fois
    let mut open_trade: Option<Trade> = Some(Trade::new(
        "BTCUSDT", 60_000.0, 0.5, 1_798_329_600, Side::Long,
    ));

    // take() sort le trade et laisse None à la place
    if let Some(trade) = open_trade.take() {
        trade.close(&mut user, 61_000.0, 1_798_333_200);
    }

    // La place est libre pour le suivant
    open_trade = Some(Trade::new( "BTCUSDT", 61_000.0, 0.5, 1_798_336_800, Side::Short,));
    
    println!("Solde : {:.2}", user.balance);                  // 10500.00
    println!("Trades fermés : {}", user.trade_history.len()); // 1
    let mut data = DataCandles::default(); // liste vide
    data.candles.push(Candle {
        open_date: 1_798_329_600,
        close_date: 1_798_333_200,
        open_price: 60_000.0,
        close_price: 61_000.0,
    })

}