export interface Candlestick {
  time: string
  open: number
  high: number
  low: number
  close: number
  volume: number
}

export interface BacktestResult {
  total_return: number
  annual_return: number
  sharpe_ratio: number
  max_drawdown: number
  win_rate: number
  total_trades: number
  equity_curve: EquityPoint[]
  trades: TradeRecord[]
  initial_capital: number
  final_equity: number
}

export interface EquityPoint {
  time: string
  value: number
}

export interface TradeRecord {
  time: string
  signal_type: string
  price: number
  reason: string
}

export interface AccountState {
  position: number
  cash: number
  equity: number
}
