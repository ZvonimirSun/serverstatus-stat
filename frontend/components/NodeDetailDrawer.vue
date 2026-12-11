<script setup lang="ts">
import { RefreshCw, X } from 'lucide-vue-next'
import uPlot from 'uplot'
import 'uplot/dist/uPlot.min.css'
import type { HistoryPoint, HistoryResponse, NodeMetaOverride, NodeSnapshot } from '~/types/monitor'
import {
  formatBytes,
  formatKiB,
  formatMiB,
  formatSpeed,
  formatTimeShort,
  getLatencyColor,
} from '~/utils/format'

const props = defineProps<{
  node: NodeSnapshot | null
  override?: NodeMetaOverride
  fetchHistory: (name: string, range: string) => Promise<HistoryResponse>
}>()

const emit = defineEmits<{
  (e: 'close'): void
}>()

const { isDark } = useTheme()
const ranges = ['1h', '6h', '24h', '7d', '30d']
const selectedRange = ref('1h')
const loading = ref(false)
const points = ref<HistoryPoint[]>([])
const hoveredLossTip = ref<string | null>(null)

const cpuChartEl = ref<HTMLDivElement | null>(null)
const netChartEl = ref<HTMLDivElement | null>(null)
const pingChartEl = ref<HTMLDivElement | null>(null)
const lossChartEl = ref<HTMLDivElement | null>(null)

let charts: uPlot[] = []

function destroyCharts() {
  for (const c of charts) c.destroy()
  charts = []
}

const isValidLatency = (ms: number) => Number.isFinite(ms) && ms > 0 && ms < 1000

// Compute period summary stats for CT / CU / CM (avg ms, max ms, avg loss, max loss)
const carrierSummary = computed(() => {
  const pts = points.value
  if (!pts.length) return []
  const calc = (
    label: string,
    color: string,
    getMs: (p: HistoryPoint) => number,
    getLoss: (p: HistoryPoint) => number,
  ) => {
    const validMs = pts.map(getMs).filter(isValidLatency)
    const losses = pts.map(getLoss)
    const avgMs = validMs.length ? validMs.reduce((a, b) => a + b, 0) / validMs.length : 0
    const maxMs = validMs.length ? Math.max(...validMs) : 0
    const avgLoss = losses.reduce((a, b) => a + b, 0) / losses.length
    const maxLoss = Math.max(...losses)
    return {
      label,
      color,
      avgMs: Math.round(avgMs),
      maxMs: Math.round(maxMs),
      avgLoss: avgLoss.toFixed(1),
      maxLoss: maxLoss.toFixed(1),
      getMs,
      getLoss,
    }
  }

  return [
    calc('电信', '#7cff4d', (p) => p.ct_ms, (p) => p.ct_loss),
    calc('联通', '#facc15', (p) => p.cu_ms, (p) => p.cu_loss),
    calc('移动', '#38bdf8', (p) => p.cm_ms, (p) => p.cm_loss),
  ]
})

// Downsample points to at most 60 cells for the loss heat strip above Ping chart
const lossStripPoints = computed(() => {
  const pts = points.value
  if (pts.length <= 60) return pts
  const step = pts.length / 60
  const out: HistoryPoint[] = []
  for (let i = 0; i < 60; i++) {
    out.push(pts[Math.floor(i * step)])
  }
  return out
})

