use std::fs;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::time::interval;

use crate::clock::now_ms;
use crate::error::ServerError;
use crate::state::AppState;

pub async fn run(state: AppState) {
    let mut ticker = interval(Duration::from_millis(state.config.metrics_interval_ms));
    loop {
        ticker.tick().await;
        if let Err(error) = record(&state) {
            eprintln!("metrics failed: {error}");
        }
    }
}

fn record(state: &AppState) -> Result<(), ServerError> {
    let payload = snapshot(state)?.to_string();
    state.db.with(|connection| {
        connection.execute(
            "INSERT INTO server_metrics (ts_ms, payload) VALUES (?1, ?2)",
            (now_ms(), payload),
        )
    })?;
    Ok(())
}

pub fn snapshot(state: &AppState) -> Result<Value, ServerError> {
    let chain = state.chain()?;
    Ok(json!({
        "next_height": chain.state().next_height(),
        "mempool": chain.mempool_len(),
        "post_pool": chain.post_pool_len(),
        "validators": chain.validator_count(),
        "unfinalized_rounds": chain.unfinalized_rounds(),
        "uptime_s": state.started_at.elapsed().as_secs(),
        "db_bytes": file_size(&state.config.db_path),
        "wal_bytes": file_size(&format!("{}-wal", state.config.db_path)),
        "rss": proc_field("/proc/self/status", "VmRSS:"),
        "threads": proc_field("/proc/self/status", "Threads:"),
        "loadavg": fs::read_to_string("/proc/loadavg").ok().map(|text| text.trim().to_owned()),
        "meminfo_available": proc_field("/proc/meminfo", "MemAvailable:"),
    }))
}

fn file_size(path: &str) -> Option<u64> {
    fs::metadata(path).ok().map(|metadata| metadata.len())
}

fn proc_field(path: &str, field: &str) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let line = text.lines().find(|line| line.starts_with(field))?;
    Some(line.trim_start_matches(field).trim().to_owned())
}
