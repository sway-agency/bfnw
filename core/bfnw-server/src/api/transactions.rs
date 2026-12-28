use std::time::Instant;

use axum::Json;
use axum::extract::State;
use bfnw_core::{AccountId, SignedTransaction};
use serde::{Deserialize, Serialize};

use crate::api::bytes::{decode, hex};
use crate::api::error::ApiError;
use crate::clock::{micros_since, now_ms};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct SubmitRequest {
    transaction: String,
    device_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SubmitResponse {
    hash: String,
    status: &'static str,
    reason: Option<String>,
    check_us: u64,
}

pub async fn handle(
    State(state): State<AppState>,
    Json(request): Json<SubmitRequest>,
) -> Result<Json<SubmitResponse>, ApiError> {
    let bytes = decode("transaction", &request.transaction)?;
    let signed =
        SignedTransaction::from_bytes(&bytes).map_err(|error| ApiError::invalid(&error))?;
    let start = Instant::now();
    let outcome = state.chain()?.submit(signed.clone());
    let check_us = micros_since(start);
    let (status, reason) = match outcome {
        Ok(()) => ("pending", None),
        Err(error) => ("rejected", Some(error.to_string())),
    };
    let transaction = signed.transaction();
    let hash = signed.hash();
    state.db.with(|connection| {
        connection.execute(
            "INSERT OR IGNORE INTO transactions (hash, sender, recipient, amount, nonce, size_bytes,
                submitted_by, received_at_ms, check_us, status, reject_reason)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            rusqlite::params![
                &hash[..],
                hex(AccountId::from_key(&transaction.sender).as_bytes()),
                hex(transaction.recipient.as_bytes()),
                transaction.amount.units(),
                transaction.nonce,
                bytes.len(),
                request.device_id,
                now_ms(),
                check_us,
                status,
                reason,
            ],
        )
    })?;
    Ok(Json(SubmitResponse {
        hash: hex(&hash),
        status,
        reason,
        check_us,
    }))
}
