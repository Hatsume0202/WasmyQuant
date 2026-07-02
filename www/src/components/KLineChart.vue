<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue'
import { createChart, type IChartApi, type ISeriesApi, type CandlestickData, type Time } from 'lightweight-charts'
import type { Candlestick, TradeRecord } from '../types'

const props = defineProps<{
  candles: Candlestick[]
  trades: TradeRecord[]
}>()

const chartContainer = ref<HTMLDivElement>()
let chart: IChartApi | null = null
let candlestickSeries: ISeriesApi<'Candlestick'> | null = null
let resizeObserver: ResizeObserver | null = null

function initChart() {
  if (!chartContainer.value || props.candles.length === 0) return

  // Destroy existing chart
  if (chart) {
    chart.remove()
    chart = null
  }

  chart = createChart(chartContainer.value, {
    layout: {
      background: { color: '#1a1a2e' },
      textColor: '#a0a0b0',
    },
    grid: {
      vertLines: { color: 'rgba(42, 42, 74, 0.5)' },
      horzLines: { color: 'rgba(42, 42, 74, 0.5)' },
    },
    crosshair: {
      mode: 0,
    },
    rightPriceScale: {
      borderColor: '#2a2a4a',
    },
    timeScale: {
      borderColor: '#2a2a4a',
      timeVisible: true,
      secondsVisible: false,
    },
  })

  candlestickSeries = chart.addCandlestickSeries({
    upColor: '#00d4aa',
    downColor: '#ff4757',
    borderUpColor: '#00d4aa',
    borderDownColor: '#ff4757',
    wickUpColor: '#00d4aa',
    wickDownColor: '#ff4757',
  })

  updateChartData()

  // Handle resize
  resizeObserver = new ResizeObserver(() => {
    if (chart && chartContainer.value) {
      chart.applyOptions({
        width: chartContainer.value.clientWidth,
        height: chartContainer.value.clientHeight,
      })
    }
  })
  resizeObserver.observe(chartContainer.value)
}

function updateChartData() {
  if (!candlestickSeries) return

  const candleData: CandlestickData[] = props.candles.map((c) => ({
    time: c.time as Time,
    open: c.open,
    high: c.high,
    low: c.low,
    close: c.close,
  }))

  candlestickSeries.setData(candleData)

  // Add trade markers
  if (props.trades.length > 0) {
    const markers: any[] = props.trades.map((trade) => {
      const candle = props.candles.find((c) => c.time === trade.time)
      const position = trade.signal_type === 'Buy' ? 'belowBar' : 'aboveBar'
      const color = trade.signal_type === 'Buy' ? '#00d4aa' : '#ff4757'
      const shape = trade.signal_type === 'Buy' ? 'arrowUp' : 'arrowDown'

      return {
        time: trade.time as Time,
        position,
        color,
        shape,
        text: trade.signal_type === 'Buy' ? '买' : '卖',
        size: 2,
      }
    })

    candlestickSeries.setMarkers(markers)
  }
}

onMounted(() => {
  initChart()
})

onBeforeUnmount(() => {
  if (resizeObserver) {
    resizeObserver.disconnect()
  }
  if (chart) {
    chart.remove()
  }
})

// Watch for data changes
watch(() => props.candles, () => {
  if (chart) {
    updateChartData()
  } else {
    initChart()
  }
}, { deep: true })

watch(() => props.trades, () => {
  updateChartData()
}, { deep: true })
</script>

<template>
  <div class="kline-chart">
    <div class="chart-header">
      <h3>📈 K线图</h3>
      <span class="chart-hint" v-if="trades.length > 0">
        {{ trades.filter(t => t.signal_type === 'Buy').length }} 买 ·
        {{ trades.filter(t => t.signal_type === 'Sell').length }} 卖
      </span>
    </div>
    <div ref="chartContainer" class="chart-body"></div>
  </div>
</template>

<style scoped>
.kline-chart {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.chart-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 16px;
  background: var(--bg-secondary);
  border-bottom: 1px solid var(--border-color);
}

.chart-header h3 {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
}

.chart-hint {
  font-size: 11px;
  color: var(--text-muted);
}

.chart-body {
  flex: 1;
  min-height: 0;
}
</style>
