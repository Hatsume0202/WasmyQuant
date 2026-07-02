<script setup lang="ts">
import { computed } from 'vue'
import type { BacktestResult } from '../types'

const props = defineProps<{
  isRunning: boolean
  result: BacktestResult | null
  error: string | null
  initialCapital: number
  commission: number
}>()

const emit = defineEmits<{
  run: []
  'update:initialCapital': [value: number]
  'update:commission': [value: number]
}>()

function formatPercent(value: number): string {
  return (value * 100).toFixed(2) + '%'
}

function formatMoney(value: number): string {
  return value.toLocaleString('zh-CN', {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })
}

function percentClass(value: number): string {
  if (value > 0) return 'positive'
  if (value < 0) return 'negative'
  return ''
}
</script>

<template>
  <div class="backtest-panel">
    <div class="panel-header">
      <h3 class="panel-title">⚙️ 回测控制</h3>
    </div>

    <!-- Controls -->
    <div class="controls">
      <div class="control-row">
        <div class="control-group">
          <label for="initialCapital">初始资金</label>
          <input
            id="initialCapital"
            type="number"
            :value="initialCapital"
            @input="emit('update:initialCapital', Number(($event.target as HTMLInputElement).value))"
            min="1000"
            step="10000"
          />
        </div>
        <div class="control-group">
          <label for="commission">手续费率</label>
          <input
            id="commission"
            type="number"
            :value="commission"
            @input="emit('update:commission', Number(($event.target as HTMLInputElement).value))"
            min="0"
            max="0.1"
            step="0.001"
          />
          <span class="input-hint">{{ (commission * 100).toFixed(1) }}%</span>
        </div>
      </div>

      <button
        class="run-btn"
        :disabled="isRunning"
        @click="emit('run')"
      >
        <span v-if="isRunning" class="spinner"></span>
        {{ isRunning ? '回测运行中...' : '🚀 运行回测' }}
      </button>
    </div>

    <!-- Error -->
    <div v-if="error" class="error-box">
      <span class="error-icon">⚠️</span>
      <span>{{ error }}</span>
    </div>

    <!-- Results -->
    <div v-if="result" class="results">
      <div class="results-header">
        <h4>📊 回测结果</h4>
      </div>

      <div class="metrics-grid">
        <div class="metric-card">
          <span class="metric-label">总收益率</span>
          <span class="metric-value" :class="percentClass(result.total_return)">
            {{ formatPercent(result.total_return) }}
          </span>
        </div>
        <div class="metric-card">
          <span class="metric-label">年化收益率</span>
          <span class="metric-value" :class="percentClass(result.annual_return)">
            {{ formatPercent(result.annual_return) }}
          </span>
        </div>
        <div class="metric-card">
          <span class="metric-label">夏普比率</span>
          <span class="metric-value" :class="result.sharpe_ratio > 0 ? 'positive' : 'negative'">
            {{ result.sharpe_ratio.toFixed(2) }}
          </span>
        </div>
        <div class="metric-card">
          <span class="metric-label">最大回撤</span>
          <span class="metric-value negative">
            {{ formatPercent(result.max_drawdown) }}
          </span>
        </div>
        <div class="metric-card">
          <span class="metric-label">胜率</span>
          <span class="metric-value" :class="result.win_rate > 0.5 ? 'positive' : ''">
            {{ formatPercent(result.win_rate) }}
          </span>
        </div>
        <div class="metric-card">
          <span class="metric-label">交易次数</span>
          <span class="metric-value">
            {{ result.total_trades }}
          </span>
        </div>
      </div>

      <div class="capital-summary">
        <div class="capital-row">
          <span>初始资金</span>
          <span class="money">¥{{ formatMoney(result.initial_capital) }}</span>
        </div>
        <div class="capital-row">
          <span>最终权益</span>
          <span class="money" :class="percentClass(result.total_return)">
            ¥{{ formatMoney(result.final_equity) }}
          </span>
        </div>
      </div>
    </div>

    <!-- Empty state -->
    <div v-if="!result && !error && !isRunning" class="empty-state">
      <p>点击"运行回测"开始策略回测</p>
    </div>
  </div>
</template>

<style scoped>
.backtest-panel {
  display: flex;
  flex-direction: column;
}

.panel-header {
  padding: 10px 16px;
  background: var(--bg-secondary);
  border-bottom: 1px solid var(--border-color);
}

.panel-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
}

.controls {
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.control-row {
  display: flex;
  gap: 12px;
}

.control-group {
  flex: 1;
  position: relative;
}

.control-group input {
  width: 100%;
}

.input-hint {
  position: absolute;
  right: 10px;
  top: 30px;
  font-size: 11px;
  color: var(--text-muted);
}

.run-btn {
  background: linear-gradient(135deg, var(--accent-green), #00b894);
  color: white;
  padding: 12px;
  font-size: 15px;
  font-weight: 600;
  border-radius: 8px;
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
}

.run-btn:hover:not(:disabled) {
  box-shadow: 0 4px 12px rgba(0, 212, 170, 0.3);
}

.spinner {
  width: 16px;
  height: 16px;
  border: 2px solid rgba(255, 255, 255, 0.3);
  border-top-color: white;
  border-radius: 50%;
  animation: spin 0.6s linear infinite;
}

@keyframes spin {
  to { transform: rotate(360deg); }
}

.error-box {
  margin: 0 16px;
  padding: 10px 14px;
  background: rgba(255, 71, 87, 0.1);
  border: 1px solid rgba(255, 71, 87, 0.3);
  border-radius: 6px;
  color: var(--accent-red);
  font-size: 13px;
  display: flex;
  align-items: center;
  gap: 8px;
}

.error-icon {
  font-size: 16px;
}

.results {
  padding: 0 16px 16px;
}

.results-header {
  padding: 12px 0 8px;
}

.results-header h4 {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
}

.metrics-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

.metric-card {
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.metric-label {
  font-size: 11px;
  color: var(--text-muted);
  text-transform: uppercase;
}

.metric-value {
  font-size: 16px;
  font-weight: 700;
  font-family: 'Fira Code', 'JetBrains Mono', monospace;
}

.metric-value.positive {
  color: var(--accent-green);
}

.metric-value.negative {
  color: var(--accent-red);
}

.capital-summary {
  margin-top: 12px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 12px;
}

.capital-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 4px 0;
  font-size: 13px;
}

.capital-row:first-child {
  border-bottom: 1px solid var(--border-color);
  padding-bottom: 8px;
  margin-bottom: 4px;
}

.money {
  font-family: 'Fira Code', 'JetBrains Mono', monospace;
  font-weight: 600;
}

.empty-state {
  padding: 32px 16px;
  text-align: center;
  color: var(--text-muted);
  font-size: 13px;
}
</style>
