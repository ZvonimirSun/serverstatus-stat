<script setup lang="ts">
import { Activity } from 'lucide-vue-next'
import type { NodeSnapshot, OverviewStats } from '~/types/monitor'
import { formatSpeed } from '~/utils/format'

const props = defineProps<{
  overview: OverviewStats
  nodes: NodeSnapshot[]
}>()

const emit = defineEmits<{
  (e: 'select', node: NodeSnapshot): void
}>()

const THROUGHPUT_ACTIVE_BYTES = 500 * 1024 // 500 KB/s
const THROUGHPUT_HIGH_BYTES = 5 * 1024 * 1024 // 5 MB/s

const COLS = 20
const ROWS = 5
const TOTAL_SLOTS = COLS * ROWS

type SlotStatus = 'empty' | 'offline' | 'idle' | 'active' | 'high'

interface RackSlot {
  index: number
  node: NodeSnapshot | null
  isMock: boolean
  status: SlotStatus
  badgeText: string
}

const mockLevels = ref<SlotStatus[]>([])

function randomMockStatus(): SlotStatus {
  const r = Math.random()
  if (r < 0.5) return 'idle'
  if (r < 0.78) return 'active'
  return 'high'
}

function initMockLevels(count: number) {
  mockLevels.value = Array.from({ length: count }, () => randomMockStatus())
}

let breathTimer: ReturnType<typeof setInterval> | null = null

onMounted(() => {
  initMockLevels(TOTAL_SLOTS)
  // Gently breathe a few rack slots every 1.4s like WAOR/CFSM-SAO
  breathTimer = setInterval(() => {
    if (!mockLevels.value.length) return
    const next = [...mockLevels.value]
    const flips = 6
    for (let i = 0; i < flips; i++) {
      const idx = Math.floor(Math.random() * next.length)
      next[idx] = randomMockStatus()
    }
    mockLevels.value = next
  }, 1400)
})

onBeforeUnmount(() => {
  if (breathTimer) clearInterval(breathTimer)
})

function resolveStatus(node: NodeSnapshot): { status: SlotStatus; badgeText: string } {
  if (!node.online) return { status: 'offline', badgeText: '离线' }
  const maxRate = Math.max(node.network_rx || 0, node.network_tx || 0)
  if (maxRate >= THROUGHPUT_HIGH_BYTES) return { status: 'high', badgeText: '高吞吐' }
  if (maxRate >= THROUGHPUT_ACTIVE_BYTES) return { status: 'active', badgeText: '活跃传输' }
  return { status: 'idle', badgeText: '空闲待机' }
}

const slots = computed<RackSlot[]>(() => {
  const count = Math.max(TOTAL_SLOTS, Math.ceil(props.nodes.length / COLS) * COLS)
  return Array.from({ length: count }, (_, idx) => {
    const node = props.nodes[idx] || null
    if (node) {
      const { status, badgeText } = resolveStatus(node)
      return { index: idx, node, isMock: false, status, badgeText }
    }
    const st = mockLevels.value[idx % Math.max(1, mockLevels.value.length)] || 'idle'
    return {
      index: idx,
      node: null,
      isMock: true,
      status: st,
      badgeText: st === 'high' ? '高吞吐' : st === 'active' ? '活跃传输' : '空闲待机',
    }
  })
})

const clusterActivityLevel = computed(() => {
  const maxTotal = Math.max(props.overview.total_rx, props.overview.total_tx)
  if (maxTotal >= THROUGHPUT_HIGH_BYTES) return { text: 'HIGH', cls: 'text-[#7cff4d]' }
  if (maxTotal >= THROUGHPUT_ACTIVE_BYTES) return { text: 'ACTIVE', cls: 'text-emerald-300' }
  return { text: 'IDLE', cls: 'text-slate-300' }
})

const hoveredSlot = ref<RackSlot | null>(null)

function slotStyle(slot: RackSlot) {
  const alphaBoost = slot.isMock ? 0.82 : 1
  switch (slot.status) {
    case 'high':
      return {
        backgroundColor: slot.isMock ? 'rgba(92, 214, 48, 0.85)' : '#7cff4d',
        boxShadow: slot.isMock ? 'none' : '0 0 10px rgba(124,255,77,0.75)',
        opacity: alphaBoost,
      }
    case 'active':
      return {
        backgroundColor: slot.isMock ? 'rgba(116, 232, 74, 0.52)' : '#5ae03a',
        boxShadow: slot.isMock ? 'none' : '0 0 6px rgba(124,255,77,0.35)',
        opacity: alphaBoost,
      }
    case 'idle':
      return {
        backgroundColor: slot.isMock ? 'rgba(134, 239, 102, 0.24)' : 'rgba(124, 255, 77, 0.42)',
        opacity: alphaBoost,
      }
    case 'offline':
      return {
        backgroundColor: '#ef4444',
        boxShadow: '0 0 8px rgba(239,68,68,0.6)',
      }
    default:
      return {
        backgroundColor: 'var(--slot-empty)',
      }
  }
}
</script>

