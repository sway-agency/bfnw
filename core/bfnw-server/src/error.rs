use bfnw_core::{ChainError, DecodeError, LedgerError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("database: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("configuration: {0}")]
    Config(String),
    #[error("chain: {0}")]
    Chain(#[from] ChainError),
    #[error("decode: {0}")]
    Decode(#[from] DecodeError),
    #[error("ledger: {0}")]
    Ledger(#[from] LedgerError),
    #[error("signing failed")]
    Signing,
    #[error("randomness unavailable")]
    Randomness,
    #[error("a lock was poisoned")]
    Poisoned,
}
