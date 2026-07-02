use crate::types::{BacktestResult, Candlestick, SignalType, TradeRecord, AccountState, EquityPoint};
use crate::strategy::Strategy;
use crate::metrics;

/// Backtest engine that simulates trading over historical candle data
pub struct BacktestEngine {
    initial_capital: f64,
    commission: f64,
    candles: Vec<Candlestick>,
}

impl BacktestEngine {
    pub fn new(initial_capital: f64, commission: f64, candles: Vec<Candlestick>) -> Self {
        BacktestEngine {
            initial_capital,
            commission,
            candles,
        }
    }

    /// Run the backtest with the given strategy
    pub fn run<S: Strategy>(&mut self, strategy: &mut S) -> BacktestResult {
        let mut cash = self.initial_capital;
        let mut position = 0.0;
        let mut equity_curve: Vec<EquityPoint> = Vec::with_capacity(self.candles.len());
        let mut trades: Vec<TradeRecord> = Vec::new();

        // Initialize strategy
        strategy.init();

        // Process each candle
        for candle in &self.candles {
            let equity = cash + position * candle.close;
            let account = AccountState {
                position,
                cash,
                equity,
            };

            // Record equity point
            equity_curve.push(EquityPoint {
                time: candle.time.clone(),
                value: equity,
            });

            // Ask strategy for signal
            if let Some(signal) = strategy.on_candle(candle, &account) {
                match signal {
                    SignalType::Buy => {
                        // Buy with all available cash
                        if cash > 0.0 {
                            let commission_cost = cash * self.commission;
                            let available_cash = cash - commission_cost;
                            let shares = available_cash / candle.close;
                            if shares > 0.0 {
                                position += shares;
                                cash = 0.0;
                                trades.push(TradeRecord {
                                    time: candle.time.clone(),
                                    signal_type: SignalType::Buy,
                                    price: candle.close,
                                    reason: format!(
                                        "买入 {} 股 @ {:.2}，手续费: {:.2}",
                                        shares, candle.close, commission_cost
                                    ),
                                });
                            }
                        }
                    }
                    SignalType::Sell => {
                        // Sell all position
                        if position > 0.0 {
                            let proceeds = position * candle.close;
                            let commission_cost = proceeds * self.commission;
                            cash = proceeds - commission_cost;
                            trades.push(TradeRecord {
                                time: candle.time.clone(),
                                signal_type: SignalType::Sell,
                                price: candle.close,
                                reason: format!(
                                    "卖出 {} 股 @ {:.2}，手续费: {:.2}",
                                    position, candle.close, commission_cost
                                ),
                            });
                            position = 0.0;
                        }
                    }
                }
            }
        }

        // If still holding at the end, liquidate at last price
        if position > 0.0 {
            if let Some(last_candle) = self.candles.last() {
                let proceeds = position * last_candle.close;
                let commission_cost = proceeds * self.commission;
                cash = proceeds - commission_cost;
                position = 0.0;
            }
        }

        // Calculate final equity for the last equity point entry
        if let Some(last_point) = equity_curve.last_mut() {
            last_point.value = cash + position * self.candles.last().map(|c| c.close).unwrap_or(0.0);
        }

        metrics::calculate_metrics(&equity_curve, &trades, self.initial_capital)
    }
}