<template>
  <div class="sao-card relative flex h-full flex-col justify-between rounded-2xl p-4">
    <!-- Header -->
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <div class="flex items-center gap-1.5 text-sm font-semibold text-white">
          <Activity class="h-4 w-4 text-[#7cff4d]" />
          <span>集群状态</span>
        </div>
        <p class="mt-0.5 text-[11px] text-slate-500">全节点实时负载与机架全景</p>
      </div>
      <div class="flex items-center gap-1.5">
        <span
          class="inline-flex items-center gap-1 rounded-full border border-[#7cff4d]/30 bg-[#7cff4d]/10 px-2.5 py-0.5 text-[10px] font-medium text-[#7cff4d]"
        >
          <span class="h-1.5 w-1.5 rounded-full bg-[#7cff4d]" />
          {{ overview.offline_nodes === 0 ? '状态健康' : '存在异常' }}
        </span>
        <span
          class="rounded-full border border-white/10 bg-white/5 px-2.5 py-0.5 font-mono text-[10px] font-semibold"
          :class="clusterActivityLevel.cls"
        >
          {{ clusterActivityLevel.text }}
        </span>
      </div>
    </div>

    <!-- Online Rate Row -->
    <div class="mt-3 flex items-baseline justify-between">
      <div class="flex items-baseline gap-1.5 tabular-nums">
        <span class="font-mono text-xl font-bold text-white">{{
          overview.online_rate.toFixed(0)
        }}%</span>
        <span class="text-xs text-slate-400">在线率</span>
      </div>
      <div class="text-right tabular-nums">
        <div class="text-[10px] text-slate-500">离线服务器</div>
        <div
          class="font-mono text-sm font-semibold"
          :class="overview.offline_nodes > 0 ? 'text-red-400' : 'text-white'"
        >
          {{ overview.offline_nodes }} 台
        </div>
      </div>
    </div>

    <!-- 100-Slot Rack Heatmap (20 x 5) -->
    <div
      class="my-3 grid gap-1.5 rounded-xl border border-white/6 bg-black/45 p-3"
      style="grid-template-columns: repeat(20, minmax(0, 1fr))"
      @mouseleave="hoveredSlot = null"
    >
      <button
        v-for="slot in slots"
        :key="slot.index"
        type="button"
        class="aspect-square rounded-[4px] transition-all duration-500"
        :class="
          slot.node
            ? 'cursor-pointer ring-1 ring-[#7cff4d]/45 hover:scale-125 hover:ring-white'
            : 'cursor-default'
        "
        :style="slotStyle(slot)"
        @mouseenter="hoveredSlot = slot"
        @click="slot.node && emit('select', slot.node)"
      />
    </div>

    <!-- Hover Info Strip / Footer Legend -->
    <div class="flex min-h-[20px] items-center justify-between gap-2 text-[11px] text-slate-500">
      <template v-if="hoveredSlot && hoveredSlot.node">
        <div class="flex min-w-0 items-center gap-2 text-slate-200">
          <CountryFlag :code="hoveredSlot.node.location" :size="14" />
          <span class="truncate font-medium text-white">{{
            hoveredSlot.node.alias || hoveredSlot.node.name
          }}</span>
          <span
            class="rounded px-1.5 py-0.2 text-[10px]"
            :class="
              hoveredSlot.status === 'offline'
                ? 'bg-red-500/20 text-red-300'
                : 'bg-[#7cff4d]/15 text-[#7cff4d]'
            "
          >
            {{ hoveredSlot.badgeText }}
          </span>
        </div>
        <div class="shrink-0 font-mono text-[10px] text-slate-400 tabular-nums">
          ↑{{ formatSpeed(hoveredSlot.node.network_tx) }} ↓{{
            formatSpeed(hoveredSlot.node.network_rx)
          }}
          · CPU {{ hoveredSlot.node.cpu.toFixed(0) }}%
        </div>
      </template>

      <template v-else-if="hoveredSlot && hoveredSlot.isMock">
        <span class="text-slate-400">
          机架槽位 #{{ hoveredSlot.index + 1 }} · 视觉填充（前 {{ nodes.length }} 槽为真实节点）
        </span>
        <span class="font-mono text-[10px] text-slate-500">{{ hoveredSlot.badgeText }}</span>
      </template>

      <template v-else>
        <div class="flex items-center gap-2">
          <span>在线 {{ overview.online_nodes }} 台</span>
          <span class="inline-flex items-center gap-1">
            空闲
            <span class="h-2 w-2 rounded-[2px] bg-[#7cff4d]/30" />
            <span class="h-2 w-2 rounded-[2px] bg-[#5ae03a]" />
            <span class="h-2 w-2 rounded-[2px] bg-[#7cff4d]" />
            高吞吐
          </span>
        </div>
        <span class="font-mono tabular-nums">
          总计 {{ overview.total_nodes }} 台 · 机架 {{ slots.length }} 槽
        </span>
      </template>
    </div>
  </div>
</template>
