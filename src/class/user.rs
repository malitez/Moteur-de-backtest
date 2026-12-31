use super::Trade;
#[derive(Debug, Clone, Default)]
pub struct User {
    /// Plus haut solde atteint, référence pour le drawdown
    pub peak_balance: f64,
    /// Capital de départ, référence pour le P&L
    pub initial_balance: f64,
    /// Solde du compte, dans la devise du compte
    pub balance: f64,
    /// P&L (Profit and Loss, gain ou perte) en montant
    pub pnl_amount: f64,
    /// P&L en % du capital initial : pnl_amount / capital_initial * 100
    pub pnl_percent: f64,
    /// Ratio de Sharpe (rendement rapporté au risque) :
    /// (rendement_moyen - taux_sans_risque) / écart_type_des_rendements
    pub sharpe_ratio: f64,
    /// Drawdown max (pire chute depuis un sommet), en % :
    /// max((sommet - creux) / sommet) * 100
    pub max_drawdown: f64,
    /// Nombre de trades clôturés
    pub trade_count: u64,
    /// Winrate (% de trades gagnants) : trades_gagnants / trade_count * 100
    pub win_rate: f64,
    /// Gain moyen par trade, pertes comprises : somme des P&L / trade_count
    pub average_pnl_per_trade: f64,
        /// Solde à la fin de la veille
    pub previous_day_balance: f64,
    /// Historique des rendements journaliers (0.02 = +2 %)
    pub daily_returns: Vec<f64>,
    /// Nombre de trades gagnants, nécessaire pour le winrate
    pub winning_trades: u64,
        /// Historique des trades fermés
    pub trade_history: Vec<Trade>,
}

impl User {
    /// Crée un utilisateur avec son capital de départ (le reste à zéro)
    pub fn new(initial_balance: f64) -> Self {
        Self {
            initial_balance,
            balance: initial_balance,
            peak_balance: initial_balance,
            previous_day_balance: initial_balance,
            ..Default::default()
        }
    }

        /// À appeler une fois à chaque trade clôturé
    pub fn update_balance(&mut self, new_balance: f64) {
        // Résultat du trade : à calculer AVANT d'écraser l'ancien solde
        let trade_pnl = new_balance - self.balance;
        self.balance = new_balance;

        // P&L total
        self.pnl_amount = self.balance - self.initial_balance;
        self.pnl_percent = if self.initial_balance > 0.0 {
            self.pnl_amount / self.initial_balance * 100.0
        } else {
            0.0
        };

        // Drawdown max
        self.peak_balance = self.peak_balance.max(self.balance);
        if self.peak_balance > 0.0 {
            let drawdown = (self.peak_balance - self.balance) / self.peak_balance * 100.0;
            self.max_drawdown = self.max_drawdown.max(drawdown);
        }

        // Nombre de trades et winrate
        self.trade_count += 1;
        if trade_pnl > 0.0 {
            self.winning_trades += 1;
        }
        // winrate = gagnants / total * 100
        self.win_rate = self.winning_trades as f64 / self.trade_count as f64 * 100.0;

        // Gain moyen = P&L total / nombre de trades
        self.average_pnl_per_trade = self.pnl_amount / self.trade_count as f64;
    }

    /// À appeler une fois à la fin de chaque journée.
    /// daily_risk_free : taux sans risque par jour (0.0 pour simplifier)
    /// periods_per_year : 252.0 pour des actions, 365.0 pour la crypto
    pub fn update_sharpe_ratio(&mut self, daily_risk_free: f64, periods_per_year: f64) {
        // Évite la division par zéro
        if self.previous_day_balance <= 0.0 {
            return;
        }

        // r = (solde - solde_veille) / solde_veille
        let daily_return =
            (self.balance - self.previous_day_balance) / self.previous_day_balance;
        self.daily_returns.push(daily_return);
        self.previous_day_balance = self.balance;

        // Il faut au moins 2 valeurs pour un écart-type
        let n = self.daily_returns.len();
        if n < 2 {
            return;
        }

        // moyenne = Σ r_i / n
        let mean = self.daily_returns.iter().sum::<f64>() / n as f64;

        // variance = Σ (r_i - moyenne)² / (n - 1)
        let variance = self
            .daily_returns
            .iter()
            .map(|r| (r - mean).powi(2))
            .sum::<f64>()
            / (n - 1) as f64;

        // écart-type = √variance
        let std_dev = variance.sqrt();

        // Sharpe annualisé = (moyenne - r_f) / écart-type * √périodes
        // (1e-12 : en dessous, on considère l'écart-type comme nul)
        self.sharpe_ratio = if std_dev > 1e-12 {
            (mean - daily_risk_free) / std_dev * periods_per_year.sqrt()
        } else {
            0.0
        };
    }
}