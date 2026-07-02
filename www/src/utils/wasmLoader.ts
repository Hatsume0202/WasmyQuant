import type { Candlestick, BacktestResult, EquityPoint, TradeRecord, AccountState } from '../types'

// Try to load the WASM module dynamically
let wasmModule: any = null
let wasmLoaded = false

async function loadWasm(): Promise<boolean> {
  if (wasmLoaded) return true
  try {
    // In production, the WASM file would be served alongside the app
    // Use a runtime-computed path to prevent Rollup from trying to resolve at build time
    const wasmPath = '/wasm/backtest.js'
    const wasm = await import(/* @vite-ignore */ wasmPath)
    await wasm.default()
    wasmModule = wasm
    wasmLoaded = true
    return true
  } catch {
    console.warn('WASM module not available, using JavaScript fallback engine')
    return false
  }
}

/**
 * Pure TypeScript fallback backtest engine.
 * This runs when the WASM module is not available, enabling full demo capability.
 */
function runBacktestFallback(
  candles: Candlestick[],
  strategyCode: string,
  initialCapital: number,
  commission: number
): BacktestResult {
  // Extract the onCandle function from strategy code
  let onCandle: (candle: Candlestick, account: AccountState) => string

  try {
    // Create a sandboxed function from the strategy code
    // The strategy code should define an onCandle function
    const wrappedCode = `
      ${strategyCode}
      return onCandle;
    `
    // Use Function constructor to create a scope for the strategy
    const strategyFn = new Function(wrappedCode)
    onCandle = strategyFn()

    if (typeof onCandle !== 'function') {
      throw new Error('Strategy code must define an onCandle function')
    }
  } catch (e: any) {
    throw new Error(`Failed to parse strategy code: ${e.message}`)
  }

  // Initialize backtest state
  let cash = initialCapital
  let position = 0
  const equityCurve: EquityPoint[] = []
  const trades: TradeRecord[] = []

  // Process each candle
  for (const candle of candles) {
    const equity = cash + position * candle.close
    const account: AccountState = {
      position,
      cash,
      equity,
    }

    // Record equity point
    equityCurve.push({
      time: candle.time,
      value: equity,
    })

    // Call strategy
    let signal: string
    try {
      signal = onCandle(candle, account) || 'hold'
    } catch (e) {
      // Strategy error on this candle, skip
      signal = 'hold'
    }

    // Process signals
    if (signal === 'buy' && cash > 0) {
      const commissionCost = cash * commission
      const availableCash = cash - commissionCost
      const shares = availableCash / candle.close
      if (shares > 0) {
        position += shares
        cash = 0
        trades.push({
          time: candle.time,
          signal_type: 'Buy',
          price: candle.close,
          reason: `买入 ${shares.toFixed(4)} 股 @ ${candle.close.toFixed(2)}，手续费: ${commissionCost.toFixed(2)}`,
        })
      }
    } else if (signal === 'sell' && position > 0) {
      const proceeds = position * candle.close
      const commissionCost = proceeds * commission
      cash = proceeds - commissionCost
      trades.push({
        time: candle.time,
        signal_type: 'Sell',
        price: candle.close,
        reason: `卖出 ${position.toFixed(4)} 股 @ ${candle.close.toFixed(2)}，手续费: ${commissionCost.toFixed(2)}`,
      })
      position = 0
    }
  }

  // Liquidate remaining position at last price
  if (position > 0 && candles.length > 0) {
    const lastCandle = candles[candles.length - 1]
    const proceeds = position * lastCandle.close
    const commissionCost = proceeds * commission
    cash = proceeds - commissionCost
    position = 0
  }

  // Calculate final equity
  const finalEquity = cash + position * (candles.length > 0 ? candles[candles.length - 1].close : 0)

  // Update last equity point
  if (equityCurve.length > 0) {
    equityCurve[equityCurve.length - 1].value = finalEquity
  }

  // Calculate metrics
  const totalReturn = initialCapital > 0 ? (finalEquity - initialCapital) / initialCapital : 0
  const annualReturn = calculateAnnualReturn(totalReturn, equityCurve)
  const sharpeRatio = calculateSharpeRatio(equityCurve)
  const maxDrawdown = calculateMaxDrawdown(equityCurve)
  const winRate = calculateWinRate(trades)
  const totalTrades = trades.length

  return {
    total_return: totalReturn,
    annual_return: annualReturn,
    sharpe_ratio: sharpeRatio,
    max_drawdown: maxDrawdown,
    win_rate: winRate,
    total_trades: totalTrades,
    equity_curve: equityCurve,
    trades,
    initial_capital: initialCapital,
    final_equity: finalEquity,
  }
}

