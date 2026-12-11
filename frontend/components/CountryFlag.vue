<script setup lang="ts">
const props = defineProps<{
  code: string
  size?: number
}>()

const cc = computed(() => (props.code || '').trim().toLowerCase())
const px = computed(() => props.size || 16)
</script>

<template>
  <span
    class="inline-flex shrink-0 items-center justify-center overflow-hidden rounded-full ring-1 ring-white/15"
    :style="{ width: `${px}px`, height: `${px}px` }"
  >
    <!-- CN -->
    <svg v-if="cc === 'cn'" viewBox="0 0 24 24" class="h-full w-full">
      <rect width="24" height="24" fill="#de2910" />
      <polygon points="7,5 7.9,7.6 10.6,7.6 8.4,9.2 9.2,11.8 7,10.2 4.8,11.8 5.6,9.2 3.4,7.6 6.1,7.6" fill="#ffde00" />
      <circle cx="12.5" cy="5.5" r="0.9" fill="#ffde00" />
      <circle cx="14" cy="7.8" r="0.9" fill="#ffde00" />
      <circle cx="13.8" cy="10.6" r="0.9" fill="#ffde00" />
      <circle cx="12.2" cy="12.6" r="0.9" fill="#ffde00" />
    </svg>
    <!-- DE -->
    <svg v-else-if="cc === 'de'" viewBox="0 0 24 24" class="h-full w-full">
      <rect y="0" width="24" height="8" fill="#111111" />
      <rect y="8" width="24" height="8" fill="#dd0000" />
      <rect y="16" width="24" height="8" fill="#ffce00" />
    </svg>
    <!-- JP -->
    <svg v-else-if="cc === 'jp'" viewBox="0 0 24 24" class="h-full w-full">
      <rect width="24" height="24" fill="#ffffff" />
      <circle cx="12" cy="12" r="5.5" fill="#bc002d" />
    </svg>
    <!-- US -->
    <svg v-else-if="cc === 'us'" viewBox="0 0 24 24" class="h-full w-full">
      <rect width="24" height="24" fill="#ffffff" />
      <rect y="0" width="24" height="2.4" fill="#b22234" />
      <rect y="4.8" width="24" height="2.4" fill="#b22234" />
      <rect y="9.6" width="24" height="2.4" fill="#b22234" />
      <rect y="14.4" width="24" height="2.4" fill="#b22234" />
      <rect y="19.2" width="24" height="2.4" fill="#b22234" />
      <rect width="11.5" height="12" fill="#3c3b6e" />
      <circle cx="3" cy="3" r="0.8" fill="#fff" />
      <circle cx="6" cy="3" r="0.8" fill="#fff" />
      <circle cx="9" cy="3" r="0.8" fill="#fff" />
      <circle cx="4.5" cy="6" r="0.8" fill="#fff" />
      <circle cx="7.5" cy="6" r="0.8" fill="#fff" />
      <circle cx="3" cy="9" r="0.8" fill="#fff" />
      <circle cx="6" cy="9" r="0.8" fill="#fff" />
      <circle cx="9" cy="9" r="0.8" fill="#fff" />
    </svg>
    <!-- KR -->
    <svg v-else-if="cc === 'kr'" viewBox="0 0 24 24" class="h-full w-full">
      <rect width="24" height="24" fill="#ffffff" />
      <path d="M12,7 A5,5 0 0,1 12,17 A2.5,2.5 0 0,1 12,12 A2.5,2.5 0 0,0 12,7 Z" fill="#cd2e3a" />
      <path d="M12,17 A5,5 0 0,1 12,7 A2.5,2.5 0 0,1 12,12 A2.5,2.5 0 0,0 12,17 Z" fill="#0047a0" />
    </svg>
    <!-- SG -->
    <svg v-else-if="cc === 'sg'" viewBox="0 0 24 24" class="h-full w-full">
      <rect y="0" width="24" height="12" fill="#ef3340" />
      <rect y="12" width="24" height="12" fill="#ffffff" />
      <circle cx="7.5" cy="6.2" r="3.2" fill="#ffffff" />
      <circle cx="8.8" cy="6.2" r="2.7" fill="#ef3340" />
    </svg>
    <!-- HK -->
    <svg v-else-if="cc === 'hk'" viewBox="0 0 24 24" class="h-full w-full">
      <rect width="24" height="24" fill="#de2910" />
      <circle cx="12" cy="12" r="4.2" fill="#ffffff" fill-opacity="0.92" />
      <circle cx="12" cy="12" r="1.4" fill="#de2910" />
    </svg>
    <!-- GB / UK -->
    <svg v-else-if="cc === 'gb' || cc === 'uk'" viewBox="0 0 24 24" class="h-full w-full">
      <rect width="24" height="24" fill="#012169" />
      <path d="M0,0 L24,24 M24,0 L0,24" stroke="#ffffff" stroke-width="4" />
      <path d="M0,0 L24,24 M24,0 L0,24" stroke="#c8102e" stroke-width="2" />
      <path d="M12,0 V24 M0,12 H24" stroke="#ffffff" stroke-width="5.5" />
      <path d="M12,0 V24 M0,12 H24" stroke="#c8102e" stroke-width="3.2" />
    </svg>
    <!-- FR -->
    <svg v-else-if="cc === 'fr'" viewBox="0 0 24 24" class="h-full w-full">
      <rect x="0" width="8" height="24" fill="#002395" />
      <rect x="8" width="8" height="24" fill="#ffffff" />
      <rect x="16" width="8" height="24" fill="#ed2939" />
    </svg>
    <!-- ES -->
    <svg v-else-if="cc === 'es'" viewBox="0 0 24 24" class="h-full w-full">
      <rect y="0" width="24" height="6" fill="#aa151b" />
      <rect y="6" width="24" height="12" fill="#f1bf00" />
      <rect y="18" width="24" height="6" fill="#aa151b" />
    </svg>
    <!-- NL -->
    <svg v-else-if="cc === 'nl'" viewBox="0 0 24 24" class="h-full w-full">
      <rect y="0" width="24" height="8" fill="#ae1c28" />
      <rect y="8" width="24" height="8" fill="#ffffff" />
      <rect y="16" width="24" height="8" fill="#21468b" />
    </svg>
    <!-- Fallback -->
    <span
      v-else
      class="flex h-full w-full items-center justify-center bg-slate-800 font-mono text-[8px] font-bold text-slate-300 uppercase"
    >
      {{ cc.slice(0, 2) || 'GL' }}
    </span>
  </span>
</template>
