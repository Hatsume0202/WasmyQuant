use wasm_bindgen::prelude::*;
use crate::types::Candlestick;
use crate::strategy::JsStrategy;
use crate::engine::BacktestEngine;

mod types;
mod engine;
mod strategy;
mod metrics;

/// Run a backtest from JavaScript.
///
/// # Arguments
/// * `candles_json` - JSON string of Candlestick array
/// * `strategy_callback` - JavaScript function that receives (candleJson, accountJson) and returns "buy"/"sell"/"hold"
/// * `initial_capital` - Starting capital amount
/// * `commission` - Commission rate (e.g. 0.001 for 0.1%)
///
/// # Returns
/// JSON string of BacktestResult
#[wasm_bindgen]
pub fn run_backtest(
    candles_json: &str,
    strategy_callback: js_sys::Function,
    initial_capital: f64,
    commission: f64,
) -> String {
    // Parse candles from JSON
    let candles: Vec<Candlestick> = match serde_json::from_str(candles_json) {
        Ok(c) => c,
        Err(e) => {
            return serde_json::json!({
                "error": format!("Failed to parse candles: {}", e)
            })
            .to_string();
        }
    };

    if candles.is_empty() {
        return serde_json::json!({
            "error": "No candle data provided"
        })
        .to_string();
    }

    // Create strategy and engine
    let mut strategy = JsStrategy::new(strategy_callback);
    let mut engine = BacktestEngine::new(initial_capital, commission, candles);

    // Run backtest
    let result = engine.run(&mut strategy);

    // Serialize result to JSON
    serde_json::to_string(&result).unwrap_or_else(|e| {
        serde_json::json!({
            "error": format!("Failed to serialize result: {}", e)
        })
        .to_string()
    })
}