// ---- Metric calculation functions ----

function parseDate(s: string): number {
  const parts = s.split('-')
  if (parts.length === 3) {
    const year = parseInt(parts[0])
    const month = parseInt(parts[1])
    const day = parseInt(parts[2])
    return year * 365 + month * 30 + day
  }
  return 0
}

function calculateAnnualReturn(totalReturn: number, equityCurve: EquityPoint[]): number {
  if (equityCurve.length < 2) return 0
  const firstTime = equityCurve[0].time
  const lastTime = equityCurve[equityCurve.length - 1].time
  let days = parseDate(lastTime) - parseDate(firstTime)
  if (days <= 0) days = equityCurve.length - 1
  const years = days / 365
  if (years <= 0 || totalReturn <= -1) return 0
  return Math.pow(1 + totalReturn, 1 / years) - 1
}

function calculateSharpeRatio(equityCurve: EquityPoint[]): number {
  if (equityCurve.length < 2) return 0
  const dailyReturns: number[] = []
  for (let i = 1; i < equityCurve.length; i++) {
    const prev = equityCurve[i - 1].value
    const curr = equityCurve[i].value
    if (prev > 0) {
      dailyReturns.push((curr - prev) / prev)
    }
  }
  if (dailyReturns.length === 0) return 0
  const n = dailyReturns.length
  const mean = dailyReturns.reduce((a, b) => a + b, 0) / n
  const variance = dailyReturns.reduce((sum, r) => sum + (r - mean) * (r - mean), 0) / n
  const stdDev = Math.sqrt(variance)
  if (stdDev <= 0) return 0
  return (mean / stdDev) * Math.sqrt(252)
}

function calculateMaxDrawdown(equityCurve: EquityPoint[]): number {
  if (equityCurve.length === 0) return 0
  let peak = equityCurve[0].value
  let maxDd = 0
  for (const point of equityCurve) {
    if (point.value > peak) peak = point.value
    const dd = peak > 0 ? (peak - point.value) / peak : 0
    if (dd > maxDd) maxDd = dd
  }
  return maxDd
}

function calculateWinRate(trades: TradeRecord[]): number {
  if (trades.length === 0) return 0
  let buyPrice: number | null = null
  let profitable = 0
  let pairs = 0
  for (const trade of trades) {
    if (trade.signal_type === 'Buy') {
      buyPrice = trade.price
    } else if (trade.signal_type === 'Sell') {
      if (buyPrice !== null) {
        if (trade.price > buyPrice) profitable++
        pairs++
        buyPrice = null
      }
    }
  }
  if (pairs === 0) return 0
  return profitable / pairs
}

/**
 * Main runBacktest function.
 * Tries WASM first, falls back to pure TypeScript implementation.
 */
export async function runBacktest(
  candles: Candlestick[],
  strategyCode: string,
  initialCapital: number,
  commission: number
): Promise<BacktestResult> {
  // Try WASM first
  const wasmAvailable = await loadWasm()

  if (wasmAvailable && wasmModule?.run_backtest) {
    try {
      const candlesJson = JSON.stringify(candles)
      // For WASM, we need to create a wrapper callback because wasm-bindgen
      // expects a JavaScript Function object
      const resultJson = wasmModule.run_backtest(
        candlesJson,
        strategyCode,
        initialCapital,
        commission
      )
      return JSON.parse(resultJson)
    } catch (e) {
      console.warn('WASM backtest failed, falling back to JS engine:', e)
    }
  }

  // Use JavaScript fallback
  return runBacktestFallback(candles, strategyCode, initialCapital, commission)
}

/**
 * Synchronous version for simpler usage (always uses JS fallback).
 */
export function runBacktestSync(
  candles: Candlestick[],
  strategyCode: string,
  initialCapital: number,
  commission: number
): BacktestResult {
  return runBacktestFallback(candles, strategyCode, initialCapital, commission)
}
