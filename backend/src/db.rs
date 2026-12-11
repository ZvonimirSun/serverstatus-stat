use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use rusqlite::{Connection, params};

use crate::models::{HistoryPoint, HistoryResponse, PingBucket, UpstreamServer};

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: &str) -> Result<Self> {
        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .with_context(|| format!("failed to create db directory {:?}", parent))?;
            }
        }

        let conn = Connection::open(path)
            .with_context(|| format!("failed to open sqlite db at {}", path))?;

        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA busy_timeout = 5000;
            PRAGMA temp_store = MEMORY;

            CREATE TABLE IF NOT EXISTS metrics_raw (
                ts            INTEGER NOT NULL,
                name          TEXT    NOT NULL,
                online        INTEGER NOT NULL,
                cpu           REAL    NOT NULL,
                mem_used      INTEGER NOT NULL,
                mem_total     INTEGER NOT NULL,
                hdd_used      INTEGER NOT NULL,
                hdd_total     INTEGER NOT NULL,
                load_1        REAL    NOT NULL,
                tcp_count     INTEGER NOT NULL,
                udp_count     INTEGER NOT NULL,
                process_count INTEGER NOT NULL,
                rx            INTEGER NOT NULL,
                tx            INTEGER NOT NULL,
                net_in        INTEGER NOT NULL,
                net_out       INTEGER NOT NULL,
                ct_ms         REAL    NOT NULL,
                ct_loss       REAL    NOT NULL,
                cu_ms         REAL    NOT NULL,
                cu_loss       REAL    NOT NULL,
                cm_ms         REAL    NOT NULL,
                cm_loss       REAL    NOT NULL,
                PRIMARY KEY (name, ts)
            ) WITHOUT ROWID;

            CREATE INDEX IF NOT EXISTS idx_metrics_raw_ts ON metrics_raw (ts);

            CREATE TABLE IF NOT EXISTS metrics_rollup (
                bucket_ts     INTEGER NOT NULL,
                name          TEXT    NOT NULL,
                online_ratio  REAL    NOT NULL,
                cpu           REAL    NOT NULL,
                mem_used      INTEGER NOT NULL,
                mem_total     INTEGER NOT NULL,
                hdd_used      INTEGER NOT NULL,
                hdd_total     INTEGER NOT NULL,
                load_1        REAL    NOT NULL,
                rx            INTEGER NOT NULL,
                tx            INTEGER NOT NULL,
                ct_ms         REAL    NOT NULL,
                ct_loss       REAL    NOT NULL,
                cu_ms         REAL    NOT NULL,
                cu_loss       REAL    NOT NULL,
                cm_ms         REAL    NOT NULL,
                cm_loss       REAL    NOT NULL,
                samples       INTEGER NOT NULL,
                PRIMARY KEY (name, bucket_ts)
            ) WITHOUT ROWID;

            CREATE INDEX IF NOT EXISTS idx_metrics_rollup_ts ON metrics_rollup (bucket_ts);
            ",
        )?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn insert_raw_batch(&self, ts: i64, servers: &[UpstreamServer]) -> Result<()> {
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT OR REPLACE INTO metrics_raw (
                    ts, name, online, cpu, mem_used, mem_total, hdd_used, hdd_total,
                    load_1, tcp_count, udp_count, process_count, rx, tx, net_in, net_out,
                    ct_ms, ct_loss, cu_ms, cu_loss, cm_ms, cm_loss
                ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                    ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
                    ?17, ?18, ?19, ?20, ?21, ?22
                )",
            )?;

            for s in servers {
                stmt.execute(params![
                    ts,
                    s.name,
                    if s.is_online() { 1 } else { 0 },
                    s.cpu,
                    s.memory_used as i64,
                    s.memory_total as i64,
                    s.hdd_used as i64,
                    s.hdd_total as i64,
                    s.load_1,
                    s.tcp_count as i64,
                    s.udp_count as i64,
                    s.process_count as i64,
                    s.network_rx as i64,
                    s.network_tx as i64,
                    s.network_in as i64,
                    s.network_out as i64,
                    s.time_189,
                    s.ping_189,
                    s.time_10010,
                    s.ping_10010,
                    s.time_10086,
                    s.ping_10086,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Aggregate 5-minute buckets into `metrics_rollup` and prune expired records.
    pub fn rollup_and_prune(
        &self,
        now: i64,
        raw_retention_hours: i64,
        rollup_retention_days: i64,
    ) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let rollup_since = now - 3600; // re-aggregate last 1 hour safely

        conn.execute(
            "INSERT OR REPLACE INTO metrics_rollup (
                bucket_ts, name, online_ratio, cpu, mem_used, mem_total,
                hdd_used, hdd_total, load_1, rx, tx,
                ct_ms, ct_loss, cu_ms, cu_loss, cm_ms, cm_loss, samples
            )
            SELECT
                (ts / 300) * 300 AS bucket_ts,
                name,
                AVG(online),
                AVG(cpu),
                CAST(AVG(mem_used) AS INTEGER),
                CAST(MAX(mem_total) AS INTEGER),
                CAST(AVG(hdd_used) AS INTEGER),
                CAST(MAX(hdd_total) AS INTEGER),
                AVG(load_1),
                CAST(AVG(rx) AS INTEGER),
                CAST(AVG(tx) AS INTEGER),
                COALESCE(AVG(CASE WHEN ct_ms > 0 AND ct_ms < 1000 THEN ct_ms END), 0.0),
                AVG(ct_loss),
                COALESCE(AVG(CASE WHEN cu_ms > 0 AND cu_ms < 1000 THEN cu_ms END), 0.0),
                AVG(cu_loss),
                COALESCE(AVG(CASE WHEN cm_ms > 0 AND cm_ms < 1000 THEN cm_ms END), 0.0),
                AVG(cm_loss),
                COUNT(*)
            FROM metrics_raw
            WHERE ts >= ?1
            GROUP BY name, bucket_ts",
            params![rollup_since],
        )?;

        let raw_cutoff = now - raw_retention_hours * 3600;
        let rollup_cutoff = now - rollup_retention_days * 86400;

        conn.execute("DELETE FROM metrics_raw WHERE ts < ?1", params![raw_cutoff])?;
        conn.execute(
            "DELETE FROM metrics_rollup WHERE bucket_ts < ?1",
            params![rollup_cutoff],
        )?;

        Ok(())
    }

    /// Return recent ping buckets per node (default: last 24 one-minute buckets).
    pub fn get_recent_ping_buckets(
        &self,
        now: i64,
        bucket_secs: i64,
        limit: usize,
    ) -> Result<HashMap<String, Vec<PingBucket>>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let since = now - bucket_secs * (limit as i64);

        let mut stmt = conn.prepare(
            "SELECT
                name,
                (ts / ?1) * ?1 AS bts,
                COALESCE(AVG(CASE WHEN ct_ms > 0 AND ct_ms < 1000 THEN ct_ms END), 0.0),
                AVG(ct_loss),
                COALESCE(AVG(CASE WHEN cu_ms > 0 AND cu_ms < 1000 THEN cu_ms END), 0.0),
                AVG(cu_loss),
                COALESCE(AVG(CASE WHEN cm_ms > 0 AND cm_ms < 1000 THEN cm_ms END), 0.0),
                AVG(cm_loss),
                AVG(online)
            FROM metrics_raw
            WHERE ts >= ?2
            GROUP BY name, bts
            ORDER BY name ASC, bts ASC",
        )?;

        let rows = stmt.query_map(params![bucket_secs, since], |row| {
            Ok((
                row.get::<_, String>(0)?,
                PingBucket {
                    ts: row.get(1)?,
                    ct_ms: round1(row.get(2)?),
                    ct_loss: round1(row.get(3)?),
                    cu_ms: round1(row.get(4)?),
                    cu_loss: round1(row.get(5)?),
                    cm_ms: round1(row.get(6)?),
                    cm_loss: round1(row.get(7)?),
                    online: row.get::<_, f64>(8)? >= 0.5,
                },
            ))
        })?;

        let mut map: HashMap<String, Vec<PingBucket>> = HashMap::new();
        for item in rows {
            let (name, bucket) = item?;
            map.entry(name).or_default().push(bucket);
        }

        for list in map.values_mut() {
            if list.len() > limit {
                let start = list.len() - limit;
                *list = list.split_off(start);
            }
        }

        Ok(map)
    }

    pub fn get_node_history(&self, name: &str, range: &str, now: i64) -> Result<HistoryResponse> {
        let (since, bucket_secs, use_rollup) = match range {
            "1h" => (now - 3600, 15, false),
            "6h" => (now - 6 * 3600, 60, false),
            "24h" => (now - 24 * 3600, 300, false),
            "7d" => (now - 7 * 86400, 1800, true),
            "30d" => (now - 30 * 86400, 7200, true),
            _ => (now - 3600, 15, false),
        };

        let conn = self.conn.lock().expect("db mutex poisoned");
        let points = if use_rollup {
            let mut stmt = conn.prepare(
                "SELECT
                    (bucket_ts / ?1) * ?1 AS bts,
                    AVG(cpu),
                    CAST(AVG(mem_used) AS INTEGER),
                    CAST(MAX(mem_total) AS INTEGER),
                    CAST(AVG(hdd_used) AS INTEGER),
                    CAST(MAX(hdd_total) AS INTEGER),
                    AVG(load_1),
                    CAST(AVG(rx) AS INTEGER),
                    CAST(AVG(tx) AS INTEGER),
                    COALESCE(AVG(CASE WHEN ct_ms > 0 AND ct_ms < 1000 THEN ct_ms END), 0.0),
                    AVG(ct_loss),
                    COALESCE(AVG(CASE WHEN cu_ms > 0 AND cu_ms < 1000 THEN cu_ms END), 0.0),
                    AVG(cu_loss),
                    COALESCE(AVG(CASE WHEN cm_ms > 0 AND cm_ms < 1000 THEN cm_ms END), 0.0),
                    AVG(cm_loss),
                    AVG(online_ratio)
                FROM metrics_rollup
                WHERE name = ?2 AND bucket_ts >= ?3
                GROUP BY bts
                ORDER BY bts ASC",
            )?;
            let rows = stmt.query_map(params![bucket_secs, name, since], map_history_row)?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
        } else {
            let mut stmt = conn.prepare(
                "SELECT
                    (ts / ?1) * ?1 AS bts,
                    AVG(cpu),
                    CAST(AVG(mem_used) AS INTEGER),
                    CAST(MAX(mem_total) AS INTEGER),
                    CAST(AVG(hdd_used) AS INTEGER),
                    CAST(MAX(hdd_total) AS INTEGER),
                    AVG(load_1),
                    CAST(AVG(rx) AS INTEGER),
                    CAST(AVG(tx) AS INTEGER),
                    COALESCE(AVG(CASE WHEN ct_ms > 0 AND ct_ms < 1000 THEN ct_ms END), 0.0),
                    AVG(ct_loss),
                    COALESCE(AVG(CASE WHEN cu_ms > 0 AND cu_ms < 1000 THEN cu_ms END), 0.0),
                    AVG(cu_loss),
                    COALESCE(AVG(CASE WHEN cm_ms > 0 AND cm_ms < 1000 THEN cm_ms END), 0.0),
                    AVG(cm_loss),
                    AVG(online)
                FROM metrics_raw
                WHERE name = ?2 AND ts >= ?3
                GROUP BY bts
                ORDER BY bts ASC",
            )?;
            let rows = stmt.query_map(params![bucket_secs, name, since], map_history_row)?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
        };

        Ok(HistoryResponse {
            name: name.to_string(),
            range: range.to_string(),
            resolution_secs: bucket_secs,
            points,
        })
    }
}

fn map_history_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<HistoryPoint> {
    Ok(HistoryPoint {
        ts: row.get(0)?,
        cpu: round2(row.get(1)?),
        mem_used: row.get::<_, i64>(2)?.max(0) as u64,
        mem_total: row.get::<_, i64>(3)?.max(0) as u64,
        hdd_used: row.get::<_, i64>(4)?.max(0) as u64,
        hdd_total: row.get::<_, i64>(5)?.max(0) as u64,
        load_1: round2(row.get(6)?),
        rx: row.get::<_, i64>(7)?.max(0) as u64,
        tx: row.get::<_, i64>(8)?.max(0) as u64,
        ct_ms: round1(row.get(9)?),
        ct_loss: round1(row.get(10)?),
        cu_ms: round1(row.get(11)?),
        cu_loss: round1(row.get(12)?),
        cm_ms: round1(row.get(13)?),
        cm_loss: round1(row.get(14)?),
        online: row.get::<_, f64>(15)? >= 0.5,
    })
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