function renderCharts() {
  destroyCharts()
  if (points.value.length < 2) return

  const ts = points.value.map((p) => p.ts)
  const baseWidth = Math.max(280, (cpuChartEl.value?.clientWidth || 540) - 4)
  const dark = isDark.value
  const axisStroke = dark ? '#64748b' : '#475569'
  const gridStroke = dark ? 'rgba(255,255,255,0.05)' : 'rgba(15,23,42,0.07)'
  const tickStroke = dark ? 'rgba(255,255,255,0.08)' : 'rgba(15,23,42,0.1)'
  const primaryGreen = dark ? '#7cff4d' : '#2f9e14'

  const commonAxes: uPlot.Axis[] = [
    {
      stroke: axisStroke,
      grid: { stroke: gridStroke },
      ticks: { stroke: tickStroke },
    },
    {
      stroke: axisStroke,
      grid: { stroke: gridStroke },
      ticks: { stroke: tickStroke },
    },
  ]

  if (cpuChartEl.value) {
    const cpuData = points.value.map((p) => p.cpu)
    const memData = points.value.map((p) =>
      p.mem_total > 0 ? Math.round((p.mem_used / p.mem_total) * 1000) / 10 : 0,
    )
    charts.push(
      new uPlot(
        {
          width: baseWidth,
          height: 160,
          scales: { x: { time: true }, y: { range: [0, 100] } },
          axes: commonAxes,
          series: [
            {},
            { label: 'CPU %', stroke: '#7cff4d', width: 2, fill: 'rgba(124,255,77,0.08)' },
            { label: '内存 %', stroke: '#38bdf8', width: 2, fill: 'rgba(56,189,248,0.06)' },
          ],
        },
        [ts, cpuData, memData],
        cpuChartEl.value,
      ),
    )
  }

  if (netChartEl.value) {
    const txKb = points.value.map((p) => Math.round((p.tx / 1024) * 10) / 10)
    const rxKb = points.value.map((p) => Math.round((p.rx / 1024) * 10) / 10)
    charts.push(
      new uPlot(
        {
          width: baseWidth,
          height: 160,
          scales: { x: { time: true } },
          axes: commonAxes,
          series: [
            {},
            { label: '上行 KB/s', stroke: '#7cff4d', width: 2 },
            { label: '下行 KB/s', stroke: '#34d399', width: 2 },
          ],
        },
        [ts, txKb, rxKb],
        netChartEl.value,
      ),
    )
  }

  if (pingChartEl.value) {
    const ct = points.value.map((p) => (isValidLatency(p.ct_ms) ? p.ct_ms : null))
    const cu = points.value.map((p) => (isValidLatency(p.cu_ms) ? p.cu_ms : null))
    const cm = points.value.map((p) => (isValidLatency(p.cm_ms) ? p.cm_ms : null))
    charts.push(
      new uPlot(
        {
          width: baseWidth,
          height: 170,
          scales: { x: { time: true } },
          axes: commonAxes,
          series: [
            {},
            { label: '电信 ms', stroke: primaryGreen, width: 1.8, spanGaps: true },
            { label: '联通 ms', stroke: '#facc15', width: 1.8, spanGaps: true },
            { label: '移动 ms', stroke: '#38bdf8', width: 1.8, spanGaps: true },
          ],
        },
        [ts, ct, cu, cm],
        pingChartEl.value,
      ),
    )
  }

  if (lossChartEl.value) {
    const ctLoss = points.value.map((p) => p.ct_loss)
    const cuLoss = points.value.map((p) => p.cu_loss)
    const cmLoss = points.value.map((p) => p.cm_loss)
    const maxL = Math.max(10, ...ctLoss, ...cuLoss, ...cmLoss)
    charts.push(
      new uPlot(
        {
          width: baseWidth,
          height: 160,
          scales: { x: { time: true }, y: { range: [0, Math.min(100, Math.ceil(maxL / 10) * 10)] } },
          axes: commonAxes,
          series: [
            {},
            { label: '电信丢包 %', stroke: '#7cff4d', width: 1.8, fill: 'rgba(124,255,77,0.08)' },
            { label: '联通丢包 %', stroke: '#facc15', width: 1.8, fill: 'rgba(250,204,21,0.08)' },
            { label: '移动丢包 %', stroke: '#f87171', width: 1.8, fill: 'rgba(248,113,113,0.08)' },
          ],
        },
        [ts, ctLoss, cuLoss, cmLoss],
        lossChartEl.value,
      ),
    )
  }
}

async function loadHistory() {
  if (!props.node) return
  loading.value = true
  try {
    const res = await props.fetchHistory(props.node.name, selectedRange.value)
    points.value = res.points || []
  } catch {
    points.value = []
  } finally {
    loading.value = false
  }
  await nextTick()
  if (points.value.length >= 2) {
    renderCharts()
  } else {
    destroyCharts()
  }
}

watch(
  () => [props.node?.name, selectedRange.value],
  () => {
    if (props.node) loadHistory()
    else destroyCharts()
  },
  { immediate: true },
)

watch(isDark, () => {
  if (props.node && points.value.length >= 2) {
    renderCharts()
  }
})

onBeforeUnmount(destroyCharts)
</script>

