export function formatBytes(bytes: number, decimals = 2): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 B'
  const k = 1024
  const units = ['B', 'KB', 'MB', 'GB', 'TB', 'PB']
  const i = Math.min(Math.floor(Math.log(bytes) / Math.log(k)), units.length - 1)
  const val = bytes / Math.pow(k, i)
  return `${val.toFixed(val >= 100 ? 0 : val >= 10 ? 1 : decimals)} ${units[i]}`
}

export function formatSpeed(bytesPerSec: number): string {
  if (!Number.isFinite(bytesPerSec) || bytesPerSec <= 0) return '0 B/s'
  const k = 1024
  const units = ['B/s', 'KB/s', 'MB/s', 'GB/s']
  const i = Math.min(Math.floor(Math.log(bytesPerSec) / Math.log(k)), units.length - 1)
  const val = bytesPerSec / Math.pow(k, i)
  return `${val.toFixed(val >= 100 ? 0 : val >= 10 ? 1 : 2)} ${units[i]}`
}

export function formatKiB(kib: number): string {
  return formatBytes(kib * 1024, 2)
}

export function formatMiB(mib: number): string {
  return formatBytes(mib * 1024 * 1024, 2)
}

export function formatNumber(n: number): string {
  return Math.round(n || 0).toLocaleString('en-US')
}

export function getGreeting(): string {
  const hour = new Date().getHours()
  if (hour < 6) return '凌晨好'
  if (hour < 12) return '早上好'
  if (hour < 14) return '中午好'
  if (hour < 18) return '下午好'
  return '晚上好'
}

export function daysUntil(dateStr?: string): number | null {
  if (!dateStr) return null
  const target = new Date(dateStr).getTime()
  if (Number.isNaN(target)) return null
  return Math.ceil((target - Date.now()) / 86400000)
}

export function formatTimeShort(tsSec: number): string {
  const d = new Date(tsSec * 1000)
  const hh = String(d.getHours()).padStart(2, '0')
  const mm = String(d.getMinutes()).padStart(2, '0')
  const ss = String(d.getSeconds()).padStart(2, '0')
  return `${hh}:${mm}:${ss}`
}

export function getLatencyColor(ms: number, loss: number): string {
  if (ms <= 0 && loss <= 0) return 'rgba(148, 163, 184, 0.24)'
  if (loss >= 15 || ms >= 400) return '#ef4444'
  if (loss >= 3 || ms >= 200) return '#facc15'
  return '#7cff4d'
}

export function getPercentTone(pct: number): string {
  if (pct >= 85) return '#ef4444'
  if (pct >= 65) return '#facc15'
  return '#7cff4d'
}
