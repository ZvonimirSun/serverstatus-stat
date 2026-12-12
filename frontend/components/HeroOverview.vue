<script setup lang="ts">
import {
  Activity,
  Cpu,
  Globe,
  Layers,
  Network,
  Wifi,
} from 'lucide-vue-next'
import type { OverviewStats, SiteConfig } from '~/types/monitor'
import { formatNumber, formatSpeed, getGreeting } from '~/utils/format'

const props = defineProps<{
  overview: OverviewStats
  config: SiteConfig
}>()

const greeting = computed(() => getGreeting())

const sparklinePath = computed(() => {
  const pts = props.overview.bandwidth_history || []
  if (pts.length < 2) return 'M 0 24 L 64 24'
  const vals = pts.map((p) => p.rx + p.tx)
  const max = Math.max(...vals, 1)
  return vals
    .map((v, i) => {
      const x = (i / (vals.length - 1)) * 64
      const y = 24 - (v / max) * 20
      return `${i === 0 ? 'M' : 'L'} ${x.toFixed(1)} ${y.toFixed(1)}`
    })
    .join(' ')
})

const cpuBars = computed(() => {
  const base = Math.max(4, Math.min(100, props.overview.avg_cpu))
  const mem = Math.max(4, Math.min(100, props.overview.avg_mem_percent))
  return [
    Math.max(18, base * 0.7),
    Math.max(24, base * 1.15),
    Math.max(30, (base + mem) * 0.5),
    Math.max(22, mem * 0.85),
    Math.max(16, base * 0.9),
  ]
})
</script>

