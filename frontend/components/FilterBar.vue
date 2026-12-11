<script setup lang="ts">
import { ArrowUpDown, Check, ChevronDown, Globe2, LayoutGrid, Rows3 } from 'lucide-vue-next'

const props = defineProps<{
  groups: string[]
  selectedGroup: string
  countries: { code: string; count: number }[]
  selectedCountry: string
  sortBy: string
  compact: boolean
  showGlobe: boolean
}>()

const emit = defineEmits<{
  (e: 'update:selectedGroup', val: string): void
  (e: 'update:selectedCountry', val: string): void
  (e: 'update:sortBy', val: string): void
  (e: 'update:compact', val: boolean): void
  (e: 'update:showGlobe', val: boolean): void
}>()

const sortOptions = [
  { value: 'default', label: '默认排序' },
  { value: 'cpu', label: 'CPU 降序' },
  { value: 'mem', label: '内存降序' },
  { value: 'bw', label: '实时带宽降序' },
  { value: 'ping', label: '平均延迟升序' },
]

const sortOpen = ref(false)
const dropdownRef = ref<HTMLElement | null>(null)

const currentSortLabel = computed(
  () => sortOptions.find((o) => o.value === props.sortBy)?.label || '默认排序',
)

function selectSort(val: string) {
  emit('update:sortBy', val)
  sortOpen.value = false
}

function handleClickOutside(e: MouseEvent) {
  if (dropdownRef.value && !dropdownRef.value.contains(e.target as Node)) {
    sortOpen.value = false
  }
}

onMounted(() => document.addEventListener('click', handleClickOutside))
onBeforeUnmount(() => document.removeEventListener('click', handleClickOutside))
</script>

<template>
  <div class="space-y-4">
    <!-- Section Title -->
    <div class="flex flex-wrap items-end justify-between gap-4">
      <div>
        <div
          class="mb-2 inline-flex items-center gap-1.5 rounded-full border border-[#7cff4d]/25 bg-[#7cff4d]/10 px-2.5 py-0.5 text-[11px] font-medium text-[#7cff4d]"
        >
          <span class="h-1.5 w-1.5 rounded-full bg-[#7cff4d]" />
          <span>服务器集群</span>
        </div>
        <h2 class="text-lg font-semibold text-white sm:text-xl">服务器矩阵与实时监控</h2>
        <p class="mt-0.5 text-xs text-slate-400">
          实时监控服务器负载、资源占用、网络吞吐与三网丢包延迟状态。
        </p>
      </div>

      <!-- Controls -->
      <div class="flex flex-wrap items-center gap-2">
        <button
          type="button"
          class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-xs font-medium transition"
          :class="
            showGlobe
              ? 'border-[#7cff4d]/50 bg-[#7cff4d]/15 text-[#7cff4d]'
              : 'border-white/10 bg-white/5 text-slate-300 hover:border-white/20'
          "
          @click="emit('update:showGlobe', !showGlobe)"
        >
          <Globe2 class="h-3.5 w-3.5" />
          <span>{{ showGlobe ? '隐藏地球' : '显示地球' }}</span>
        </button>

        <!-- Custom Dark Sort Dropdown -->
        <div ref="dropdownRef" class="relative">
          <button
            type="button"
            class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-xs font-medium transition"
            :class="
              sortOpen
                ? 'border-[#7cff4d]/50 bg-[#121922] text-white'
                : 'border-white/10 bg-white/5 text-slate-200 hover:border-white/20'
            "
            @click.stop="sortOpen = !sortOpen"
          >
            <ArrowUpDown class="h-3.5 w-3.5 text-[#7cff4d]" />
            <span>{{ currentSortLabel }}</span>
            <ChevronDown
              class="h-3.5 w-3.5 text-slate-400 transition-transform"
              :class="{ 'rotate-180': sortOpen }"
            />
          </button>

          <div
            v-if="sortOpen"
            class="absolute right-0 z-40 mt-1.5 w-36 overflow-hidden rounded-xl border border-white/12 p-1 shadow-2xl backdrop-blur-md"
            style="background-color: var(--bg-popover)"
          >
            <button
              v-for="opt in sortOptions"
              :key="opt.value"
              type="button"
              class="flex w-full cursor-pointer items-center justify-between rounded-lg px-2.5 py-1.5 text-left text-xs transition"
              :class="
                sortBy === opt.value
                  ? 'bg-[#7cff4d]/15 font-medium text-[#7cff4d]'
                  : 'text-slate-200 hover:bg-white/8 hover:text-white'
              "
              @click="selectSort(opt.value)"
            >
              <span>{{ opt.label }}</span>
              <Check v-if="sortBy === opt.value" class="h-3.5 w-3.5 text-[#7cff4d]" />
            </button>
          </div>
        </div>

        <button
          type="button"
          class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-white/10 bg-white/5 px-2.5 py-1.5 text-xs text-slate-300 transition hover:border-white/20"
          @click="emit('update:compact', !compact)"
        >
          <Rows3 v-if="!compact" class="h-3.5 w-3.5" />
          <LayoutGrid v-else class="h-3.5 w-3.5" />
          <span>{{ compact ? '标准卡片' : '紧凑模式' }}</span>
        </button>
      </div>
    </div>

    <!-- Group Tabs -->
    <div class="flex flex-wrap gap-2">
      <button
        v-for="g in groups"
        :key="g"
        type="button"
        class="cursor-pointer rounded-lg border px-4 py-1.5 text-xs font-medium transition"
        :class="
          selectedGroup === g
            ? 'border-[#7cff4d]/45 bg-[#7cff4d]/15 text-[#7cff4d]'
            : 'border-white/8 bg-white/[0.03] text-slate-400 hover:border-white/15 hover:text-slate-200'
        "
        @click="emit('update:selectedGroup', g)"
      >
        {{ g }}
      </button>
    </div>

    <!-- Country Pills -->
    <div class="flex flex-wrap items-center gap-2">
      <button
        type="button"
        class="inline-flex cursor-pointer items-center gap-1.5 rounded-full border px-3 py-1 text-xs transition"
        :class="
          selectedCountry === 'ALL'
            ? 'border-[#7cff4d]/45 bg-[#7cff4d]/12 text-[#7cff4d]'
            : 'border-white/8 bg-white/[0.03] text-slate-400 hover:border-white/15'
        "
        @click="emit('update:selectedCountry', 'ALL')"
      >
        <span>全部地区</span>
      </button>
      <button
        v-for="c in countries"
        :key="c.code"
        type="button"
        class="inline-flex cursor-pointer items-center gap-1.5 rounded-full border px-3 py-1 text-xs transition"
        :class="
          selectedCountry === c.code
            ? 'border-[#7cff4d]/45 bg-[#7cff4d]/12 text-white'
            : 'border-white/8 bg-white/[0.03] text-slate-300 hover:border-white/15'
        "
        @click="emit('update:selectedCountry', selectedCountry === c.code ? 'ALL' : c.code)"
      >
        <CountryFlag :code="c.code" :size="14" />
        <span class="font-mono uppercase">{{ c.code }}</span>
        <span class="rounded-full bg-white/10 px-1.5 py-0.2 font-mono text-[10px] text-slate-300">
          {{ c.count }}
        </span>
      </button>
    </div>
  </div>
</template>
