<script setup lang="ts">
import type { NodeMetaOverride, NodeSnapshot } from '~/types/monitor'
import {
  COUNTRY_FALLBACK_COORDS,
  generateGlobeDots,
  latLngToVec3,
  type SphereDot,
} from '~/utils/geo'

const props = defineProps<{
  nodes: NodeSnapshot[]
  nodeOverrides: Record<string, NodeMetaOverride>
  hubNode?: string
  autoRotateSpeed?: number
  selectedNode?: string | null
  isDark?: boolean
}>()

const emit = defineEmits<{
  (e: 'select', name: string): void
}>()

const canvasRef = ref<HTMLCanvasElement | null>(null)
let dots: SphereDot[] = []

// Default angle showing East Asia -> Pacific -> North America & Europe edge
let rotY = -2.35
let rotX = 0.42
let velY = 0
let dragging = false
let dragMoved = false
let lastX = 0
let lastY = 0
let rafId = 0

interface ProjectedPin {
  name: string
  label: string
  x: number
  y: number
  z: number
  online: boolean
  isHub: boolean
  boxX: number
  boxY: number
  boxW: number
  boxH: number
}

let hitPins: ProjectedPin[] = []

function getNodeCoord(node: NodeSnapshot) {
  const ov = props.nodeOverrides[node.name]
  if (ov && typeof ov.lat === 'number' && typeof ov.lng === 'number') {
    return { lat: ov.lat, lng: ov.lng, city: ov.city || node.alias }
  }
  const fb = COUNTRY_FALLBACK_COORDS[node.location] || { lat: 31.23, lng: 121.47, label: '' }
  return { lat: fb.lat, lng: fb.lng, city: node.alias }
}

function project(v: { x: number; y: number; z: number }, cx: number, cy: number, r: number) {
  const cosY = Math.cos(rotY)
  const sinY = Math.sin(rotY)
  const x1 = v.x * cosY + v.z * sinY
  const z1 = -v.x * sinY + v.z * cosY

  const cosX = Math.cos(rotX)
  const sinX = Math.sin(rotX)
  const y2 = v.y * cosX - z1 * sinX
  const z2 = v.y * sinX + z1 * cosX

  return {
    x: cx + x1 * r,
    y: cy - y2 * r,
    z: z2,
  }
}