<template>
  <Teleport to="body">
    <div
      v-if="node"
      class="fixed inset-0 z-50 flex justify-end bg-black/70 backdrop-blur-sm"
      @click.self="emit('close')"
    >
      <div
        class="flex h-full w-full max-w-2xl flex-col overflow-y-auto border-l border-white/10 p-5 shadow-2xl"
        style="background-color: var(--bg-drawer)"
      >
        <!-- Header -->
        <div class="flex items-start justify-between gap-3 border-b border-white/8 pb-4">
          <div>
            <div class="flex items-center gap-2">
              <CountryFlag :code="node.location" :size="20" />
              <h2 class="text-lg font-semibold text-white">{{ node.alias || node.name }}</h2>
              <span
                class="rounded-full px-2 py-0.5 text-[10px] font-medium"
                :class="
                  node.online
                    ? 'bg-[#7cff4d]/15 text-[#7cff4d]'
                    : 'bg-red-500/15 text-red-400'
                "
              >
                {{ node.online ? '在线' : '离线' }}
              </span>
            </div>
            <p class="mt-1 font-mono text-xs text-slate-400">
              ID: {{ node.name }} · {{ override?.city || node.location.toUpperCase() }} ·
              {{ node.type.toUpperCase() }} · 在线 {{ node.uptime }}
            </p>
          </div>
          <button
            type="button"
            class="cursor-pointer rounded-lg border border-white/10 bg-white/5 p-1.5 text-slate-400 hover:text-white"
            @click="emit('close')"
          >
            <X class="h-4 w-4" />
          </button>
        </div>

        <!-- Quick Stats Summary -->
        <div class="mt-4 grid grid-cols-2 gap-2.5 sm:grid-cols-4">
          <div class="rounded-xl border border-white/6 bg-white/[0.02] p-3">
            <div class="text-[10px] text-slate-500">CPU / 负载</div>
            <div class="mt-1 font-mono text-sm font-semibold text-white">
              {{ node.cpu.toFixed(1) }}% · {{ node.load_1.toFixed(2) }}
            </div>
          </div>
          <div class="rounded-xl border border-white/6 bg-white/[0.02] p-3">
            <div class="text-[10px] text-slate-500">内存</div>
            <div class="mt-1 font-mono text-xs font-semibold text-white">
              {{ formatKiB(node.memory_used) }} / {{ formatKiB(node.memory_total) }}
            </div>
          </div>
          <div class="rounded-xl border border-white/6 bg-white/[0.02] p-3">
            <div class="text-[10px] text-slate-500">磁盘</div>
            <div class="mt-1 font-mono text-xs font-semibold text-white">
              {{ formatMiB(node.hdd_used) }} / {{ formatMiB(node.hdd_total) }}
            </div>
          </div>
          <div class="rounded-xl border border-white/6 bg-white/[0.02] p-3">
            <div class="text-[10px] text-slate-500">实时速率</div>
            <div class="mt-1 font-mono text-xs font-semibold text-[#7cff4d]">
              ↑ {{ formatSpeed(node.network_tx) }} / ↓ {{ formatSpeed(node.network_rx) }}
            </div>
          </div>
        </div>

        <!-- Time Range Tabs -->
        <div class="mt-5 flex flex-wrap items-center justify-between gap-2">
          <div class="flex items-center gap-2">
            <span class="text-xs font-medium text-slate-300">历史时序曲线</span>
            <span v-if="points.length" class="font-mono text-[10px] text-slate-500">
              ({{ points.length }} 采样点)
            </span>
          </div>
          <div class="flex items-center gap-1.5">
            <button
              v-for="r in ranges"
              :key="r"
              type="button"
              class="cursor-pointer rounded-md border px-2.5 py-1 font-mono text-xs transition"
              :class="
                selectedRange === r
                  ? 'border-[#7cff4d]/50 bg-[#7cff4d]/15 text-[#7cff4d]'
                  : 'border-white/8 bg-white/[0.03] text-slate-400 hover:text-white'
              "
              @click="selectedRange = r"
            >
              {{ r }}
            </button>
            <button
              type="button"
              class="cursor-pointer rounded-md border border-white/8 bg-white/[0.03] p-1.5 text-slate-400 hover:text-white"
              title="刷新历史数据"
              @click="loadHistory"
            >
              <RefreshCw class="h-3.5 w-3.5" :class="{ 'animate-spin': loading }" />
            </button>
          </div>
        </div>

        <!-- Period 3-Carrier Summary Cards -->
        <div v-if="carrierSummary.length" class="mt-3 grid grid-cols-3 gap-2">
          <div
            v-for="c in carrierSummary"
            :key="c.label"
            class="rounded-xl border border-white/6 bg-white/[0.02] px-3 py-2"
          >
            <div class="flex items-center justify-between text-[11px]">
              <span class="font-medium text-slate-300">{{ c.label }}</span>
              <span class="font-mono text-[10px]" :style="{ color: c.color }">
                均 {{ c.avgMs }}ms / 峰 {{ c.maxMs }}ms
              </span>
            </div>
            <div class="mt-1 flex items-center justify-between font-mono text-[10px] text-slate-400">
              <span>均丢包 {{ c.avgLoss }}%</span>
              <span :class="Number(c.maxLoss) >= 10 ? 'text-red-400' : 'text-slate-400'">
                峰 {{ c.maxLoss }}%
              </span>
            </div>
          </div>
        </div>

        <!-- Charts -->
        <div v-if="loading" class="py-12 text-center text-xs text-slate-500">正在加载历史数据...</div>
        <div
          v-else-if="points.length < 2"
          class="mt-4 rounded-xl border border-white/8 bg-white/[0.02] p-6 text-center text-xs text-slate-400"
        >
          当前时间段采样点较少（{{ points.length }} 条），请等待后端继续采集后点击右上角刷新查看曲线。
        </div>
        <div v-else class="mt-4 space-y-4">
          <!-- 1. Ping Latency + CFSM-style Loss Heat Strip -->
          <div class="rounded-xl border border-white/8 bg-black/35 p-3">
            <div class="mb-2 flex items-center justify-between">
              <span class="text-xs font-medium text-slate-300">三网延迟趋势 (ms) & 丢包色带</span>
              <span class="font-mono text-[10px] text-slate-400">
                {{ hoveredLossTip || '悬停色带查看时间点丢包' }}
              </span>
            </div>
            <!-- PingLossStrip (CFSM-SAO style) -->
            <div class="mb-2.5 space-y-1 rounded-lg bg-black/40 p-2" @mouseleave="hoveredLossTip = null">
              <div
                v-for="c in carrierSummary"
                :key="c.label"
                class="flex items-center gap-2"
              >
                <span class="w-8 shrink-0 text-[10px] text-slate-400">{{ c.label }}</span>
                <div class="flex flex-1 gap-[1px]">
                  <div
                    v-for="(pt, idx) in lossStripPoints"
                    :key="idx"
                    class="h-2 flex-1 rounded-[1px]"
                    :style="{
                      backgroundColor: getLatencyColor(c.getMs(pt), c.getLoss(pt)),
                    }"
                    @mouseenter="
                      hoveredLossTip = `${c.label} ${formatTimeShort(pt.ts)} · ${Math.round(c.getMs(pt))}ms · 丢包 ${c.getLoss(pt).toFixed(1)}%`
                    "
                  />
                </div>
              </div>
            </div>
            <div ref="pingChartEl" class="w-full" />
          </div>

          <!-- 2. Dedicated Packet Loss History Chart -->
          <div class="rounded-xl border border-white/8 bg-black/35 p-3">
            <div class="mb-2 text-xs font-medium text-slate-300">三网丢包率历史波动 (%)</div>
            <div ref="lossChartEl" class="w-full" />
          </div>

          <!-- 3. CPU & Memory -->
          <div class="rounded-xl border border-white/8 bg-black/35 p-3">
            <div class="mb-2 text-xs font-medium text-slate-300">CPU & 内存使用率 (%)</div>
            <div ref="cpuChartEl" class="w-full" />
          </div>

          <!-- 4. Network Throughput -->
          <div class="rounded-xl border border-white/8 bg-black/35 p-3">
            <div class="mb-2 text-xs font-medium text-slate-300">实时网络吞吐 (KB/s)</div>
            <div ref="netChartEl" class="w-full" />
          </div>
        </div>

        <!-- Cumulative Traffic Footer -->
        <div
          class="mt-5 flex flex-wrap justify-between gap-2 border-t border-white/8 pt-3 font-mono text-[11px] text-slate-500"
        >
          <span>累计入站: {{ formatBytes(node.network_in) }}</span>
          <span>累计出站: {{ formatBytes(node.network_out) }}</span>
          <span>TCP: {{ node.tcp_count }} · UDP: {{ node.udp_count }}</span>
        </div>
      </div>
    </div>
  </Teleport>
</template>
