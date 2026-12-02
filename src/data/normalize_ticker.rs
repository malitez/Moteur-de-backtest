/// "btc-usdt" et "BTC/USDT" deviennent tous les deux "BTCUSDT".
pub fn normalize_ticker(raw: &str) -> String {
    raw.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase()
}