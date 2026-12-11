use serde::{Deserialize, Serialize};

/// Raw payload returned by ServerStatus-Rust `/json/stats.json`
#[derive(Debug, Clone, Deserialize)]
pub struct UpstreamStats {
    #[serde(default)]
    pub updated: i64,
    #[serde(default)]
    pub servers: Vec<UpstreamServer>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UpstreamServer {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub alias: String,
    #[serde(rename = "type", default)]
    pub server_type: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub notify: bool,
    #[serde(default)]
    pub vnstat: bool,
    #[serde(default)]
    pub online4: bool,
    #[serde(default)]
    pub online6: bool,
    #[serde(default)]
    pub uptime: String,
    #[serde(default)]
    pub load_1: f64,
    #[serde(default)]
    pub load_5: f64,
    #[serde(default)]
    pub load_15: f64,
    /// China Unicom packet loss (%)
    #[serde(default)]
    pub ping_10010: f64,
    /// China Telecom packet loss (%)
    #[serde(default)]
    pub ping_189: f64,
    /// China Mobile packet loss (%)
    #[serde(default)]
    pub ping_10086: f64,
    /// China Unicom latency (ms)
    #[serde(default)]
    pub time_10010: f64,
    /// China Telecom latency (ms)
    #[serde(default)]
    pub time_189: f64,
    /// China Mobile latency (ms)
    #[serde(default)]
    pub time_10086: f64,
    #[serde(default)]
    pub tcp_count: u64,
    #[serde(default)]
    pub udp_count: u64,
    #[serde(default)]
    pub process_count: u64,
    #[serde(default)]
    pub thread_count: u64,
    #[serde(default)]
    pub network_rx: u64,
    #[serde(default)]
    pub network_tx: u64,
    #[serde(default)]
    pub network_in: u64,
    #[serde(default)]
    pub network_out: u64,
    #[serde(default)]
    pub last_network_in: u64,
    #[serde(default)]
    pub last_network_out: u64,
    #[serde(default)]
    pub cpu: f64,
    #[serde(default)]
    pub memory_total: u64,
    #[serde(default)]
    pub memory_used: u64,
    #[serde(default)]
    pub swap_total: u64,
    #[serde(default)]
    pub swap_used: u64,
    #[serde(default)]
    pub hdd_total: u64,
    #[serde(default)]
    pub hdd_used: u64,
    #[serde(default)]
    pub labels: String,
    #[serde(default)]
    pub custom: String,
    #[serde(default)]
    pub gid: String,
    #[serde(default)]
    pub weight: i64,
    #[serde(default)]
    pub latest_ts: i64,
}

impl UpstreamServer {
    pub fn is_online(&self) -> bool {
        self.online4 || self.online6
    }

    pub fn parsed_os(&self) -> String {
        for part in self.labels.split(';') {
            let trimmed = part.trim();
            if let Some(val) = trimmed.strip_prefix("os=") {
                return val.trim().to_lowercase();
            }
        }
        String::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingBucket {
    pub ts: i64,
    pub ct_ms: f64,
    pub ct_loss: f64,
    pub cu_ms: f64,
    pub cu_loss: f64,
    pub cm_ms: f64,
    pub cm_loss: f64,
    pub online: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct NodeSnapshot {
    pub name: String,
    pub alias: String,
    #[serde(rename = "type")]
    pub server_type: String,
    pub location: String,
    pub gid: String,
    pub os: String,
    pub labels: String,
    pub weight: i64,
    pub online: bool,
    pub online4: bool,
    pub online6: bool,
    pub vnstat: bool,
    pub uptime: String,
    pub latest_ts: i64,
    pub cpu: f64,
    pub load_1: f64,
    pub load_5: f64,
    pub load_15: f64,
    pub memory_used: u64,
    pub memory_total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub hdd_used: u64,
    pub hdd_total: u64,
    pub tcp_count: u64,
    pub udp_count: u64,
    pub process_count: u64,
    pub thread_count: u64,
    pub network_rx: u64,
    pub network_tx: u64,
    pub network_in: u64,
    pub network_out: u64,
    pub last_network_in: u64,
    pub last_network_out: u64,
    pub ct_ms: f64,
    pub ct_loss: f64,
    pub cu_ms: f64,
    pub cu_loss: f64,
    pub cm_ms: f64,
    pub cm_loss: f64,
    pub ping_buckets: Vec<PingBucket>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BandwidthPoint {
    pub ts: i64,
    pub rx: u64,
    pub tx: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct OverviewStats {
    pub total_nodes: usize,
    pub online_nodes: usize,
    pub offline_nodes: usize,
    pub online_rate: f64,
    pub total_tcp: u64,
    pub total_udp: u64,
    pub total_conn: u64,
    pub total_process: u64,
    pub total_rx: u64,
    pub total_tx: u64,
    pub total_bandwidth: u64,
    pub avg_ct_loss: f64,
    pub avg_cu_loss: f64,
    pub avg_cm_loss: f64,
    pub avg_loss: f64,
    pub avg_cpu: f64,
    pub avg_mem_percent: f64,
    pub bandwidth_history: Vec<BandwidthPoint>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SnapshotResponse {
    pub updated: i64,
    pub fetched_at: i64,
    pub overview: OverviewStats,
    pub nodes: Vec<NodeSnapshot>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HistoryPoint {
    pub ts: i64,
    pub cpu: f64,
    pub mem_used: u64,
    pub mem_total: u64,
    pub hdd_used: u64,
    pub hdd_total: u64,
    pub load_1: f64,
    pub rx: u64,
    pub tx: u64,
    pub ct_ms: f64,
    pub ct_loss: f64,
    pub cu_ms: f64,
    pub cu_loss: f64,
    pub cm_ms: f64,
    pub cm_loss: f64,
    pub online: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct HistoryResponse {
    pub name: String,
    pub range: String,
    pub resolution_secs: i64,
    pub points: Vec<HistoryPoint>,
}
