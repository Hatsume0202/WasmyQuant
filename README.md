# 📈 WasmyQuant

**WebAssembly 驱动的量化策略回测平台**

WasmyQuant 是一个基于 Rust + WebAssembly 的高性能量化回测工具，配以现代化的 Vue 3 前端界面。策略逻辑使用 JavaScript 编写，在 Web Worker 中通过 WASM 引擎执行，兼顾开发效率与运行性能。

## 🚀 技术栈

| 层级 | 技术 | 说明 |
|------|------|------|
| 回测引擎 | Rust + wasm-bindgen | 高性能回测核心，编译为 WebAssembly |
| 前端框架 | Vue 3 + TypeScript | 响应式 UI，组件化架构 |
| 构建工具 | Vite 5 | 极速开发体验 |
| K线图表 | Lightweight Charts | 专业金融图表库 |
| 代码编辑器 | CodeMirror 6 | 策略代码编辑，语法高亮 |
| 降级方案 | TypeScript 回退引擎 | WASM 不可用时自动切换纯 JS 引擎 |

## ✨ 功能特性

- **WebAssembly 回测引擎**：Rust 编写的高性能回测核心，在浏览器中以接近原生速度运行
- **JavaScript 策略编写**：使用熟悉的 JavaScript 语法编写交易策略，无需学习 Rust
- **双均线交叉策略模板**：内置经典双均线策略作为起点
- **完整绩效指标**：总收益率、年化收益率、夏普比率、最大回撤、胜率等
- **交互式 K 线图**：基于 Lightweight Charts 的专业 K 线图，标注买卖信号点
- **权益曲线可视化**：直观展示策略资金曲线与基准线对比
- **深色主题 UI**：专为长时间量化研究设计的护眼深色界面
- **纯 JS 降级方案**：WASM 模块不可用时，自动切换到完整的 TypeScript 回测引擎

## 📁 项目结构

```
WasmyQuant/
├── crates/backtest/             # Rust 回测核心
│   ├── Cargo.toml               # Rust 项目配置
│   └── src/
│       ├── lib.rs               # WASM 入口，导出 run_backtest 函数
│       ├── types.rs             # 数据结构定义 (K线、交易记录、回测结果等)
│       ├── engine.rs            # 回测引擎 (逐K线迭代、信号执行、资金管理)
│       ├── strategy.rs          # 策略 trait 与 JS 回调桥接
│       └── metrics.rs           # 绩效指标计算 (夏普比率、最大回撤等)
├── www/                         # Vue 3 前端
│   ├── package.json             # 前端依赖
│   ├── vite.config.ts           # Vite 构建配置
│   ├── tsconfig.json            # TypeScript 配置
│   ├── index.html               # 入口 HTML
│   └── src/
│       ├── main.ts              # Vue 应用入口
│       ├── App.vue              # 根组件 (布局与数据流)
│       ├── style.css            # 全局样式 (深色主题)
│       ├── components/
│       │   ├── StrategyEditor.vue   # 策略代码编辑器 (CodeMirror 6)
│       │   ├── BacktestPanel.vue    # 回测控制面板与结果展示
│       │   ├── KLineChart.vue       # K线图 (Lightweight Charts)
│       │   └── EquityChart.vue      # 权益曲线图
│       ├── composables/
│       │   └── useBacktest.ts       # 回测逻辑封装
│       ├── types/
│       │   └── index.ts             # TypeScript 类型定义
│       └── utils/
│           └── wasmLoader.ts        # WASM 加载器 + JS 降级引擎
└── README.md                    # 项目文档
```

## 🔧 构建步骤

### 前置要求

- **Node.js** >= 18
- **npm** >= 9
- **Rust** (可选，仅构建 WASM 时需要)
- **wasm-pack** (可选，仅构建 WASM 时需要)

### 1. 安装前端依赖

```bash
cd www
npm install
```

### 2. 启动开发服务器

```bash
npm run dev
```

开发服务器默认运行在 `http://localhost:5173`。此时使用纯 JavaScript 回退引擎，所有功能正常可用。

### 3. 构建 WASM 模块（可选）

如需使用 Rust WASM 引擎获得更高性能：

