use wasm_bindgen::prelude::*;
use js_sys::Function;
use crate::types::{Candlestick, SignalType, AccountState};

/// Strategy trait - defines the interface for trading strategies
pub trait Strategy {
    /// Called once before backtest starts
    fn init(&mut self);

    /// Called on each candle. Returns Some(SignalType) to trade, None to hold.
    fn on_candle(&mut self, candle: &Candlestick, account: &AccountState) -> Option<SignalType>;
}

/// JavaScript callback-based strategy implementation
pub struct JsStrategy {
    callback: Function,
}

impl JsStrategy {
    pub fn new(callback: Function) -> Self {
        JsStrategy { callback }
    }
}

impl Strategy for JsStrategy {
    fn init(&mut self) {
        // No initialization needed for JS strategies
    }

    fn on_candle(&mut self, candle: &Candlestick, account: &AccountState) -> Option<SignalType> {
        // Serialize candle and account to JSON strings
        let candle_json = match serde_json::to_string(candle) {
            Ok(json) => json,
            Err(_) => return None,
        };

        let account_json = match serde_json::to_string(account) {
            Ok(json) => json,
            Err(_) => return None,
        };

        // Call the JavaScript callback function with JSON arguments
        let this = JsValue::null();
        let candle_js = JsValue::from_str(&candle_json);
        let account_js = JsValue::from_str(&account_json);

        match self.callback.call2(&this, &candle_js, &account_js) {
            Ok(result) => {
                let action = result.as_string().unwrap_or_else(|| "hold".to_string());
                match action.as_str() {
                    "buy" => Some(SignalType::Buy),
                    "sell" => Some(SignalType::Sell),
                    _ => None,
                }
            }
            Err(_) => None,
        }
    }
}
