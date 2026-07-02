use crate::types::{EquityPoint, TradeRecord, BacktestResult, SignalType};

/// Calculate all performance metrics from equity curve and trade records
pub fn calculate_metrics(
    equity_curve: &[EquityPoint],
    trades: &[TradeRecord],
    initial_capital: f64,
) -> BacktestResult {
    let final_equity = equity_curve.last().map(|p| p.value).unwrap_or(initial_capital);

    let total_return = if initial_capital > 0.0 {
        (final_equity - initial_capital) / initial_capital
    } else {
        0.0
    };

    let annual_return = calculate_annual_return(total_return, equity_curve);
    let sharpe_ratio = calculate_sharpe_ratio(equity_curve);
    let max_drawdown = calculate_max_drawdown(equity_curve);
    let win_rate = calculate_win_rate(trades);
    let total_trades = trades.len();

    BacktestResult {
        total_return,
        annual_return,
        sharpe_ratio,
        max_drawdown,
        win_rate,
        total_trades,
        equity_curve: equity_curve.to_vec(),
        trades: trades.to_vec(),
        initial_capital,
        final_equity,
    }
}

/// Total return: (final - initial) / initial
pub fn calculate_total_return(equity_curve: &[EquityPoint], initial_capital: f64) -> f64 {
    let final_equity = equity_curve.last().map(|p| p.value).unwrap_or(initial_capital);
    if initial_capital > 0.0 {
        (final_equity - initial_capital) / initial_capital
    } else {
        0.0
    }
}

/// Annualized return: (1 + total_return)^(365/trading_days) - 1
pub fn calculate_annual_return(total_return: f64, equity_curve: &[EquityPoint]) -> f64 {
    if equity_curve.len() < 2 {
        return 0.0;
    }

    // Estimate trading days from date span
    let first_time = &equity_curve[0].time;
    let last_time = &equity_curve[equity_curve.len() - 1].time;

    // Parse ISO date strings (format: "YYYY-MM-DD")
    let days = estimate_trading_days(first_time, last_time, equity_curve.len());

    if days <= 0.0 {
        return 0.0;
    }

    let years = days / 365.0;
    if years <= 0.0 || total_return <= -1.0 {
        return 0.0;
    }

    (1.0 + total_return).powf(1.0 / years) - 1.0
}

/// Estimate number of days between two ISO date strings
fn estimate_trading_days(start: &str, end: &str, fallback_len: usize) -> f64 {
    // Simple parse of YYYY-MM-DD format
    let parse_date = |s: &str| -> Option<(i32, i32, i32)> {
        let parts: Vec<&str> = s.split('-').collect();
        if parts.len() == 3 {
            let year = parts[0].parse::<i32>().ok()?;
            let month = parts[1].parse::<i32>().ok()?;
            let day = parts[2].parse::<i32>().ok()?;
            Some((year, month, day))
        } else {
            None
        }
    };

    if let (Some(start_date), Some(end_date)) = (parse_date(start), parse_date(end)) {
        // Approximate days using 365-day years and 30-day months
        let start_days = start_date.0 as f64 * 365.0 + start_date.1 as f64 * 30.0 + start_date.2 as f64;
        let end_days = end_date.0 as f64 * 365.0 + end_date.1 as f64 * 30.0 + end_date.2 as f64;
        let diff = end_days - start_days;
        if diff > 0.0 { diff } else { 1.0 }
    } else {
        // Fallback: use number of data points
        (fallback_len - 1) as f64
    }
}

/// Sharpe ratio: mean(daily_returns) / std(daily_returns) * sqrt(252)
pub fn calculate_sharpe_ratio(equity_curve: &[EquityPoint]) -> f64 {
    if equity_curve.len() < 2 {
        return 0.0;
    }

    let mut daily_returns = Vec::with_capacity(equity_curve.len() - 1);
    for i in 1..equity_curve.len() {
        let prev = equity_curve[i - 1].value;
        let curr = equity_curve[i].value;
        if prev > 0.0 {
            daily_returns.push((curr - prev) / prev);
        }
    }

    if daily_returns.is_empty() {
        return 0.0;
    }

    let n = daily_returns.len() as f64;
    let mean = daily_returns.iter().sum::<f64>() / n;

    let variance = daily_returns
        .iter()
        .map(|r| (r - mean) * (r - mean))
        .sum::<f64>()
        / n;

    let std_dev = variance.sqrt();

    if std_dev <= 0.0 {
        return 0.0;
    }

    (mean / std_dev) * (252.0_f64).sqrt()
}

/// Maximum drawdown: max percentage drop from peak to trough
pub fn calculate_max_drawdown(equity_curve: &[EquityPoint]) -> f64 {
    if equity_curve.is_empty() {
        return 0.0;
    }

    let mut peak = equity_curve[0].value;
    let mut max_dd = 0.0;

    for point in equity_curve.iter() {
        if point.value > peak {
            peak = point.value;
        }
        let dd = if peak > 0.0 {
            (peak - point.value) / peak
        } else {
            0.0
        };
        if dd > max_dd {
            max_dd = dd;
        }
    }

    max_dd
}

/// Win rate: number of profitable trades / total trades
pub fn calculate_win_rate(trades: &[TradeRecord]) -> f64 {
    if trades.is_empty() {
        return 0.0;
    }

    // Pair buy and sell trades to determine profitability
    let mut profitable = 0;
    let mut pairs = 0;

    let mut buy_price: Option<f64> = None;

    for trade in trades {
        match trade.signal_type {
            SignalType::Buy => {
                buy_price = Some(trade.price);
            }
            SignalType::Sell => {
                if let Some(buy) = buy_price {
                    if trade.price > buy {
                        profitable += 1;
                    }
                    pairs += 1;
                    buy_price = None;
                }
            }
        }
    }

    if pairs == 0 {
        // Fallback: if no complete pairs, count standalone trades
        // A trade is "profitable" if we have at least one sell above a previous buy
        return 0.0;
    }

    profitable as f64 / pairs as f64
}
