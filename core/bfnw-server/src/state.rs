use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use crate::chain::Chain;
use crate::config::Config;
use crate::db::Db;
use crate::error::ServerError;

#[derive(Debug, Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: Arc<Db>,
    pub started_at: Instant,
    chain: Arc<Mutex<Chain>>,
}

impl AppState {
    pub fn new(config: Config, db: Db, chain: Chain) -> Self {
        Self {
            config: Arc::new(config),
            db: Arc::new(db),
            started_at: Instant::now(),
            chain: Arc::new(Mutex::new(chain)),
        }
    }

    pub fn chain(&self) -> Result<MutexGuard<'_, Chain>, ServerError> {
        self.chain.lock().map_err(|_| ServerError::Poisoned)
    }
}
