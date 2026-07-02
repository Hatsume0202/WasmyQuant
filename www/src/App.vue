<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import StrategyEditor from './components/StrategyEditor.vue'
import BacktestPanel from './components/BacktestPanel.vue'
import KLineChart from './components/KLineChart.vue'
import EquityChart from './components/EquityChart.vue'
import { useBacktest } from './composables/useBacktest'
import type { Candlestick } from './types'

const { isRunning, result, error, execute } = useBacktest()

// Strategy code - default is dual moving average crossover
const strategyCode = ref(`// 双均线交叉策略
// onCandle 在每个K线被调用，需要返回 'buy', 'sell', 或 'hold'
// candle: { time, open, high, low, close, volume }
// account: { position, cash, equity }

let shortPeriod = 5;
let longPeriod = 20;
let priceHistory = [];

function onCandle(candle, account) {
    priceHistory.push(candle.close);
    if (priceHistory.length > longPeriod) {
        priceHistory.shift();
    }
    if (priceHistory.length < longPeriod) return 'hold';

    let shortSma = priceHistory.slice(-shortPeriod).reduce((a,b)=>a+b,0) / shortPeriod;
    let longSma = priceHistory.slice(-longPeriod).reduce((a,b)=>a+b,0) / longPeriod;

    if (shortSma > longSma && account.position === 0) return 'buy';
    if (shortSma < longSma && account.position > 0) return 'sell';
    return 'hold';
}`)

// Generate demo candle data
function generateDemoCandles(count: number = 200): Candlestick[] {
  const candles: Candlestick[] = []
  let price = 100.0
  let volatility = 2.0

  const startDate = new Date(2024, 0, 2) // Jan 2, 2024

  for (let i = 0; i < count; i++) {
    // Advance date, skipping weekends
    const date = new Date(startDate)
    date.setDate(date.getDate() + i)

    // Skip to Monday if weekend
    const dayOfWeek = date.getDay()
    if (dayOfWeek === 0) date.setDate(date.getDate() + 1)
    if (dayOfWeek === 6) date.setDate(date.getDate() + 2)

    const timeStr = date.toISOString().split('T')[0]

    // Random walk with mean reversion
    const change = (Math.random() - 0.48) * volatility // slight upward bias
    const open = price
    const close = price + change

    // Generate high/low around open/close
    const sessionHigh = Math.max(open, close) + Math.random() * volatility * 0.5
    const sessionLow = Math.min(open, close) - Math.random() * volatility * 0.5

    const volume = 10000 + Math.random() * 90000

    candles.push({
      time: timeStr,
      open: Math.round(open * 100) / 100,
      high: Math.round(sessionHigh * 100) / 100,
      low: Math.round(sessionLow * 100) / 100,
      close: Math.round(close * 100) / 100,
      volume: Math.round(volume),
    })

    price = close

    // Gradually increase volatility
    if (i % 50 === 0) volatility = Math.min(5, volatility + 0.3)
  }

  return candles
}

const demoCandles = ref<Candlestick[]>([])
const initialCapital = ref(100000)
const commission = ref(0.001)

onMounted(() => {
  demoCandles.value = generateDemoCandles(200)
})

function handleRun() {
  execute(demoCandles.value, strategyCode.value, initialCapital.value, commission.value)
}

// Whether we have results to show
const hasResults = computed(() => result.value !== null && !error.value)
</script>

<template>
  <div class="app-container">
    <!-- Header -->
    <header class="app-header">
      <h1 class="app-title">
        <span class="title-icon">📈</span>
        WasmyQuant 量化回测工具
      </h1>
      <span class="app-subtitle">WebAssembly 驱动的策略回测平台</span>
    </header>

    <!-- Main Content -->
    <main class="app-main">
      <!-- Left Panel -->
      <div class="left-panel">
        <StrategyEditor v-model="strategyCode" />
        <BacktestPanel
          :isRunning="isRunning"
          :result="result"
          :error="error"
          :initialCapital="initialCapital"
          :commission="commission"
          @update:initialCapital="initialCapital = $event"
          @update:commission="commission = $event"
          @run="handleRun"
        />
      </div>

      <!-- Right Panel -->
      <div class="right-panel">
        <KLineChart
          :candles="demoCandles"
          :trades="result?.trades || []"
        />
        <EquityChart
          :equityCurve="result?.equity_curve || []"
          :initialCapital="result?.initial_capital || initialCapital"
        />
      </div>
    </main>
  </div>
</template>

<style scoped>
.app-container {
  height: 100vh;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.app-header {
  background: linear-gradient(135deg, var(--bg-secondary), var(--bg-card));
  padding: 12px 24px;
  display: flex;
  align-items: center;
  gap: 16px;
  border-bottom: 1px solid var(--border-color);
  flex-shrink: 0;
}

.app-title {
  font-size: 20px;
  font-weight: 700;
  color: var(--accent-green);
  display: flex;
  align-items: center;
  gap: 8px;
}

.title-icon {
  font-size: 24px;
}

.app-subtitle {
  font-size: 13px;
  color: var(--text-muted);
  margin-left: 4px;
}

.app-main {
  display: flex;
  flex: 1;
  overflow: hidden;
  gap: 0;
}

.left-panel {
  width: 420px;
  min-width: 420px;
  display: flex;
  flex-direction: column;
  border-right: 1px solid var(--border-color);
  overflow-y: auto;
}

.right-panel {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
</style>
