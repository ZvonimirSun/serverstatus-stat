export interface PingBucket {
  ts: number
  ct_ms: number
  ct_loss: number
  cu_ms: number
  cu_loss: number
  cm_ms: number
  cm_loss: number
  online: boolean
}

export interface NodeSnapshot {
  name: string
  alias: string
  type: string
  location: string
  gid: string
  os: string
  labels: string
  weight: number
  online: boolean
  online4: boolean
  online6: boolean
  vnstat: boolean
  uptime: string
  latest_ts: number
  cpu: number
  load_1: number
  load_5: number
  load_15: number
  memory_used: number // KiB
  memory_total: number // KiB
  swap_used: number // KiB
  swap_total: number // KiB
  hdd_used: number // MiB
  hdd_total: number // MiB
  tcp_count: number
  udp_count: number
  process_count: number
  thread_count: number
  network_rx: number // B/s
  network_tx: number // B/s
  network_in: number // Bytes
  network_out: number // Bytes
  last_network_in: number // Bytes
  last_network_out: number // Bytes
  ct_ms: number
  ct_loss: number
  cu_ms: number
  cu_loss: number
  cm_ms: number
  cm_loss: number
  ping_buckets: PingBucket[]
}

export interface BandwidthPoint {
  ts: number
  rx: number
  tx: number
}

export interface OverviewStats {
  total_nodes: number
  online_nodes: number
  offline_nodes: number
  online_rate: number
  total_tcp: number
  total_udp: number
  total_conn: number
  total_process: number
  total_rx: number
  total_tx: number
  total_bandwidth: number
  avg_ct_loss: number
  avg_cu_loss: number
  avg_cm_loss: number
  avg_loss: number
  avg_cpu: number
  avg_mem_percent: number
  bandwidth_history: BandwidthPoint[]
}

export interface SnapshotResponse {
  updated: number
  fetched_at: number
  overview: OverviewStats
  nodes: NodeSnapshot[]
}

export interface HistoryPoint {
  ts: number
  cpu: number
  mem_used: number
  mem_total: number
  hdd_used: number
  hdd_total: number
  load_1: number
  rx: number
  tx: number
  ct_ms: number
  ct_loss: number
  cu_ms: number
  cu_loss: number
  cm_ms: number
  cm_loss: number
  online: boolean
}

export interface HistoryResponse {
  name: string
  range: string
  resolution_secs: number
  points: HistoryPoint[]
}

export interface NodeMetaOverride {
  city?: string
  lat?: number
  lng?: number
  group?: string
  cpuCores?: number
  trafficLimitGb?: number
  expireAt?: string
  price?: string
}

export interface SiteConfig {
  siteTitle: string
  siteSubtitle: string
  greetingName: string
  matrixText: string
  apiBase: string
  upstreamStatsUrl: string
  liveIntervalMs: number
  statSyncIntervalMs: number
  showAssetCard: boolean
  assetHiddenText: string
  globe: {
    hubNode?: string
    autoRotateSpeed?: number
  }
  nodes: Record<string, NodeMetaOverride>
}
