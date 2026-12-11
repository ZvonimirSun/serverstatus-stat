<script setup lang="ts">
import {
  ArrowDown,
  ArrowUp,
  CalendarClock,
  Cpu,
  Gauge,
  HardDrive,
  LineChart,
  MemoryStick,
  RefreshCw,
} from 'lucide-vue-next'
import type { NodeMetaOverride, NodeSnapshot, PingBucket } from '~/types/monitor'
import {
  daysUntil,
  formatBytes,
  formatKiB,
  formatMiB,
  formatSpeed,
  formatTimeShort,
  getLatencyColor,
  getPercentTone,
} from '~/utils/format'

const props = defineProps<{
  node: NodeSnapshot
  override?: NodeMetaOverride
  highlighted?: boolean
  compact?: boolean
}>()

const emit = defineEmits<{
  (e: 'open-detail', node: NodeSnapshot): void
}>()

const memPct = computed(() =>
  props.node.memory_total > 0 ? (props.node.memory_used / props.node.memory_total) * 100 : 0,
)
const hddPct = computed(() =>
  props.node.hdd_total > 0 ? (props.node.hdd_used / props.node.hdd_total) * 100 : 0,
)

const monthlyOut = computed(() =>
  Math.max(0, props.node.network_out - (props.node.last_network_out || 0)),
)
const monthlyIn = computed(() =>
  Math.max(0, props.node.network_in - (props.node.last_network_in || 0)),
)

const trafficLimitBytes = computed(() =>
  props.override?.trafficLimitGb ? props.override.trafficLimitGb * 1024 * 1024 * 1024 : 0,
)
const trafficUsedBytes = computed(() => monthlyIn.value + monthlyOut.value)
const trafficRemainPct = computed(() => {
  if (!trafficLimitBytes.value) return 0
  return Math.max(0, Math.min(100, (trafficUsedBytes.value / trafficLimitBytes.value) * 100))
})

const expireDays = computed(() => daysUntil(props.override?.expireAt))
const groupName = computed(() => props.override?.group || props.node.gid || 'Default')

function segActiveCount(pct: number, total = 10): number {
  return Math.max(0, Math.min(total, Math.round((pct / 100) * total)))
}

const SLOT_COUNT = 22
const paddedBuckets = computed<(PingBucket | null)[]>(() => {
  const list = props.node.ping_buckets || []
  const slice = list.slice(-SLOT_COUNT)
  const pad = Math.max(0, SLOT_COUNT - slice.length)
  return [...Array(pad).fill(null), ...slice]
})

const carriers = computed(() => [
  {
    key: 'ct',
    label: '电信',
    ms: props.node.ct_ms,
    loss: props.node.ct_loss,
    getMs: (b: PingBucket) => b.ct_ms,
    getLoss: (b: PingBucket) => b.ct_loss,
  },
  {
    key: 'cu',
    label: '联通',
    ms: props.node.cu_ms,
    loss: props.node.cu_loss,
    getMs: (b: PingBucket) => b.cu_ms,
    getLoss: (b: PingBucket) => b.cu_loss,
  },
  {
    key: 'cm',
    label: '移动',
    ms: props.node.cm_ms,
    loss: props.node.cm_loss,
    getMs: (b: PingBucket) => b.cm_ms,
    getLoss: (b: PingBucket) => b.cm_loss,
  },
])

const hoveredTip = ref<string | null>(null)
</script>

