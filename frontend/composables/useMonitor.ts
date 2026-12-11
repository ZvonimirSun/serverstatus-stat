import type {
  BandwidthPoint,
  HistoryPoint,
  HistoryResponse,
  NodeSnapshot,
  PingBucket,
  SiteConfig,
  SnapshotResponse,
} from '~/types/monitor'

const DEFAULT_CONFIG: SiteConfig = {
  siteTitle: 'Monitor - ServerStatus',
  siteSubtitle: '全站服务器运行健康，系统资源与网络指标持续监控中。',
  greetingName: 'Guest',
  matrixText: 'STAT',
  apiBase: '',
  upstreamStatsUrl: 'https://tz.ovooo.cc/json/stats.json',
  liveIntervalMs: 1000,
  statSyncIntervalMs: 15000,
  showAssetCard: true,
  assetHiddenText: '保密',
  globe: {
    hubNode: 'tz',
    autoRotateSpeed: 0.0018,
  },
  nodes: {},
}

export function useMonitor() {
  const config = ref<SiteConfig>(DEFAULT_CONFIG)
  const snapshot = ref<SnapshotResponse | null>(null)
  const liveConnected = ref(false)
  const statConnected = ref(false)
  const errorMsg = ref<string | null>(null)

  // Persistent historical ping buckets fetched from serverstatus-stat backend
  const backendBuckets = new Map<string, PingBucket[]>()
  // Local fallback buffers (used when backend has few buckets yet or is offline)
  const localPingMap = new Map<string, PingBucket[]>()
  const localHistoryMap = new Map<string, HistoryPoint[]>()
  const localBwRing: BandwidthPoint[] = []

  let liveTimer: ReturnType<typeof setInterval> | null = null
  let statTimer: ReturnType<typeof setInterval> | null = null
  let liveInFlight = false

  const apiUrl = (path: string) => {
    const base = (config.value.apiBase || '').replace(/\/+$/, '')
    return `${base}${path}`
  }

  async function loadConfig() {
    try {
      const res = await fetch('/site-config.json', { cache: 'no-store' })
      if (res.ok) {
        const json = await res.json()
        config.value = {
          ...DEFAULT_CONFIG,
          ...json,
          globe: { ...DEFAULT_CONFIG.globe, ...(json.globe || {}) },
          nodes: { ...(json.nodes || {}) },
        }
        if (config.value.siteTitle) {
          document.title = config.value.siteTitle
        }
      }
    } catch {
      // keep defaults
    }
  }

  function convertUpstreamToSnapshot(raw: any): SnapshotResponse {
    const fetchedAt = Math.floor(Date.now() / 1000)
    const servers: any[] = Array.isArray(raw?.servers) ? raw.servers : []

    let onlineNodes = 0
    let totalTcp = 0
    let totalUdp = 0
    let totalProcess = 0
    let totalRx = 0
    let totalTx = 0
    let sumCt = 0
    let sumCu = 0
    let sumCm = 0
    let sumCpu = 0
    let sumMemPct = 0

    const nodes: NodeSnapshot[] = servers.map((s) => {
      const online = Boolean(s.online4 || s.online6)
      if (online) {
        onlineNodes++
        totalTcp += s.tcp_count || 0
        totalUdp += s.udp_count || 0
        totalProcess += s.process_count || 0
        totalRx += s.network_rx || 0
        totalTx += s.network_tx || 0
        sumCt += s.ping_189 || 0
        sumCu += s.ping_10010 || 0
        sumCm += s.ping_10086 || 0
        sumCpu += s.cpu || 0
        if (s.memory_total > 0) {
          sumMemPct += (s.memory_used / s.memory_total) * 100
        }
      }

      const bucket: PingBucket = {
        ts: fetchedAt,
        ct_ms: s.time_189 || 0,
        ct_loss: s.ping_189 || 0,
        cu_ms: s.time_10010 || 0,
        cu_loss: s.ping_10010 || 0,
        cm_ms: s.time_10086 || 0,
        cm_loss: s.ping_10086 || 0,
        online,
      }

      // Sample local ping ring every ~5s so slots represent meaningful time span
      const localList = localPingMap.get(s.name) || []
      const lastLocal = localList[localList.length - 1]
      if (!lastLocal || fetchedAt - lastLocal.ts >= 5) {
        localList.push(bucket)
        if (localList.length > 24) localList.shift()
        localPingMap.set(s.name, localList)
      }

      // Sample local history fallback every ~5s
      const hList = localHistoryMap.get(s.name) || []
      const lastH = hList[hList.length - 1]
      if (!lastH || fetchedAt - lastH.ts >= 5) {
        hList.push({
          ts: fetchedAt,
          cpu: s.cpu || 0,
          mem_used: s.memory_used || 0,
          mem_total: s.memory_total || 0,
          hdd_used: s.hdd_used || 0,
          hdd_total: s.hdd_total || 0,
          load_1: s.load_1 || 0,
          rx: s.network_rx || 0,
          tx: s.network_tx || 0,
          ct_ms: s.time_189 || 0,
          ct_loss: s.ping_189 || 0,
          cu_ms: s.time_10010 || 0,
          cu_loss: s.ping_10010 || 0,
          cm_ms: s.time_10086 || 0,
          cm_loss: s.ping_10086 || 0,
          online,
        })
        if (hList.length > 180) hList.shift()
        localHistoryMap.set(s.name, hList)
      }

      let os = ''
      for (const part of String(s.labels || '').split(';')) {
        const t = part.trim()
        if (t.startsWith('os=')) os = t.slice(3).trim().toLowerCase()
      }

      // Prefer SQLite historical buckets from backend once available, fallback to local ring
      const dbBuckets = backendBuckets.get(s.name)
      const pingBuckets =
        dbBuckets && dbBuckets.length >= 2 ? [...dbBuckets] : [...localList]

      return {
        name: s.name || '',
        alias: s.alias || s.name || '',
        type: s.type || '',
        location: String(s.location || '').toLowerCase(),
        gid: s.gid || 'default',
        os,
        labels: s.labels || '',
        weight: s.weight || 0,
        online,
        online4: Boolean(s.online4),
        online6: Boolean(s.online6),
        vnstat: Boolean(s.vnstat),
        uptime: s.uptime || '-',
        latest_ts: s.latest_ts || fetchedAt,
        cpu: s.cpu || 0,
        load_1: s.load_1 || 0,
        load_5: s.load_5 || 0,
        load_15: s.load_15 || 0,
        memory_used: s.memory_used || 0,
        memory_total: s.memory_total || 0,
        swap_used: s.swap_used || 0,
        swap_total: s.swap_total || 0,
        hdd_used: s.hdd_used || 0,
        hdd_total: s.hdd_total || 0,
        tcp_count: s.tcp_count || 0,
        udp_count: s.udp_count || 0,
        process_count: s.process_count || 0,
        thread_count: s.thread_count || 0,
        network_rx: s.network_rx || 0,
        network_tx: s.network_tx || 0,
        network_in: s.network_in || 0,
        network_out: s.network_out || 0,
        last_network_in: s.last_network_in || 0,
        last_network_out: s.last_network_out || 0,
        ct_ms: s.time_189 || 0,
        ct_loss: s.ping_189 || 0,
        cu_ms: s.time_10010 || 0,
        cu_loss: s.ping_10010 || 0,
        cm_ms: s.time_10086 || 0,
        cm_loss: s.ping_10086 || 0,
        ping_buckets: pingBuckets,
      }
    })

    localBwRing.push({ ts: fetchedAt, rx: totalRx, tx: totalTx })
    if (localBwRing.length > 30) localBwRing.shift()

    const denom = Math.max(onlineNodes, 1)
    const avgCt = Math.round((sumCt / denom) * 10) / 10
    const avgCu = Math.round((sumCu / denom) * 10) / 10
    const avgCm = Math.round((sumCm / denom) * 10) / 10

    return {
      updated: raw?.updated || fetchedAt,
      fetched_at: fetchedAt,
      overview: {
        total_nodes: servers.length,
        online_nodes: onlineNodes,
        offline_nodes: Math.max(0, servers.length - onlineNodes),
        online_rate: servers.length ? Math.round((onlineNodes / servers.length) * 1000) / 10 : 0,
        total_tcp: totalTcp,
        total_udp: totalUdp,
        total_conn: totalTcp + totalUdp,
        total_process: totalProcess,
        total_rx: totalRx,
        total_tx: totalTx,
        total_bandwidth: totalRx + totalTx,
        avg_ct_loss: avgCt,
        avg_cu_loss: avgCu,
        avg_cm_loss: avgCm,
        avg_loss: Math.round(((avgCt + avgCu + avgCm) / 3) * 10) / 10,
        avg_cpu: Math.round((sumCpu / denom) * 10) / 10,
        avg_mem_percent: Math.round((sumMemPct / denom) * 10) / 10,
        bandwidth_history: [...localBwRing],
      },
      nodes,
    }
  }

  /**
   * 1s real-time fetch directly from ServerStatus-Rust stats.json
   */
  async function fetchLiveOnce() {
    if (liveInFlight) return
    liveInFlight = true
    try {
      const url = config.value.upstreamStatsUrl || 'https://tz.ovooo.cc/json/stats.json'
      const res = await fetch(url, { cache: 'no-store' })
      if (!res.ok) throw new Error(`HTTP ${res.status}`)
      const raw = await res.json()
      snapshot.value = convertUpstreamToSnapshot(raw)
      liveConnected.value = true
      errorMsg.value = null
    } catch (e: any) {
      liveConnected.value = false
      if (!snapshot.value) {
        errorMsg.value = `无法直连实时源 stats.json: ${e.message}`
      }
    } finally {
      liveInFlight = false
    }
  }

  /**
   * Periodic background sync of SQLite historical ping buckets from serverstatus-stat
   */
  async function syncHistoricalBuckets() {
    try {
      const res = await fetch(apiUrl('/api/buckets'), { cache: 'no-store' })
      if (!res.ok) {
        statConnected.value = false
        return
      }
      const data = await res.json()
      const map = data?.buckets || {}
      for (const [name, list] of Object.entries(map)) {
        if (Array.isArray(list)) {
          backendBuckets.set(name, list as PingBucket[])
        }
      }
      statConnected.value = true
    } catch {
      statConnected.value = false
    }
  }

  async function connect() {
    await loadConfig()

    // Start 1s live monitoring immediately (decoupled from stat backend)
    fetchLiveOnce()
    liveTimer = setInterval(fetchLiveOnce, Math.max(500, config.value.liveIntervalMs || 1000))

    // Start periodic historical bucket sync from serverstatus-stat backend
    syncHistoricalBuckets()
    statTimer = setInterval(
      syncHistoricalBuckets,
      Math.max(5000, config.value.statSyncIntervalMs || 15000),
    )
  }

  async function fetchNodeHistory(name: string, range: string): Promise<HistoryResponse> {
    if (statConnected.value) {
      try {
        const res = await fetch(
          apiUrl(`/api/nodes/${encodeURIComponent(name)}/history?range=${encodeURIComponent(range)}`),
        )
        if (res.ok) {
          return await res.json()
        }
      } catch {
        // fallback below
      }
    }
    return {
      name,
      range,
      resolution_secs: 5,
      points: [...(localHistoryMap.get(name) || [])],
    }
  }

  function disconnect() {
    if (liveTimer) {
      clearInterval(liveTimer)
      liveTimer = null
    }
    if (statTimer) {
      clearInterval(statTimer)
      statTimer = null
    }
  }

  return {
    config,
    snapshot,
    liveConnected,
    statConnected,
    errorMsg,
    connect,
    disconnect,
    fetchNodeHistory,
  }
}
