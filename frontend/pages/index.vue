<script setup lang="ts">
import { Moon, Radar, Radio, Sun } from 'lucide-vue-next'
import type { NodeSnapshot } from '~/types/monitor'
import { formatTimeShort } from '~/utils/format'

const { isDark, initTheme, toggleTheme } = useTheme()
const {
  config,
  snapshot,
  liveConnected,
  statConnected,
  errorMsg,
  connect,
  disconnect,
  fetchNodeHistory,
} = useMonitor()

const selectedGroup = ref('全部')
const selectedCountry = ref('ALL')
const sortBy = ref('default')
const compact = ref(false)
const showGlobe = ref(true)
const highlightedNode = ref<string | null>(null)
const activeDetailNode = ref<NodeSnapshot | null>(null)

onMounted(() => {
  initTheme()
  connect()
})

onBeforeUnmount(() => {
  disconnect()
})

const nodes = computed(() => snapshot.value?.nodes || [])

const groups = computed(() => {
  const set = new Set<string>(['全部'])
  for (const n of nodes.value) {
    const g = config.value.nodes[n.name]?.group || n.gid || 'Default'
    set.add(g)
  }
  return Array.from(set)
})

const countries = computed(() => {
  const counts = new Map<string, number>()
  for (const n of nodes.value) {
    const code = (n.location || 'xx').toLowerCase()
    counts.set(code, (counts.get(code) || 0) + 1)
  }
  return Array.from(counts.entries())
    .map(([code, count]) => ({ code, count }))
    .sort((a, b) => b.count - a.count)
})

const filteredNodes = computed(() => {
  let list = [...nodes.value]
  if (selectedGroup.value !== '全部') {
    list = list.filter((n) => {
      const g = config.value.nodes[n.name]?.group || n.gid || 'Default'
      return g === selectedGroup.value
    })
  }
  if (selectedCountry.value !== 'ALL') {
    list = list.filter((n) => n.location.toLowerCase() === selectedCountry.value)
  }

  switch (sortBy.value) {
    case 'cpu':
      list.sort((a, b) => b.cpu - a.cpu)
      break
    case 'mem':
      list.sort(
        (a, b) =>
          (b.memory_total ? b.memory_used / b.memory_total : 0) -
          (a.memory_total ? a.memory_used / a.memory_total : 0),
      )
      break
    case 'bw':
      list.sort((a, b) => b.network_rx + b.network_tx - (a.network_rx + a.network_tx))
      break
    case 'ping':
      list.sort(
        (a, b) =>
          (a.ct_ms + a.cu_ms + a.cm_ms) / 3 - (b.ct_ms + b.cu_ms + b.cm_ms) / 3,
      )
      break
  }
  return list
})

function onGlobeSelect(name: string) {
  highlightedNode.value = name
  const el = document.getElementById(`node-card-${name}`)
  if (el) {
    el.scrollIntoView({ behavior: 'smooth', block: 'center' })
  }
  setTimeout(() => {
    if (highlightedNode.value === name) highlightedNode.value = null
  }, 2600)
}
</script>

