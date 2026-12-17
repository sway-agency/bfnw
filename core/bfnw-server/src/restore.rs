use rusqlite::OptionalExtension;
use bfnw_core::{Block, ChainState, VerifyingKey};

use crate::chain::Chain;
use crate::db::Db;
use crate::error::ServerError;
use crate::server_key::ServerSigner;

const SEED_KEY: &str = "server_seed";

pub fn chain(db: &Db) -> Result<Chain, ServerError> {
    let mut state = ChainState::default();
    for bytes in stored_blocks(db)? {
        state.apply(&Block::from_bytes(&bytes)?)?;
    }
    let mut chain = Chain::new(state, ServerSigner::from_seed(server_seed(db)?));
    for (device_id, key) in stored_validators(db)? {
        if let Ok(key) = VerifyingKey::ml_dsa_65(&key) {
            chain.add_validator(device_id, key);
        }
    }
    Ok(chain)
}

fn stored_blocks(db: &Db) -> Result<Vec<Vec<u8>>, ServerError> {
    db.with(|connection| {
        let mut statement = connection.prepare("SELECT bytes FROM blocks ORDER BY height")?;
        let rows = statement.query_map([], |row| row.get(0))?;
        rows.collect()
    })
}

fn stored_validators(db: &Db) -> Result<Vec<(String, Vec<u8>)>, ServerError> {
    db.with(|connection| {
        let mut statement = connection.prepare("SELECT device_id, validator_key FROM devices")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect()
    })
}

fn server_seed(db: &Db) -> Result<[u8; 32], ServerError> {
    let stored: Option<Vec<u8>> = db.with(|connection| {
        connection
            .query_row("SELECT value FROM kv WHERE key = ?1", [SEED_KEY], |row| {
                row.get(0)
            })
            .optional()
    })?;
    if let Some(seed) = stored.and_then(|seed| <[u8; 32]>::try_from(seed).ok()) {
        return Ok(seed);
    }
    let seed = ServerSigner::random_seed()?;
    db.with(|connection| {
        connection.execute(
            "INSERT OR REPLACE INTO kv (key, value) VALUES (?1, ?2)",
            (SEED_KEY, &seed[..]),
        )
    })?;
    Ok(seed)
}
