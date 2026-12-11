import { LAND_BITS, LAND_H, LAND_W } from './globeLand'

export interface GeoCoord {
  lat: number
  lng: number
  label: string
}

export const COUNTRY_FALLBACK_COORDS: Record<string, GeoCoord> = {
  cn: { lat: 31.23, lng: 121.47, label: 'China' },
  hk: { lat: 22.32, lng: 114.17, label: 'Hong Kong' },
  tw: { lat: 25.03, lng: 121.56, label: 'Taiwan' },
  jp: { lat: 35.68, lng: 139.65, label: 'Japan' },
  kr: { lat: 37.57, lng: 126.98, label: 'Korea' },
  sg: { lat: 1.35, lng: 103.82, label: 'Singapore' },
  us: { lat: 34.05, lng: -118.24, label: 'United States' },
  ca: { lat: 43.65, lng: -79.38, label: 'Canada' },
  de: { lat: 50.11, lng: 8.68, label: 'Germany' },
  gb: { lat: 51.51, lng: -0.13, label: 'United Kingdom' },
  uk: { lat: 51.51, lng: -0.13, label: 'United Kingdom' },
  fr: { lat: 48.86, lng: 2.35, label: 'France' },
  nl: { lat: 52.37, lng: 4.9, label: 'Netherlands' },
  es: { lat: 40.42, lng: -3.7, label: 'Spain' },
  ru: { lat: 55.76, lng: 37.62, label: 'Russia' },
  au: { lat: -33.87, lng: 151.21, label: 'Australia' },
  in: { lat: 19.08, lng: 72.88, label: 'India' },
}

let cachedLandBytes: Uint8Array | null = null

function getLandBytes(): Uint8Array {
  if (cachedLandBytes) return cachedLandBytes
  const bin = atob(LAND_BITS)
  const arr = new Uint8Array(bin.length)
  for (let i = 0; i < bin.length; i++) {
    arr[i] = bin.charCodeAt(i)
  }
  cachedLandBytes = arr
  return arr
}

export function isLand(lat: number, lng: number): boolean {
  const bytes = getLandBytes()
  const row = Math.max(0, Math.min(LAND_H - 1, Math.floor(90 - lat)))
  const col = Math.max(0, Math.min(LAND_W - 1, Math.floor(lng + 180)))
  const bitIndex = row * LAND_W + col
  const byteIndex = bitIndex >> 3
  const mask = 0x80 >> (bitIndex & 7)
  return (bytes[byteIndex] & mask) !== 0
}

export interface SphereDot {
  x: number
  y: number
  z: number
}

/**
 * Generates high-density Fibonacci sphere land dots from Natural Earth 1:110m bitmask.
 */
export function generateGlobeDots(samples = 11500): SphereDot[] {
  const dots: SphereDot[] = []
  const goldenRatio = (1 + Math.sqrt(5)) / 2
  for (let i = 0; i < samples; i++) {
    const theta = (2 * Math.PI * i) / goldenRatio
    const phi = Math.acos(1 - (2 * (i + 0.5)) / samples)
    const lat = 90 - (phi * 180) / Math.PI
    const lng = ((((theta * 180) / Math.PI) % 360) + 540) % 360 - 180
    if (!isLand(lat, lng)) continue
    const latRad = (lat * Math.PI) / 180
    const lngRad = (lng * Math.PI) / 180
    dots.push({
      x: Math.cos(latRad) * Math.sin(lngRad),
      y: Math.sin(latRad),
      z: Math.cos(latRad) * Math.cos(lngRad),
    })
  }
  return dots
}

export function latLngToVec3(lat: number, lng: number): { x: number; y: number; z: number } {
  const latRad = (lat * Math.PI) / 180
  const lngRad = (lng * Math.PI) / 180
  return {
    x: Math.cos(latRad) * Math.sin(lngRad),
    y: Math.sin(latRad),
    z: Math.cos(latRad) * Math.cos(lngRad),
  }
}