<template>
  <article
    :id="`node-card-${node.name}`"
    class="sao-card group relative flex cursor-pointer flex-col justify-between rounded-2xl p-4"
    :class="{ 'sao-card-active': highlighted, 'opacity-65': !node.online }"
    @click="emit('open-detail', node)"
  >
    <!-- Header -->
    <div>
      <div class="flex items-start justify-between gap-2">
        <div class="min-w-0">
          <div class="flex items-center gap-2">
            <CountryFlag :code="node.location" :size="18" />
            <h3 class="truncate text-sm font-semibold text-white">
              {{ node.alias || node.name }}
            </h3>
            <span
              class="h-2 w-2 shrink-0 rounded-full"
              :class="node.online ? 'bg-[#7cff4d] glow-dot' : 'bg-red-500'"
            />
          </div>

          <!-- Badges -->
          <div class="mt-2 flex flex-wrap items-center gap-1.5">
            <span
              class="rounded bg-white/8 px-1.5 py-0.5 text-[10px] font-medium text-slate-300"
            >
              {{ groupName }}
            </span>
            <span
              v-if="node.online4"
              class="rounded bg-[#7cff4d]/15 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-[#7cff4d]"
            >
              V4
            </span>
            <span
              v-if="node.online6"
              class="rounded bg-emerald-400/15 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-emerald-300"
            >
              V6
            </span>
            <span
              v-if="node.os"
              class="rounded bg-white/5 px-1.5 py-0.5 font-mono text-[10px] text-slate-400 uppercase"
            >
              {{ node.os }}
            </span>
          </div>
        </div>

        <button
          type="button"
          class="rounded-lg border border-white/8 bg-white/[0.03] p-1.5 text-slate-400 transition group-hover:border-[#7cff4d]/40 group-hover:text-[#7cff4d]"
          title="查看历史曲线"
        >
          <LineChart class="h-3.5 w-3.5" />
        </button>
      </div>

      <!-- Resource 2x2 Grid (Fixed 3-row alignment across all 4 cells) -->
      <div class="mt-3.5 grid grid-cols-2 gap-x-3.5 gap-y-3 border-t border-white/6 pt-3">
        <!-- CPU -->
        <div class="flex flex-col justify-between">
          <div class="flex items-center justify-between text-[11px]">
            <span class="flex items-center gap-1 text-slate-400">
              <Cpu class="h-3 w-3" /> CPU
            </span>
            <span class="font-mono font-semibold text-white tabular-nums">
              {{ node.cpu.toFixed(1) }}%
            </span>
          </div>
          <div class="mt-0.5 h-3.5 truncate font-mono text-[10px] leading-3.5 text-slate-500">
            {{ override?.cpuCores ? `${override.cpuCores} 核` : `${node.type.toUpperCase() || 'NODE'} · 进程 ${node.process_count}` }}
          </div>
          <div class="mt-1.5 flex gap-0.5">
            <span
              v-for="i in 10"
              :key="i"
              class="h-1.5 flex-1 rounded-[2px]"
              :style="{
                backgroundColor:
                  i <= segActiveCount(node.cpu) ? getPercentTone(node.cpu) : 'var(--seg-empty)',
              }"
            />
          </div>
        </div>

        <!-- Memory -->
        <div class="flex flex-col justify-between">
          <div class="flex items-center justify-between text-[11px]">
            <span class="flex items-center gap-1 text-slate-400">
              <MemoryStick class="h-3 w-3" /> 内存
            </span>
            <span class="font-mono font-semibold text-white tabular-nums">
              {{ memPct.toFixed(1) }}%
            </span>
          </div>
          <div class="mt-0.5 h-3.5 truncate font-mono text-[10px] leading-3.5 text-slate-500 tabular-nums">
            {{ formatKiB(node.memory_used) }} / {{ formatKiB(node.memory_total) }}
          </div>
          <div class="mt-1.5 flex gap-0.5">
            <span
              v-for="i in 10"
              :key="i"
              class="h-1.5 flex-1 rounded-[2px]"
              :style="{
                backgroundColor:
                  i <= segActiveCount(memPct) ? getPercentTone(memPct) : 'var(--seg-empty)',
              }"
            />
          </div>
        </div>

        <!-- Disk -->
        <div class="flex flex-col justify-between">
          <div class="flex items-center justify-between text-[11px]">
            <span class="flex items-center gap-1 text-slate-400">
              <HardDrive class="h-3 w-3" /> 磁盘
            </span>
            <span class="font-mono font-semibold text-white tabular-nums">
              {{ hddPct.toFixed(1) }}%
            </span>
          </div>
          <div class="mt-0.5 h-3.5 truncate font-mono text-[10px] leading-3.5 text-slate-500 tabular-nums">
            {{ formatMiB(node.hdd_used) }} / {{ formatMiB(node.hdd_total) }}
          </div>
          <div class="mt-1.5 flex gap-0.5">
            <span
              v-for="i in 10"
              :key="i"
              class="h-1.5 flex-1 rounded-[2px]"
              :style="{
                backgroundColor:
                  i <= segActiveCount(hddPct) ? getPercentTone(hddPct) : 'var(--seg-empty)',
              }"
            />
          </div>
        </div>

        <!-- Load -->
        <div class="flex flex-col justify-between">
          <div class="flex items-center justify-between text-[11px]">
            <span class="flex items-center gap-1 text-slate-400">
              <Gauge class="h-3 w-3" /> 负载
            </span>
            <span class="font-mono font-semibold text-white tabular-nums">
              {{ node.load_1.toFixed(2) }}
            </span>
          </div>
          <div class="mt-0.5 h-3.5 truncate font-mono text-[10px] leading-3.5 text-slate-500 tabular-nums">
            5m {{ node.load_5.toFixed(2) }} · 15m {{ node.load_15.toFixed(2) }}
          </div>
          <div class="mt-1.5 flex gap-0.5">
            <span
              v-for="i in 10"
              :key="i"
              class="h-1.5 flex-1 rounded-[2px]"
              :style="{
                backgroundColor:
                  i <= segActiveCount(Math.min(100, node.load_1 * 25))
                    ? 'var(--accent)'
                    : 'var(--seg-empty)',
              }"
            />
          </div>
        </div>
      </div>

      <!-- Network Speed & Traffic -->
      <div class="mt-3.5 rounded-xl border border-white/5 bg-black/30 p-2.5">
        <div class="grid grid-cols-2 gap-2">
          <div class="flex items-center justify-between">
            <span class="flex items-center gap-1 text-[11px] text-[#7cff4d]">
              <ArrowUp class="h-3 w-3" /> 上行
            </span>
            <span class="font-mono text-xs font-bold text-[#7cff4d] tabular-nums">
              {{ formatSpeed(node.network_tx) }}
            </span>
          </div>
          <div class="flex items-center justify-between">
            <span class="flex items-center gap-1 text-[11px] text-emerald-300">
              <ArrowDown class="h-3 w-3" /> 下行
            </span>
            <span class="font-mono text-xs font-bold text-emerald-300 tabular-nums">
              {{ formatSpeed(node.network_rx) }}
            </span>
          </div>
        </div>

        <div
          class="mt-2 flex items-center justify-between border-t border-white/5 pt-2 text-[11px] text-slate-400 tabular-nums"
        >
          <span>
            出站 <strong class="font-mono text-slate-200">{{ formatBytes(monthlyOut) }}</strong>
          </span>
          <span>
            入站 <strong class="font-mono text-slate-200">{{ formatBytes(monthlyIn) }}</strong>
          </span>
        </div>

        <!-- Optional Traffic Quota Bar -->
        <div v-if="trafficLimitBytes > 0" class="mt-2 border-t border-white/5 pt-2">
          <div class="flex items-center justify-between text-[10px] text-slate-400 tabular-nums">
            <span>剩余流量 {{ formatBytes(Math.max(0, trafficLimitBytes - trafficUsedBytes)) }}</span>
            <span class="font-mono">
              {{ formatBytes(trafficUsedBytes) }} / {{ override?.trafficLimitGb }} GB
            </span>
          </div>
          <div class="mt-1 h-1.5 w-full overflow-hidden rounded-full bg-white/10">
            <div
              class="h-full rounded-full bg-[#7cff4d]"
              :style="{ width: `${trafficRemainPct}%` }"
            />
          </div>
        </div>
      </div>

      <!-- Uptime & Optional Expiry -->
      <div class="mt-2.5 flex items-center justify-between text-[11px] text-slate-400">
        <span class="flex items-center gap-1">
          <RefreshCw class="h-3 w-3 text-slate-500" />
          在线 <strong class="font-mono text-[#7cff4d]">{{ node.uptime }}</strong>
        </span>
        <span v-if="expireDays !== null" class="flex items-center gap-1">
          <CalendarClock class="h-3 w-3 text-slate-500" />
          到期
          <strong
            class="font-mono"
            :class="expireDays <= 15 ? 'text-amber-400' : 'text-[#7cff4d]'"
          >
            {{ expireDays }} 天
          </strong>
        </span>
        <span v-else class="font-mono text-[10px] text-slate-500">
          TCP {{ node.tcp_count }} · Proc {{ node.process_count }}
        </span>
      </div>
    </div>

    <!-- 3-Carrier Ping & Packet Loss Bucket Strips -->
    <div v-if="!compact" class="mt-3 space-y-2 border-t border-white/6 pt-3">
      <div v-for="c in carriers" :key="c.key" class="space-y-1">
        <div class="flex items-center justify-between text-[11px] tabular-nums">
          <span class="text-slate-400">{{ c.label }}</span>
          <div class="flex items-center gap-3 font-mono">
            <span class="text-slate-200">{{ Math.round(c.ms) }} ms</span>
            <span
              class="w-10 text-right"
              :class="
                c.loss >= 10
                  ? 'text-red-400'
                  : c.loss >= 3
                    ? 'text-amber-400'
                    : 'text-slate-400'
              "
            >
              {{ c.loss.toFixed(1) }}%
            </span>
          </div>
        </div>

        <div class="flex gap-[2px]" @mouseleave="hoveredTip = null">
          <div
            v-for="(bucket, idx) in paddedBuckets"
            :key="idx"
            class="h-2.5 flex-1 rounded-[2px] transition-transform hover:scale-y-125"
            :style="{
              backgroundColor: bucket
                ? getLatencyColor(c.getMs(bucket), c.getLoss(bucket))
                : 'var(--slot-empty)',
              opacity: bucket ? 0.9 : 1,
            }"
            @mouseenter="
              hoveredTip = bucket
                ? `${c.label} ${formatTimeShort(bucket.ts)} · ${Math.round(c.getMs(bucket))}ms · 丢包 ${c.getLoss(bucket).toFixed(1)}%`
                : null
            "
          />
        </div>
      </div>

      <div class="h-3.5 text-right font-mono text-[10px] text-slate-400">
        {{ hoveredTip || '点击卡片查看历史监控曲线' }}
      </div>
    </div>
  </article>
</template>
