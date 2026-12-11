use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::sync::{RwLock, broadcast};
use tracing::{error, info, warn};

use crate::config::AppConfig;
use crate::db::Database;
use crate::models::{
    BandwidthPoint, NodeSnapshot, OverviewStats, PingBucket, SnapshotResponse, UpstreamStats,
};

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub latest: Arc<RwLock<Option<SnapshotResponse>>>,
    pub tx: broadcast::Sender<String>,
}

pub fn now_ts() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

pub fn spawn_poller(config: AppConfig, state: AppState) {
    info!(
        "poller started for {} (every {}s)",
        config.upstream_url, config.poll_interval_secs
    );

    tokio::spawn(async move {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .user_agent("serverstatus-stat/0.1")
            .build()
            .expect("failed to create reqwest client");

        let mut last_raw_write: i64 = 0;
        let mut last_rollup: i64 = 0;
        let mut bw_ring: VecDeque<BandwidthPoint> = VecDeque::with_capacity(32);
        let mut live_ping_ring: HashMap<String, VecDeque<PingBucket>> = HashMap::new();

        let mut interval = tokio::time::interval(Duration::from_secs(config.poll_interval_secs));

        loop {
            interval.tick().await;
            let fetched_at = now_ts();

            match client.get(&config.upstream_url).send().await {
                Ok(resp) if resp.status().is_success() => match resp.json::<UpstreamStats>().await {
                    Ok(upstream) => {
                        // Persist raw batch periodically (and immediately on first fetch)
                        if fetched_at - last_raw_write >= config.raw_write_interval_secs as i64 {
                            let db = state.db.clone();
                            let servers_clone = upstream.servers.clone();
                            let write_res = tokio::task::spawn_blocking(move || {
                                db.insert_raw_batch(fetched_at, &servers_clone)
                            })
                            .await;

                            match write_res {
                                Ok(Ok(())) => {
                                    last_raw_write = fetched_at;
                                }
                                Ok(Err(e)) => error!("failed to write raw metrics: {e:#}"),
                                Err(e) => error!("db task join error: {e:#}"),
                            }
                        }

                        // Rollup & prune every 5 minutes
                        if fetched_at - last_rollup >= 300 {
                            let db = state.db.clone();
                            let raw_h = config.retention_raw_hours;
                            let rollup_d = config.retention_rollup_days;
                            let rollup_res = tokio::task::spawn_blocking(move || {
                                db.rollup_and_prune(fetched_at, raw_h, rollup_d)
                            })
                            .await;

                            match rollup_res {
                                Ok(Ok(())) => {
                                    last_rollup = fetched_at;
                                }
                                Ok(Err(e)) => error!("failed to rollup/prune metrics: {e:#}"),
                                Err(e) => error!("rollup task join error: {e:#}"),
                            }
                        }

                        // Update live ring buffers so UI has immediate samples right after startup
                        for s in &upstream.servers {
                            let entry = live_ping_ring
                                .entry(s.name.clone())
                                .or_insert_with(|| VecDeque::with_capacity(28));
                            if entry.len() >= 24 {
                                entry.pop_front();
                            }
                            entry.push_back(PingBucket {
                                ts: fetched_at,
                                ct_ms: s.time_189,
                                ct_loss: s.ping_189,
                                cu_ms: s.time_10010,
                                cu_loss: s.ping_10010,
                                cm_ms: s.time_10086,
                                cm_loss: s.ping_10086,
                                online: s.is_online(),
                            });
                        }

                        // Query 1-minute buckets from SQLite; fallback to live ring when warming up
                        let db = state.db.clone();
                        let db_buckets = tokio::task::spawn_blocking(move || {
                            db.get_recent_ping_buckets(fetched_at, 60, 24)
                        })
                        .await
                        .ok()
                        .and_then(|r| r.ok())
                        .unwrap_or_default();

                        let snapshot = build_snapshot(
                            upstream,
                            fetched_at,
                            &db_buckets,
                            &live_ping_ring,
                            &mut bw_ring,
                        );

                        if let Ok(json) = serde_json::to_string(&snapshot) {
                            let _ = state.tx.send(json);
                        }

                        {
                            let mut guard = state.latest.write().await;
                            *guard = Some(snapshot);
                        }
                    }
                    Err(e) => warn!("failed to parse upstream json: {e:#}"),
                },
                Ok(resp) => warn!("upstream returned HTTP {}", resp.status()),
                Err(e) => warn!("failed to fetch upstream {}: {e:#}", config.upstream_url),
            }
        }
    });
}

