<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue'
import { createChart, type IChartApi, type ISeriesApi, type LineData, type Time } from 'lightweight-charts'
import type { EquityPoint } from '../types'

const props = defineProps<{
  equityCurve: EquityPoint[]
  initialCapital: number
}>()

const chartContainer = ref<HTMLDivElement>()
let chart: IChartApi | null = null
let equitySeries: ISeriesApi<'Area'> | null = null
let baselineSeries: ISeriesApi<'Line'> | null = null
let resizeObserver: ResizeObserver | null = null

function initChart() {
  if (!chartContainer.value) return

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
    rightPriceScale: {
      borderColor: '#2a2a4a',
    },
    timeScale: {
      borderColor: '#2a2a4a',
      timeVisible: true,
    },
  })

  // Area series for equity curve
  equitySeries = chart.addAreaSeries({
    lineColor: '#4a9eff',
    topColor: 'rgba(74, 158, 255, 0.4)',
    bottomColor: 'rgba(74, 158, 255, 0.02)',
    lineWidth: 2,
  })

  // Baseline at initial capital
  baselineSeries = chart.addLineSeries({
    color: 'rgba(160, 160, 176, 0.4)',
    lineWidth: 1,
    lineStyle: 2, // dashed
    priceLineVisible: false,
    lastValueVisible: false,
  })

  updateChartData()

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
  if (!equitySeries || !baselineSeries) return

  if (props.equityCurve.length > 0) {
    const equityData: LineData[] = props.equityCurve.map((point) => ({
      time: point.time as Time,
      value: point.value,
    }))
    equitySeries.setData(equityData)

    // Set baseline across the same time range
    const baseline: LineData[] = [
      { time: props.equityCurve[0].time as Time, value: props.initialCapital },
      { time: props.equityCurve[props.equityCurve.length - 1].time as Time, value: props.initialCapital },
    ]
    baselineSeries.setData(baseline)
  } else {
    equitySeries.setData([])
    baselineSeries.setData([])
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

watch(() => props.equityCurve, () => {
  updateChartData()
}, { deep: true })
</script>

<template>
  <div class="equity-chart">
    <div class="chart-header">
      <h3>💰 权益曲线</h3>
      <span class="chart-hint" v-if="equityCurve.length > 0">
        基准: ¥{{ initialCapital.toLocaleString('zh-CN') }}
      </span>
    </div>
    <div ref="chartContainer" class="chart-body"></div>
  </div>
</template>

<style scoped>
.equity-chart {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: 0;
  border-top: 1px solid var(--border-color);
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
