import { ref } from 'vue'
import type { Candlestick, BacktestResult } from '../types'
import { runBacktestSync } from '../utils/wasmLoader'

export function useBacktest() {
  const isRunning = ref(false)
  const result = ref<BacktestResult | null>(null)
  const error = ref<string | null>(null)

  async function execute(
    candles: Candlestick[],
    strategyCode: string,
    initialCapital: number,
    commission: number
  ) {
    isRunning.value = true
    error.value = null

    try {
      // Use a small delay to allow UI to update before computation
      await new Promise(resolve => setTimeout(resolve, 50))

      // Run backtest synchronously (fast enough for demo data)
      const backtestResult = runBacktestSync(candles, strategyCode, initialCapital, commission)
      result.value = backtestResult
    } catch (e: any) {
      error.value = e.message || String(e)
      result.value = null
    } finally {
      isRunning.value = false
    }
  }

  function clearResult() {
    result.value = null
    error.value = null
  }

  return { isRunning, result, error, execute, clearResult }
}
