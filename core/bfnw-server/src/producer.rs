use std::time::{Duration, Instant};

use rusqlite::Connection;
use serde_json::json;
use tokio::time::{MissedTickBehavior, interval};

use crate::chain::{Produced, SERVER_ID};
use crate::clock::{micros_since, now_ms};
use crate::db;
use crate::error::ServerError;
use crate::state::AppState;

pub async fn run(state: AppState) {
    let mut ticker = interval(Duration::from_millis(state.config.block_interval_ms));
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        ticker.tick().await;
        if let Err(error) = produce_once(&state) {
            eprintln!("block production failed: {error}");
            let _ = db::event(
                &state.db,
                "block_failed",
                &json!({ "error": error.to_string() }),
            );
        }
    }
}

fn produce_once(state: &AppState) -> Result<(), ServerError> {
    let start = Instant::now();
    let produced = state
        .chain()?
        .produce(now_ms(), state.config.committee_size)?;
    let build_us = micros_since(start);
    state
        .db
        .with(|connection| store(connection, &produced, build_us))
}

fn store(connection: &Connection, produced: &Produced, build_us: u64) -> rusqlite::Result<()> {
    let transaction = connection.unchecked_transaction()?;
    let block = &produced.block;
    let has_server_vote = produced.committee.iter().any(|member| member == SERVER_ID);
    let committee = serde_json::to_string(&produced.committee).unwrap_or_default();
    transaction.execute(
        "INSERT INTO blocks (height, hash, previous, bytes, size_bytes, tx_count, mint_count,
            proposed_at_ms, build_us, state_root, committee, quorum, votes, finalized_at_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        rusqlite::params![
            block.height,
            &produced.hash.as_bytes()[..],
            &block.previous.as_bytes()[..],
            produced.bytes,
            produced.bytes.len(),
            block.transactions.len(),
            block.mints.len(),
            block.timestamp_ms,
            build_us,
            &produced.state_root[..],
            committee,
            produced.quorum,
            usize::from(has_server_vote),
            produced.finalized.then_some(block.timestamp_ms),
        ],
    )?;
    for signed in &block.transactions {
        transaction.execute(
            "UPDATE transactions SET status = 'included', block_height = ?1, included_at_ms = ?2
             WHERE hash = ?3",
            (block.height, block.timestamp_ms, &signed.hash()[..]),
        )?;
    }
    if has_server_vote {
        transaction.execute(
            "INSERT INTO votes (height, validator, received_at_ms, latency_ms, outcome,
                verify_us, finalized_block)
             VALUES (?1, ?2, ?3, 0, 'counted', ?4, ?5)",
            (
                block.height,
                SERVER_ID,
                block.timestamp_ms,
                produced.server_sign_us,
                produced.finalized,
            ),
        )?;
    }
    transaction.commit()
}
