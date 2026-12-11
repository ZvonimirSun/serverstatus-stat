use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub upstream_url: String,
    pub poll_interval_secs: u64,
    pub raw_write_interval_secs: u64,
    pub db_path: String,
    pub retention_raw_hours: i64,
    pub retention_rollup_days: i64,
    pub bind_addr: String,
    pub static_dir: Option<String>,
    pub cors_origin: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            upstream_url: env::var("STAT_UPSTREAM_URL")
                .unwrap_or_else(|_| "https://tz.ovooo.cc/json/stats.json".to_string()),
            poll_interval_secs: env_u64("STAT_POLL_INTERVAL", 15).max(5),
            raw_write_interval_secs: env_u64("STAT_RAW_WRITE_INTERVAL", 15).max(5),
            db_path: env::var("STAT_DB_PATH").unwrap_or_else(|_| "./data/stat.db".to_string()),
            retention_raw_hours: env_i64("STAT_RETENTION_RAW_HOURS", 48).max(1),
            retention_rollup_days: env_i64("STAT_RETENTION_ROLLUP_DAYS", 30).max(1),
            bind_addr: env::var("STAT_BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string()),
            static_dir: env::var("STAT_STATIC_DIR")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            cors_origin: env::var("STAT_CORS_ORIGIN").unwrap_or_else(|_| "*".to_string()),
        }
    }
}

fn env_u64(key: &str, default: u64) -> u64 {
    env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn env_i64(key: &str, default: i64) -> i64 {
    env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}