fn build_snapshot(
    upstream: UpstreamStats,
    fetched_at: i64,
    db_buckets: &HashMap<String, Vec<PingBucket>>,
    live_ping_ring: &HashMap<String, VecDeque<PingBucket>>,
    bw_ring: &mut VecDeque<BandwidthPoint>,
) -> SnapshotResponse {
    let total_nodes = upstream.servers.len();
    let mut online_nodes = 0usize;
    let mut total_tcp = 0u64;
    let mut total_udp = 0u64;
    let mut total_process = 0u64;
    let mut total_rx = 0u64;
    let mut total_tx = 0u64;

    let mut sum_ct_loss = 0.0f64;
    let mut sum_cu_loss = 0.0f64;
    let mut sum_cm_loss = 0.0f64;
    let mut sum_cpu = 0.0f64;
    let mut sum_mem_pct = 0.0f64;

    let mut nodes = Vec::with_capacity(total_nodes);

    for s in upstream.servers {
        let online = s.is_online();
        if online {
            online_nodes += 1;
            total_tcp += s.tcp_count;
            total_udp += s.udp_count;
            total_process += s.process_count;
            total_rx += s.network_rx;
            total_tx += s.network_tx;
            sum_ct_loss += s.ping_189;
            sum_cu_loss += s.ping_10010;
            sum_cm_loss += s.ping_10086;
            sum_cpu += s.cpu;
            if s.memory_total > 0 {
                sum_mem_pct += (s.memory_used as f64 / s.memory_total as f64) * 100.0;
            }
        }

        let db_list = db_buckets.get(&s.name);
        let ping_buckets = match db_list {
            Some(list) if list.len() >= 6 => list.clone(),
            _ => live_ping_ring
                .get(&s.name)
                .map(|dq| dq.iter().cloned().collect())
                .unwrap_or_default(),
        };

        let os = s.parsed_os();
        nodes.push(NodeSnapshot {
            name: s.name,
            alias: s.alias,
            server_type: s.server_type,
            location: s.location.to_lowercase(),
            gid: s.gid,
            os,
            labels: s.labels,
            weight: s.weight,
            online,
            online4: s.online4,
            online6: s.online6,
            vnstat: s.vnstat,
            uptime: s.uptime,
            latest_ts: s.latest_ts,
            cpu: s.cpu,
            load_1: s.load_1,
            load_5: s.load_5,
            load_15: s.load_15,
            memory_used: s.memory_used,
            memory_total: s.memory_total,
            swap_used: s.swap_used,
            swap_total: s.swap_total,
            hdd_used: s.hdd_used,
            hdd_total: s.hdd_total,
            tcp_count: s.tcp_count,
            udp_count: s.udp_count,
            process_count: s.process_count,
            thread_count: s.thread_count,
            network_rx: s.network_rx,
            network_tx: s.network_tx,
            network_in: s.network_in,
            network_out: s.network_out,
            last_network_in: s.last_network_in,
            last_network_out: s.last_network_out,
            ct_ms: s.time_189,
            ct_loss: s.ping_189,
            cu_ms: s.time_10010,
            cu_loss: s.ping_10010,
            cm_ms: s.time_10086,
            cm_loss: s.ping_10086,
            ping_buckets,
        });
    }

    if bw_ring.len() >= 30 {
        bw_ring.pop_front();
    }
    bw_ring.push_back(BandwidthPoint {
        ts: fetched_at,
        rx: total_rx,
        tx: total_tx,
    });

    let online_f = online_nodes.max(1) as f64;
    let avg_ct_loss = round1(sum_ct_loss / online_f);
    let avg_cu_loss = round1(sum_cu_loss / online_f);
    let avg_cm_loss = round1(sum_cm_loss / online_f);
    let avg_loss = round1((avg_ct_loss + avg_cu_loss + avg_cm_loss) / 3.0);
    let online_rate = if total_nodes > 0 {
        round1((online_nodes as f64 / total_nodes as f64) * 100.0)
    } else {
        0.0
    };

    let overview = OverviewStats {
        total_nodes,
        online_nodes,
        offline_nodes: total_nodes.saturating_sub(online_nodes),
        online_rate,
        total_tcp,
        total_udp,
        total_conn: total_tcp + total_udp,
        total_process,
        total_rx,
        total_tx,
        total_bandwidth: total_rx + total_tx,
        avg_ct_loss,
        avg_cu_loss,
        avg_cm_loss,
        avg_loss,
        avg_cpu: round1(sum_cpu / online_f),
        avg_mem_percent: round1(sum_mem_pct / online_f),
        bandwidth_history: bw_ring.iter().cloned().collect(),
    };

    SnapshotResponse {
        updated: upstream.updated,
        fetched_at,
        overview,
        nodes,
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
