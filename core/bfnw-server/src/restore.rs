use bfnw_core::{AccountId, Amount, Block, ChainState, SignedPost, VerifyingKey};
use rusqlite::OptionalExtension;

use crate::chain::{Chain, Validator};
use crate::db::Db;
use crate::error::ServerError;
use crate::server_key::ServerSigner;

const SEED_KEY: &str = "server_seed";

pub fn chain(db: &Db, welcome: Amount) -> Result<Chain, ServerError> {
    let mut state = ChainState::default();
    for bytes in stored_blocks(db)? {
        state.apply(&Block::from_bytes(&bytes)?)?;
    }
    let mut chain = Chain::new(state, ServerSigner::from_seed(server_seed(db)?));
    for (device_id, wallet_key, validator_key) in stored_validators(db)? {
        let keys = (
            VerifyingKey::ml_dsa_65(&wallet_key),
            VerifyingKey::ml_dsa_65(&validator_key),
        );
        if let (Ok(wallet), Ok(key)) = keys {
            let account = AccountId::from_key(&wallet);
            chain.add_validator(device_id, Validator { key, account });
            if chain.state().next_height() == 0 {
                chain.queue_mint(account, welcome);
            }
        }
    }
    for bytes in uninscribed_posts(db)? {
        if let Ok(post) = SignedPost::from_bytes(&bytes) {
            chain.publish(post).ok();
        }
    }
    Ok(chain)
}

fn uninscribed_posts(db: &Db) -> Result<Vec<Vec<u8>>, ServerError> {
    db.with(|connection| {
        let mut statement = connection.prepare(
            "SELECT bytes FROM posts WHERE block_height IS NULL ORDER BY received_at_ms",
        )?;
        let rows = statement.query_map([], |row| row.get(0))?;
        rows.collect()
    })
}

fn stored_blocks(db: &Db) -> Result<Vec<Vec<u8>>, ServerError> {
    db.with(|connection| {
        let mut statement = connection.prepare("SELECT bytes FROM blocks ORDER BY height")?;
        let rows = statement.query_map([], |row| row.get(0))?;
        rows.collect()
    })
}

type StoredValidator = (String, Vec<u8>, Vec<u8>);

fn stored_validators(db: &Db) -> Result<Vec<StoredValidator>, ServerError> {
    db.with(|connection| {
        let mut statement =
            connection.prepare("SELECT device_id, wallet_key, validator_key FROM devices")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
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

#[cfg(test)]
mod tests;
