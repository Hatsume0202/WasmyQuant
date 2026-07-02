<script setup lang="ts">
import { ref, onMounted, watch, onBeforeUnmount } from 'vue'
import { EditorView, keymap, lineNumbers, highlightActiveLine } from '@codemirror/view'
import { EditorState } from '@codemirror/state'
import { javascript } from '@codemirror/lang-javascript'
import { oneDark } from '@codemirror/theme-one-dark'
import { defaultKeymap, history, historyKeymap } from '@codemirror/commands'
import { bracketMatching, syntaxHighlighting, defaultHighlightStyle } from '@codemirror/language'

const props = defineProps<{
  modelValue: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

const editorContainer = ref<HTMLDivElement>()
let editorView: EditorView | null = null

const DEFAULT_TEMPLATE = `// 双均线交叉策略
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
}`

function createEditor() {
  if (!editorContainer.value) return

  const updateListener = EditorView.updateListener.of((update) => {
    if (update.docChanged) {
      const value = update.state.doc.toString()
      emit('update:modelValue', value)
    }
  })

  const state = EditorState.create({
    doc: props.modelValue,
    extensions: [
      lineNumbers(),
      highlightActiveLine(),
      history(),
      bracketMatching(),
      syntaxHighlighting(defaultHighlightStyle),
      keymap.of([...defaultKeymap, ...historyKeymap]),
      javascript(),
      oneDark,
      updateListener,
      EditorView.theme({
        '&': {
          height: '100%',
          fontSize: '13px',
        },
        '.cm-scroller': {
          fontFamily: "'Fira Code', 'JetBrains Mono', 'Cascadia Code', 'Consolas', monospace",
        },
      }),
    ],
  })

  editorView = new EditorView({
    state,
    parent: editorContainer.value,
  })
}

function resetToDefault() {
  if (editorView) {
    editorView.dispatch({
      changes: {
        from: 0,
        to: editorView.state.doc.length,
        insert: DEFAULT_TEMPLATE,
      },
    })
  }
}

// Watch for external modelValue changes
watch(() => props.modelValue, (newValue) => {
  if (editorView && newValue !== editorView.state.doc.toString()) {
    editorView.dispatch({
      changes: {
        from: 0,
        to: editorView.state.doc.length,
        insert: newValue,
      },
    })
  }
})

onMounted(() => {
  createEditor()
})

onBeforeUnmount(() => {
  editorView?.destroy()
})
</script>

<template>
  <div class="strategy-editor">
    <div class="editor-header">
      <h3 class="editor-title">📝 策略编辑器</h3>
      <button class="reset-btn" @click="resetToDefault" title="恢复默认模板">↺ 默认模板</button>
    </div>
    <div class="editor-body">
      <div ref="editorContainer" class="codemirror-container"></div>
    </div>
  </div>
</template>

<style scoped>
.strategy-editor {
  display: flex;
  flex-direction: column;
  border-bottom: 1px solid var(--border-color);
}

.editor-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 10px 16px;
  background: var(--bg-secondary);
  border-bottom: 1px solid var(--border-color);
}

.editor-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
}

.reset-btn {
  background: transparent;
  color: var(--accent-blue);
  border: 1px solid var(--accent-blue);
  padding: 4px 12px;
  font-size: 12px;
  border-radius: 4px;
}

.reset-btn:hover {
  background: var(--accent-blue);
  color: white;
}

.editor-body {
  height: 300px;
  overflow: hidden;
}

.codemirror-container {
  height: 100%;
}
</style>
