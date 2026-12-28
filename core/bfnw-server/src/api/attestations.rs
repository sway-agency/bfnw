use std::time::Instant;

use axum::Json;
use axum::extract::State;
use bfnw_core::Signature;
use serde::{Deserialize, Serialize};

use crate::api::bytes::decode;
use crate::api::error::ApiError;
use crate::clock::{micros_since, now_ms};
use crate::round::AttestationOutcome;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct AttestationRequest {
    device_id: String,
    height: u64,
    signature: String,
}

#[derive(Debug, Serialize)]
pub struct AttestationResponse {
    outcome: &'static str,
    block_finalized: bool,
    finalized_now: bool,
    latency_ms: Option<u64>,
    verify_us: u64,
}

pub async fn handle(
    State(state): State<AppState>,
    Json(request): Json<AttestationRequest>,
) -> Result<Json<AttestationResponse>, ApiError> {
    let bytes = decode("signature", &request.signature)?;
    let signature = Signature::ml_dsa_65(&bytes).map_err(|error| ApiError::invalid(&error))?;
    let now = now_ms();
    let start = Instant::now();
    let outcome = state
        .chain()?
        .attest(request.height, &request.device_id, &signature, now);
    let verify_us = micros_since(start);
    store(&state, &request, &outcome, now, verify_us)?;
    Ok(Json(AttestationResponse {
        outcome: outcome.label(),
        block_finalized: outcome.block_finalized,
        finalized_now: outcome.finalized_now(),
        latency_ms: outcome.latency_ms,
        verify_us,
    }))
}

fn store(
    state: &AppState,
    request: &AttestationRequest,
    outcome: &AttestationOutcome,
    now: u64,
    verify_us: u64,
) -> Result<(), ApiError> {
    state.db.with(|connection| {
        connection.execute(
            "INSERT INTO attestations (height, validator, received_at_ms, latency_ms, outcome,
                verify_us, finalized_block)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                request.height,
                request.device_id,
                now,
                outcome.latency_ms,
                outcome.label(),
                verify_us,
                outcome.block_finalized,
            ],
        )?;
        if outcome.counted() {
            connection.execute(
                "UPDATE blocks SET attestations = attestations + 1 WHERE height = ?1",
                [request.height],
            )?;
        }
        if outcome.finalized_now() {
            connection.execute(
                "UPDATE blocks SET finalized_at_ms = ?1 WHERE height = ?2",
                (now, request.height),
            )?;
        }
        Ok(())
    })?;
    Ok(())
}
