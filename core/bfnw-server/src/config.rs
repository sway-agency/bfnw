use std::env;
use std::str::FromStr;

use serde_json::{Value, json};

use crate::error::ServerError;

#[derive(Debug, Clone)]
pub struct Config {
    pub bind: String,
    pub local_bind: Option<String>,
    pub tls_dir: String,
    pub tls_hosts: Vec<String>,
    pub db_path: String,
    pub network_key: Option<String>,
    pub block_interval_ms: u64,
    pub committee_size: usize,
    pub faucet_units: u64,
    pub metrics_interval_ms: u64,
}

impl Config {
    pub fn from_env() -> Result<Self, ServerError> {
        Ok(Self {
            bind: text("BFNW_BIND", "0.0.0.0:8080"),
            local_bind: Some(text("BFNW_LOCAL_BIND", "127.0.0.1:8081"))
                .filter(|bind| !bind.is_empty()),
            tls_dir: text("BFNW_TLS_DIR", "tls"),
            tls_hosts: text("BFNW_TLS_HOSTS", "localhost")
                .split(',')
                .map(|host| host.trim().to_owned())
                .filter(|host| !host.is_empty())
                .collect(),
            db_path: text("BFNW_DB", "bfnw.db"),
            network_key: env::var("BFNW_NETWORK_KEY")
                .ok()
                .filter(|key| !key.is_empty()),
            block_interval_ms: number("BFNW_BLOCK_INTERVAL_MS", 2_000)?,
            committee_size: number("BFNW_COMMITTEE_SIZE", 3)?,
            faucet_units: number("BFNW_FAUCET_UNITS", 1_000)?,
            metrics_interval_ms: number("BFNW_METRICS_INTERVAL_MS", 30_000)?,
        })
    }

    pub fn describe(&self) -> Value {
        json!({
            "bind": self.bind,
            "local_bind": self.local_bind,
            "tls_hosts": self.tls_hosts,
            "db_path": self.db_path,
            "network_key_set": self.network_key.is_some(),
            "block_interval_ms": self.block_interval_ms,
            "committee_size": self.committee_size,
            "faucet_units": self.faucet_units,
            "metrics_interval_ms": self.metrics_interval_ms,
            "version": env!("CARGO_PKG_VERSION"),
        })
    }
}

fn text(name: &str, default: &str) -> String {
    env::var(name).unwrap_or_else(|_| default.to_owned())
}

fn number<T: FromStr>(name: &str, default: T) -> Result<T, ServerError> {
    match env::var(name) {
        Ok(value) => value
            .parse()
            .map_err(|_| ServerError::Config(format!("{name}={value}"))),
        Err(_) => Ok(default),
    }
}