<template>
  <div class="relative min-h-screen bg-[var(--bg-base)] text-[var(--text-primary)]">
    <!-- Top Header Bar -->
    <header
      class="sticky top-0 z-30 border-b border-white/6 backdrop-blur-md"
      style="background-color: var(--bg-header)"
    >
      <div class="mx-auto flex max-w-[1440px] items-center justify-between px-4 py-3 sm:px-6">
        <div class="flex items-center gap-2.5">
          <div
            class="flex h-7 w-7 items-center justify-center rounded-full border border-[#7cff4d]/40 bg-[#7cff4d]/10 text-[#7cff4d]"
          >
            <Radar class="h-4 w-4" />
          </div>
          <span class="text-sm font-semibold tracking-wide text-white">
            {{ config.siteTitle }}
          </span>
        </div>

        <div class="flex items-center gap-2 text-xs">
          <span
            class="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 font-mono text-[11px]"
            :class="
              liveConnected
                ? 'border-[#7cff4d]/35 bg-[#7cff4d]/10 text-[#7cff4d]'
                : 'border-white/10 bg-white/5 text-slate-400'
            "
          >
            <Radio class="h-3 w-3" />
            {{ liveConnected ? 'LIVE 1s' : 'CONNECTING' }}
          </span>
          <span
            v-if="statConnected"
            class="hidden items-center gap-1 rounded-full border border-emerald-400/30 bg-emerald-400/10 px-2.5 py-0.5 font-mono text-[10px] text-emerald-300 sm:inline-flex"
          >
            STAT DB
          </span>
          <span v-if="snapshot" class="hidden font-mono text-[11px] text-slate-500 sm:inline">
            更新于 {{ formatTimeShort(snapshot.fetched_at) }}
          </span>
          <button
            type="button"
            class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-full border border-white/10 bg-white/5 text-slate-300 transition hover:border-[#7cff4d]/45 hover:text-[#7cff4d]"
            :title="isDark ? '切换到浅色主题' : '切换到暗黑主题'"
            @click="toggleTheme"
          >
            <Sun v-if="isDark" class="h-4 w-4" />
            <Moon v-else class="h-4 w-4" />
          </button>
        </div>
      </div>
    </header>

    <!-- Interactive 3D Dot Globe (Draggable & Clickable by Default, Circular Hit Area) -->
    <div
      v-if="showGlobe"
      class="fixed right-[-30px] bottom-[20px] z-30 hidden h-[440px] w-[440px] touch-none rounded-full transition-all duration-300 lg:block xl:right-[18px] xl:top-[220px] xl:h-[520px] xl:w-[520px]"
      style="clip-path: circle(48% at 50% 50%); touch-action: none"
    >
      <DotGlobe
        :nodes="nodes"
        :node-overrides="config.nodes"
        :hub-node="config.globe?.hubNode"
        :auto-rotate-speed="config.globe?.autoRotateSpeed"
        :selected-node="highlightedNode"
        :is-dark="isDark"
        @select="onGlobeSelect"
      />
    </div>

    <!-- Main Container -->
    <main class="relative z-20 mx-auto max-w-[1440px] space-y-6 px-4 py-6 sm:px-6">
      <div
        v-if="errorMsg"
        class="rounded-xl border border-red-500/30 bg-red-500/10 p-4 text-xs text-red-300"
      >
        {{ errorMsg }}
      </div>

      <!-- Loading Skeleton -->
      <div
        v-if="!snapshot"
        class="sao-panel flex h-64 items-center justify-center rounded-2xl text-sm text-slate-400"
      >
        正在连接监控数据源...
      </div>

      <template v-else>
        <!-- Hero Panel: Overview + Cluster Matrix -->
        <section class="sao-panel rounded-2xl p-5 sm:p-6">
          <div class="grid grid-cols-1 gap-5 xl:grid-cols-12">
            <div class="xl:col-span-7">
              <HeroOverview :overview="snapshot.overview" :config="config" />
            </div>
            <div class="xl:col-span-5">
              <ClusterMatrix
                :overview="snapshot.overview"
                :nodes="nodes"
                @select="activeDetailNode = $event"
              />
            </div>
          </div>
        </section>

        <!-- Server Matrix Panel -->
        <section class="sao-panel rounded-2xl p-5 sm:p-6">
          <FilterBar
            v-model:selected-group="selectedGroup"
            v-model:selected-country="selectedCountry"
            v-model:sort-by="sortBy"
            v-model:compact="compact"
            v-model:show-globe="showGlobe"
            :groups="groups"
            :countries="countries"
          />

          <div
            class="mt-5 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4"
          >
            <NodeCard
              v-for="node in filteredNodes"
              :key="node.name"
              :node="node"
              :override="config.nodes[node.name]"
              :highlighted="highlightedNode === node.name"
              :compact="compact"
              @open-detail="activeDetailNode = $event"
            />
          </div>
        </section>
      </template>

      <footer class="flex items-center justify-center gap-1.5 pb-6 text-[11px] leading-none text-slate-500">
        <a
          href="https://github.com/ZvonimirSun/serverstatus-stat"
          target="_blank"
          rel="noopener noreferrer"
          class="inline-flex items-center gap-1.5 transition hover:text-[#7cff4d]"
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5 shrink-0 fill-current" aria-hidden="true">
            <path
              d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.57.1.78-.25.78-.55 0-.27-.01-1.16-.02-2.1-3.2.7-3.88-1.36-3.88-1.36-.52-1.33-1.28-1.69-1.28-1.69-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.55-.29-5.24-1.28-5.24-5.69 0-1.26.45-2.28 1.19-3.09-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.18 1.18a11.04 11.04 0 0 1 5.79 0c2.2-1.49 3.17-1.18 3.17-1.18.63 1.59.23 2.76.11 3.05.74.81 1.19 1.83 1.19 3.09 0 4.42-2.69 5.4-5.26 5.68.41.36.78 1.06.78 2.14 0 1.55-.01 2.8-.01 3.18 0 .31.21.66.79.55A11.51 11.51 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5Z"
            />
          </svg>
          <span>ServerStatus-Stat</span>
        </a>
        <span class="opacity-50">·</span>
        <span>Powered by Rust + Nuxt SSG</span>
      </footer>
    </main>

    <!-- Node Detail Drawer -->
    <NodeDetailDrawer
      :node="activeDetailNode"
      :override="activeDetailNode ? config.nodes[activeDetailNode.name] : undefined"
      :fetch-history="fetchNodeHistory"
      @close="activeDetailNode = null"
    />
  </div>
</template>