```bash
# 安装 wasm-pack（如果尚未安装）
cargo install wasm-pack

# 构建 WASM
cd crates/backtest
wasm-pack build --target web --out-dir ../../www/public/wasm

# 返回前端目录
cd ../../www
npm run dev
```

### 4. 构建生产版本

```bash
cd www
npm run build
```

构建产物输出到 `www/dist/` 目录。

## 📝 策略编写指南

策略代码使用 JavaScript 编写，需要定义一个 `onCandle` 函数：

```javascript
// 策略状态变量（在函数外部定义，会跨 K 线保持）
let priceHistory = [];
let shortPeriod = 5;
let longPeriod = 20;

function onCandle(candle, account) {
    // candle: { time, open, high, low, close, volume }
    // account: { position, cash, equity }
    
    // 策略逻辑...
    
    // 返回值:
    //   'buy'  - 全仓买入
    //   'sell' - 全部卖出
    //   'hold' - 不操作（或返回其他任何值）
    
    return 'hold';
}
```

### 示例策略

**双均线交叉策略 (默认模板):**

```javascript
let shortPeriod = 5;
let longPeriod = 20;
let priceHistory = [];

function onCandle(candle, account) {
    priceHistory.push(candle.close);
    if (priceHistory.length > longPeriod) priceHistory.shift();
    if (priceHistory.length < longPeriod) return 'hold';
    
    let shortSma = priceHistory.slice(-shortPeriod).reduce((a,b)=>a+b,0) / shortPeriod;
    let longSma = priceHistory.slice(-longPeriod).reduce((a,b)=>a+b,0) / longPeriod;
    
    if (shortSma > longSma && account.position === 0) return 'buy';
    if (shortSma < longSma && account.position > 0) return 'sell';
    return 'hold';
}
```

**布林带策略:**

```javascript
let period = 20;
let multiplier = 2;
let priceHistory = [];

function onCandle(candle, account) {
    priceHistory.push(candle.close);
    if (priceHistory.length > period) priceHistory.shift();
    if (priceHistory.length < period) return 'hold';
    
    let mean = priceHistory.reduce((a,b)=>a+b,0) / period;
    let variance = priceHistory.reduce((s,p) => s + (p-mean)*(p-mean), 0) / period;
    let std = Math.sqrt(variance);
    
    let upperBand = mean + multiplier * std;
    let lowerBand = mean - multiplier * std;
    
    if (candle.close < lowerBand && account.position === 0) return 'buy';
    if (candle.close > upperBand && account.position > 0) return 'sell';
    return 'hold';
}
```

## 🚢 GitHub Pages 部署

项目使用相对路径 (`base: './'`)，可直接部署到 GitHub Pages：

```bash
cd www
npm install
npm run build

# 使用 gh-pages 部署 dist 目录
npx gh-pages -d dist
```

或通过 GitHub Actions 自动部署：

```yaml
name: Deploy to GitHub Pages
on:
  push:
    branches: [main]
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with:
          node-version: 20
      - run: cd www && npm ci && npm run build
      - uses: peaceiris/actions-gh-pages@v3
        with:
          github_token: ${{ secrets.GITHUB_TOKEN }}
          publish_dir: ./www/dist
```

## 🎯 绩效指标说明

| 指标 | 说明 | 计算方式 |
|------|------|----------|
| 总收益率 | 策略整体收益百分比 | (最终权益 - 初始资金) / 初始资金 |
| 年化收益率 | 折算为年化的收益率 | (1 + 总收益)^(365/交易天数) - 1 |
| 夏普比率 | 风险调整后收益 | 日收益率均值 / 日收益率标准差 × √252 |
| 最大回撤 | 最大峰值到谷底的跌幅 | max((峰值 - 谷底) / 峰值) |
| 胜率 | 盈利交易占比 | 盈利交易数 / 总交易对数 |

## ⚠️ 注意事项

- 回测基于历史数据，不代表未来表现
- 当前版本仅支持全仓买卖，不考虑部分仓位
- 手续费在每次交易时扣除
- 回测结束时自动平仓
- 演示数据为随机生成的模拟数据，仅供功能展示

## 📄 许可证

MIT License