<template>
  <div class="flex flex-col justify-between gap-5">
    <!-- Top Greeting -->
    <div>
      <div
        class="mb-3 inline-flex items-center gap-2 rounded-full border border-[#7cff4d]/25 bg-[#7cff4d]/10 px-3 py-1 text-[11px] font-medium text-[#7cff4d]"
      >
        <span class="h-1.5 w-1.5 rounded-full bg-[#7cff4d] glow-dot" />
        <span>监控总览</span>
      </div>
      <h1 class="text-2xl font-semibold tracking-tight text-white sm:text-3xl">
        {{ greeting }}，<span class="text-[#7cff4d]">{{ config.greetingName || 'Guest' }}</span>
      </h1>
      <p class="mt-1.5 text-xs text-slate-400 sm:text-sm">
        {{ config.siteSubtitle }}
      </p>
    </div>

    <!-- 6 Real-Data Metric Cards (100% computed from stats.json) -->
    <div
      class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 [&>.sao-card]:flex [&>.sao-card]:min-h-[94px] [&>.sao-card]:flex-col [&>.sao-card]:justify-center"
    >
      <!-- 1. Active Connections -->
      <div class="sao-card rounded-xl p-3.5">
        <div class="flex items-center justify-between">
          <div>
            <div class="flex items-center gap-1.5 text-[11px] text-slate-400">
              <Network class="h-3.5 w-3.5 text-[#7cff4d]" />
              <span>活跃连接</span>
            </div>
            <div class="mt-1.5 flex items-baseline gap-1.5 tabular-nums">
              <span class="font-mono text-lg font-bold text-white">{{
                formatNumber(overview.total_conn)
              }}</span>
              <span class="text-[11px] text-slate-500">Conn</span>
            </div>
            <div class="mt-1 font-mono text-[10px] text-slate-500 tabular-nums">
              TCP {{ formatNumber(overview.total_tcp) }} · UDP {{ formatNumber(overview.total_udp) }}
            </div>
          </div>
          <svg viewBox="0 0 36 36" class="h-9 w-9 shrink-0 opacity-85">
            <circle cx="18" cy="18" r="15" fill="none" stroke="var(--accent)" stroke-opacity="0.2" stroke-width="1.5" />
            <circle cx="18" cy="18" r="9" fill="none" stroke="var(--accent)" stroke-opacity="0.4" stroke-width="1.5" />
            <circle cx="18" cy="18" r="3" fill="var(--accent)" />
            <path d="M18 18 L29 10" stroke="var(--accent)" stroke-width="1.5" stroke-linecap="round" />
          </svg>
        </div>
      </div>

      <!-- 2. Real-time Bandwidth -->
      <div class="sao-card rounded-xl p-3.5">
        <div class="flex items-center justify-between gap-2">
          <div class="min-w-0">
            <div class="flex items-center gap-1.5 text-[11px] text-slate-400">
              <Activity class="h-3.5 w-3.5 text-[#7cff4d]" />
              <span>实时带宽</span>
            </div>
            <div class="mt-1.5 flex items-baseline gap-1 tabular-nums">
              <span class="truncate font-mono text-lg font-bold text-white">{{
                formatSpeed(overview.total_bandwidth)
              }}</span>
            </div>
            <div class="mt-1 truncate font-mono text-[10px] text-slate-500 tabular-nums">
              ↑ {{ formatSpeed(overview.total_tx) }} · ↓ {{ formatSpeed(overview.total_rx) }}
            </div>
          </div>
          <svg viewBox="0 0 64 28" class="h-8 w-16 shrink-0">
            <path
              :d="sparklinePath"
              fill="none"
              stroke="var(--accent)"
              stroke-width="1.8"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          </svg>
        </div>
      </div>

      <!-- 3. Nodes Online -->
      <div class="sao-card rounded-xl p-3.5">
        <div class="flex items-center justify-between">
          <div>
            <div class="flex items-center gap-1.5 text-[11px] text-slate-400">
              <Globe class="h-3.5 w-3.5 text-[#7cff4d]" />
              <span>节点在线</span>
            </div>
            <div class="mt-1.5 flex items-baseline gap-1 tabular-nums">
              <span class="font-mono text-lg font-bold text-white">{{
                overview.online_rate.toFixed(1)
              }}</span>
              <span class="text-[11px] text-slate-500">%</span>
            </div>
            <div class="mt-1 font-mono text-[10px] text-slate-500 tabular-nums">
              {{ overview.online_nodes }} 在线 · {{ overview.offline_nodes }} 离线 (共
              {{ overview.total_nodes }} 台)
            </div>
          </div>
          <svg viewBox="0 0 56 26" class="h-7 w-14 shrink-0">
            <polyline
              points="0,14 14,14 19,5 25,22 31,9 36,14 56,14"
              fill="none"
              stroke="var(--accent)"
              stroke-width="1.7"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          </svg>
        </div>
      </div>

      <!-- 4. Active Processes -->
      <div class="sao-card rounded-xl p-3.5">
        <div class="flex items-center justify-between">
          <div>
            <div class="flex items-center gap-1.5 text-[11px] text-slate-400">
              <Layers class="h-3.5 w-3.5 text-[#7cff4d]" />
              <span>活跃进程</span>
            </div>
            <div class="mt-1.5 flex items-baseline gap-1.5 tabular-nums">
              <span class="font-mono text-lg font-bold text-white">{{
                formatNumber(overview.total_process)
              }}</span>
              <span class="text-[11px] text-slate-500">Proc</span>
            </div>
            <div class="mt-1 text-[10px] text-slate-500">全网运行中的系统进程总和</div>
          </div>
          <div class="flex flex-col gap-1 opacity-85">
            <span class="h-1.5 w-9 rounded-sm bg-[#7cff4d]/75" />
            <span class="h-1.5 w-7 rounded-sm bg-[#7cff4d]/50" />
            <span class="h-1.5 w-5 rounded-sm bg-[#7cff4d]/30" />
          </div>
        </div>
      </div>

      <!-- 5. 3-Carrier Packet Loss -->
      <div class="sao-card rounded-xl p-3.5">
        <div class="flex items-center justify-between">
          <div>
            <div class="flex items-center gap-1.5 text-[11px] text-slate-400">
              <Wifi class="h-3.5 w-3.5 text-[#7cff4d]" />
              <span>三网丢包</span>
            </div>
            <div class="mt-1.5 flex items-baseline gap-1 tabular-nums">
              <span class="font-mono text-lg font-bold text-white">{{
                overview.avg_loss.toFixed(1)
              }}</span>
              <span class="text-[11px] text-slate-500">%</span>
            </div>
            <div class="mt-1 font-mono text-[10px] text-slate-500 tabular-nums">
              CT {{ overview.avg_ct_loss }}% · CU {{ overview.avg_cu_loss }}% · CM
              {{ overview.avg_cm_loss }}%
            </div>
          </div>
          <div class="flex items-end gap-1.5">
            <span
              class="w-2 rounded-sm bg-[#7cff4d]"
              :style="{ height: `${Math.max(8, 28 - overview.avg_ct_loss * 0.8)}px`, opacity: 0.7 }"
            />
            <span
              class="w-2 rounded-sm bg-[#7cff4d]"
              :style="{ height: `${Math.max(8, 28 - overview.avg_cu_loss * 0.8)}px`, opacity: 0.9 }"
            />
            <span
              class="w-2 rounded-sm bg-[#7cff4d]"
              :style="{ height: `${Math.max(8, 28 - overview.avg_cm_loss * 0.8)}px`, opacity: 0.6 }"
            />
          </div>
        </div>
      </div>

      <!-- 6. Average CPU & Memory (Real aggregated metrics from stats.json) -->
      <div class="sao-card rounded-xl p-3.5">
        <div class="flex items-center justify-between">
          <div>
            <div class="flex items-center gap-1.5 text-[11px] text-slate-400">
              <Cpu class="h-3.5 w-3.5 text-[#7cff4d]" />
              <span>平均 CPU</span>
            </div>
            <div class="mt-1.5 flex items-baseline gap-1 tabular-nums">
              <span class="font-mono text-lg font-bold text-white">{{
                overview.avg_cpu.toFixed(1)
              }}</span>
              <span class="text-[11px] text-slate-500">%</span>
            </div>
            <div class="mt-1 font-mono text-[10px] text-slate-500 tabular-nums">
              平均内存 {{ overview.avg_mem_percent.toFixed(1) }}%
            </div>
          </div>
          <div class="flex h-7 items-end gap-1 opacity-90">
            <span
              v-for="(h, i) in cpuBars"
              :key="i"
              class="w-1.5 rounded-sm bg-[#7cff4d]"
              :style="{ height: `${Math.min(100, h)}%`, opacity: 0.45 + i * 0.12 }"
            />
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
