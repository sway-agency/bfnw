mod transition;

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use bfnw_core::{AccountId, Signature, follow_decision_message, follow_message};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};

use crate::api::bytes::decode;
use crate::api::error::ApiError;
use crate::api::media::unhex;
use crate::api::social_auth::{self, SocialAccount};
use crate::state::AppState;

pub use transition::settle;
use transition::transition;

const NONE: u8 = 0;
const ACTIVE: u8 = 1;
const PENDING: u8 = 2;

#[derive(Debug, Deserialize)]
pub struct FollowRequest {
    followee: String,
    follows: bool,
    timestamp_ms: u64,
    signature: String,
}

#[derive(Debug, Deserialize)]
pub struct DecisionRequest {
    follower: String,
    accepts: bool,
    timestamp_ms: u64,
    signature: String,
}

#[derive(Debug, Serialize)]
pub struct FollowResponse {
    state: &'static str,
}

pub const fn state_label(state: Option<u8>) -> &'static str {
    match state {
        Some(ACTIVE) => "following",
        Some(PENDING) => "requested",
        _ => "none",
    }
}

pub async fn follow(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FollowRequest>,
) -> Result<Json<FollowResponse>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    if me.account == request.followee {
        return Err(ApiError::bad_request(
            "an account cannot follow itself".to_owned(),
        ));
    }
    let target_private: Option<bool> = state.db.with(|connection| {
        connection
            .query_row(
                "SELECT private FROM social_accounts WHERE account = ?1",
                [&request.followee],
                |row| row.get(0),
            )
            .optional()
    })?;
    let private = target_private.ok_or_else(|| ApiError::not_found("profile"))?;
    let message = follow_message(
        &account(&me.account)?,
        &account(&request.followee)?,
        request.follows,
        request.timestamp_ms,
    );
    check_signature(&me, &message, &request.signature)?;
    let next = match (request.follows, private) {
        (false, _) => NONE,
        (true, true) => PENDING,
        (true, false) => ACTIVE,
    };
    write(
        &state,
        &me.account,
        &request.followee,
        next,
        request.timestamp_ms,
    )?;
    Ok(Json(FollowResponse {
        state: state_label(Some(next)),
    }))
}

pub async fn decide(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DecisionRequest>,
) -> Result<Json<FollowResponse>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    let message = follow_decision_message(
        &account(&me.account)?,
        &account(&request.follower)?,
        request.accepts,
        request.timestamp_ms,
    );
    check_signature(&me, &message, &request.signature)?;
    let next = state.db.with(|connection| {
        let transaction = connection.unchecked_transaction()?;
        let outcome = settle(
            &transaction,
            &me.account,
            &request.follower,
            request.accepts,
            request.timestamp_ms,
        )?;
        transaction.commit()?;
        Ok(outcome)
    })??;
    Ok(Json(FollowResponse {
        state: state_label(Some(next)),
    }))
}

fn account(hex: &str) -> Result<AccountId, ApiError> {
    AccountId::from_slice(&unhex(hex)?)
        .ok_or_else(|| ApiError::bad_request("expected an account".to_owned()))
}

fn check_signature(me: &SocialAccount, message: &[u8], signature: &str) -> Result<(), ApiError> {
    let signature = Signature::ml_dsa_65(&decode("signature", signature)?)
        .map_err(|error| ApiError::invalid(&error))?;
    me.key
        .verify(message, &signature)
        .map_err(|error| ApiError::invalid(&error))
}

fn write(
    state: &AppState,
    source: &str,
    target: &str,
    next: u8,
    signed_at_ms: u64,
) -> Result<(), ApiError> {
    state
        .db
        .with(|connection| transition(connection, source, target, next, signed_at_ms, &[]))?
}

#[cfg(test)]
mod tests;