function renderFrame(time: number) {
  const canvas = canvasRef.value
  if (!canvas) return
  const ctx = canvas.getContext('2d')
  if (!ctx) return

  const dpr = Math.min(window.devicePixelRatio || 1, 2)
  const w = canvas.clientWidth
  const h = canvas.clientHeight
  if (w === 0 || h === 0) {
    rafId = requestAnimationFrame(renderFrame)
    return
  }
  if (canvas.width !== w * dpr || canvas.height !== h * dpr) {
    canvas.width = w * dpr
    canvas.height = h * dpr
  }
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
  ctx.clearRect(0, 0, w, h)

  if (!dragging) {
    rotY += (props.autoRotateSpeed ?? 0.0018) + velY
    velY *= 0.93
  }

  const cx = w * 0.5
  const cy = h * 0.5
  const r = Math.min(w, h) * 0.42
  const dark = props.isDark !== false

  // 1. Tight outer atmospheric glow hugging the sphere edge
  const outerGlow = ctx.createRadialGradient(cx, cy, r * 0.92, cx, cy, r * 1.12)
  outerGlow.addColorStop(0, dark ? 'rgba(124, 255, 77, 0.36)' : 'rgba(56, 168, 24, 0.24)')
  outerGlow.addColorStop(0.45, dark ? 'rgba(124, 255, 77, 0.14)' : 'rgba(56, 168, 24, 0.09)')
  outerGlow.addColorStop(1, 'rgba(56, 168, 24, 0)')
  ctx.fillStyle = outerGlow
  ctx.beginPath()
  ctx.arc(cx, cy, r * 1.12, 0, Math.PI * 2)
  ctx.fill()

  // 2. Globe body with subtle inner Fresnel rim
  const bodyGrad = ctx.createRadialGradient(cx - r * 0.22, cy - r * 0.22, r * 0.08, cx, cy, r)
  if (dark) {
    bodyGrad.addColorStop(0, '#0f1813')
    bodyGrad.addColorStop(0.72, '#080e0a')
    bodyGrad.addColorStop(0.92, '#0f2614')
    bodyGrad.addColorStop(1, '#265c21')
  } else {
    bodyGrad.addColorStop(0, '#ffffff')
    bodyGrad.addColorStop(0.75, '#f2f7f3')
    bodyGrad.addColorStop(0.94, '#dcf2dc')
    bodyGrad.addColorStop(1, '#9be096')
  }
  ctx.fillStyle = bodyGrad
  ctx.beginPath()
  ctx.arc(cx, cy, r, 0, Math.PI * 2)
  ctx.fill()

  ctx.save()
  ctx.beginPath()
  ctx.arc(cx, cy, r, 0, Math.PI * 2)
  ctx.clip()

  // 3. Draw high-density Natural Earth land dots
  for (let i = 0; i < dots.length; i++) {
    const d = dots[i]
    const p = project(d, cx, cy, r)
    if (p.z < -0.05) continue
    const depth = Math.max(0, Math.min(1, (p.z + 0.05) / 1.05))
    const alpha = 0.18 + Math.pow(depth, 0.75) * 0.8
    const radius = 0.85 + depth * 0.95
    ctx.fillStyle = dark
      ? `rgba(226, 240, 232, ${alpha.toFixed(2)})`
      : `rgba(30, 64, 42, ${(alpha * 0.72).toFixed(2)})`
    ctx.beginPath()
    ctx.arc(p.x, p.y, radius, 0, Math.PI * 2)
    ctx.fill()
  }

  // 4. Inner rim highlight
  const innerRim = ctx.createRadialGradient(cx, cy, r * 0.84, cx, cy, r)
  innerRim.addColorStop(0, 'rgba(124, 255, 77, 0)')
  innerRim.addColorStop(0.78, dark ? 'rgba(124, 255, 77, 0.08)' : 'rgba(56, 168, 24, 0.06)')
  innerRim.addColorStop(1, dark ? 'rgba(124, 255, 77, 0.52)' : 'rgba(56, 168, 24, 0.35)')
  ctx.fillStyle = innerRim
  ctx.beginPath()
  ctx.arc(cx, cy, r, 0, Math.PI * 2)
  ctx.fill()

  ctx.restore()

  // Sharp rim stroke
  ctx.strokeStyle = dark ? 'rgba(124, 255, 77, 0.78)' : 'rgba(56, 168, 24, 0.65)'
  ctx.lineWidth = 1.4
  ctx.beginPath()
  ctx.arc(cx, cy, r, 0, Math.PI * 2)
  ctx.stroke()

  // 5. Project server pins & draw glowing arcs from hub node
  const pins: ProjectedPin[] = []
  let hubVec: { x: number; y: number; z: number } | null = null

  const hubName = props.hubNode || props.nodes[0]?.name || ''

  for (const node of props.nodes) {
    const coord = getNodeCoord(node)
    const vec = latLngToVec3(coord.lat, coord.lng)
    const p = project(vec, cx, cy, r)
    const isHub = Boolean(hubName) && node.name === hubName
    if (isHub) hubVec = vec
    pins.push({
      name: node.name,
      label: node.alias || node.name,
      x: p.x,
      y: p.y,
      z: p.z,
      online: node.online,
      isHub,
      boxX: 0,
      boxY: 0,
      boxW: 0,
      boxH: 0,
    })
  }

  if (hubVec) {
    for (const node of props.nodes) {
      if (hubName && node.name === hubName) continue
      const coord = getNodeCoord(node)
      const targetVec = latLngToVec3(coord.lat, coord.lng)
      const dist = Math.hypot(
        hubVec.x - targetVec.x,
        hubVec.y - targetVec.y,
        hubVec.z - targetVec.z,
      )
      if (dist < 0.05) continue

      ctx.beginPath()
      let started = false
      const steps = 34
      for (let s = 0; s <= steps; s++) {
        const t = s / steps
        const mx = hubVec.x * (1 - t) + targetVec.x * t
        const my = hubVec.y * (1 - t) + targetVec.y * t
        const mz = hubVec.z * (1 - t) + targetVec.z * t
        const len = Math.hypot(mx, my, mz) || 1
        const lift = 1 + Math.sin(t * Math.PI) * Math.min(0.24, dist * 0.16)
        const pt = project(
          { x: (mx / len) * lift, y: (my / len) * lift, z: (mz / len) * lift },
          cx,
          cy,
          r,
        )
        if (pt.z > -0.05) {
          if (!started) {
            ctx.moveTo(pt.x, pt.y)
            started = true
          } else {
            ctx.lineTo(pt.x, pt.y)
          }
        }
      }
      ctx.strokeStyle = 'rgba(124, 255, 77, 0.55)'
      ctx.lineWidth = 1.35
      ctx.stroke()
    }
  }

  // 6. Render visible markers + dark pill labels with vertical anti-overlap
  const visiblePins = pins.filter((p) => p.z > 0.02).sort((a, b) => a.y - b.y)
  const pulse = (Math.sin(time * 0.0045) + 1) * 0.5
  const placedLabels: { x: number; y: number; w: number; h: number }[] = []

  ctx.font = '600 11px Inter, system-ui, sans-serif'

  for (const pin of visiblePins) {
    const isSelected = props.selectedNode === pin.name
    const color = pin.online ? '#7cff4d' : '#ef4444'

    // Glowing beacon halo
    const haloGrad = ctx.createRadialGradient(pin.x, pin.y, 1, pin.x, pin.y, 12 + pulse * 6)
    haloGrad.addColorStop(0, pin.online ? 'rgba(124, 255, 77, 0.85)' : 'rgba(239, 68, 68, 0.85)')
    haloGrad.addColorStop(0.45, pin.online ? 'rgba(124, 255, 77, 0.25)' : 'rgba(239, 68, 68, 0.25)')
    haloGrad.addColorStop(1, 'rgba(124, 255, 77, 0)')
    ctx.fillStyle = haloGrad
    ctx.beginPath()
    ctx.arc(pin.x, pin.y, 12 + pulse * 6, 0, Math.PI * 2)
    ctx.fill()

    // Core dot
    ctx.beginPath()
    ctx.arc(pin.x, pin.y, isSelected ? 4.2 : 3.2, 0, Math.PI * 2)
    ctx.fillStyle = color
    ctx.fill()

    // Label pill
    const textW = ctx.measureText(pin.label).width
    const boxW = textW + 20
    const boxH = 20
    const goLeft = pin.x > cx + 10
    let lx = goLeft ? pin.x - boxW - 14 : pin.x + 14
    lx = Math.max(8, Math.min(w - boxW - 8, lx))
    let ly = pin.y - boxH / 2

    for (const prev of placedLabels) {
      if (
        lx < prev.x + prev.w + 4 &&
        lx + boxW + 4 > prev.x &&
        ly < prev.y + prev.h + 4 &&
        ly + boxH + 4 > prev.y
      ) {
        ly = prev.y + prev.h + 5
      }
    }
    placedLabels.push({ x: lx, y: ly, w: boxW, h: boxH })
    pin.boxX = lx
    pin.boxY = ly
    pin.boxW = boxW
    pin.boxH = boxH

    // Leader line
    ctx.strokeStyle = isSelected
      ? dark
        ? 'rgba(124,255,77,0.9)'
        : 'rgba(56,168,24,0.9)'
      : dark
        ? 'rgba(124,255,77,0.45)'
        : 'rgba(56,168,24,0.5)'
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(pin.x, pin.y)
    ctx.lineTo(goLeft ? lx + boxW : lx, ly + boxH / 2)
    ctx.stroke()

    // Pill box
    ctx.fillStyle = dark
      ? isSelected
        ? 'rgba(18, 42, 20, 0.96)'
        : 'rgba(9, 13, 17, 0.9)'
      : isSelected
        ? 'rgba(236, 253, 240, 0.98)'
        : 'rgba(255, 255, 255, 0.94)'
    ctx.strokeStyle = isSelected
      ? dark
        ? 'rgba(124,255,77,0.95)'
        : 'rgba(56,168,24,0.9)'
      : dark
        ? 'rgba(124,255,77,0.38)'
        : 'rgba(56,168,24,0.42)'
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.roundRect(lx, ly, boxW, boxH, 5)
    ctx.fill()
    ctx.stroke()

    // Green dot inside pill
    ctx.fillStyle = pin.online ? (dark ? '#7cff4d' : '#38a818') : '#ef4444'
    ctx.beginPath()
    ctx.arc(lx + 7.5, ly + boxH / 2, 2.5, 0, Math.PI * 2)
    ctx.fill()

    // Label text
    ctx.fillStyle = dark ? '#f1f5f9' : '#0f172a'
    ctx.fillText(pin.label, lx + 14, ly + 13.8)
  }

  hitPins = visiblePins
  rafId = requestAnimationFrame(renderFrame)
}

function onPointerDown(e: PointerEvent) {
  e.preventDefault()
  e.stopPropagation()
  dragging = true
  dragMoved = false
  lastX = e.clientX
  lastY = e.clientY
  velY = 0
  ;(e.currentTarget as HTMLElement)?.setPointerCapture?.(e.pointerId)
}

function onPointerMove(e: PointerEvent) {
  if (!dragging) return
  e.preventDefault()
  e.stopPropagation()
  const dx = e.clientX - lastX
  const dy = e.clientY - lastY
  if (Math.abs(dx) > 2 || Math.abs(dy) > 2) dragMoved = true
  lastX = e.clientX
  lastY = e.clientY
  rotY += dx * 0.0065
  rotX = Math.max(-0.95, Math.min(0.95, rotX + dy * 0.0055))
  velY = dx * 0.0018
}

function onPointerUp(e: PointerEvent) {
  if (!dragging) return
  dragging = false
  if (dragMoved) return
  const canvas = canvasRef.value
  if (!canvas) return
  const rect = canvas.getBoundingClientRect()
  const mx = e.clientX - rect.left
  const my = e.clientY - rect.top
  for (const pin of hitPins) {
    const inPin = Math.hypot(mx - pin.x, my - pin.y) < 18
    const inBox =
      mx >= pin.boxX &&
      mx <= pin.boxX + pin.boxW &&
      my >= pin.boxY &&
      my <= pin.boxY + pin.boxH
    if (inPin || inBox) {
      emit('select', pin.name)
      break
    }
  }
}

onMounted(() => {
  dots = generateGlobeDots(11500)
  rafId = requestAnimationFrame(renderFrame)
})

onBeforeUnmount(() => {
  cancelAnimationFrame(rafId)
})
</script>

<template>
  <canvas
    ref="canvasRef"
    class="h-full w-full touch-none cursor-grab select-none active:cursor-grabbing"
    style="touch-action: none"
    @pointerdown="onPointerDown"
    @pointermove="onPointerMove"
    @pointerup="onPointerUp"
    @pointercancel="dragging = false"
    @touchstart.prevent.stop
    @touchmove.prevent.stop
  />
</template>
