mod keys;
mod pending;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::api::bytes::hex;
use crate::api::error::ApiError;
use crate::api::media::unhex;
use crate::api::profile_card::Card;
use crate::api::social_auth;
use crate::state::AppState;

pub use keys::{CircleUpdate, MemberKey, update};
pub use pending::pending_cards;

pub const IN_CIRCLE: &str = "(:viewer = :owner OR EXISTS (SELECT 1 FROM follows fc
        WHERE fc.follower = :viewer AND fc.followee = :owner AND fc.active = 1))";

#[derive(Debug, Deserialize)]
pub struct KeyRequest {
    member: String,
    wrapped: String,
}

#[derive(Debug, Deserialize)]
pub struct CircleRequest {
    epoch: u64,
    replace: bool,
    keys: Vec<KeyRequest>,
}

#[derive(Debug, Serialize)]
pub struct WrappedKey {
    epoch: u64,
    wrapped: String,
}

#[derive(Debug, Serialize)]
pub struct CircleResponse {
    epoch: u64,
}

pub fn current_epoch(connection: &Connection, owner: &str) -> rusqlite::Result<u64> {
    Ok(connection
        .query_row(
            "SELECT epoch FROM circle_keys WHERE owner = ?1 AND member = ?1",
            [owner],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or_default())
}

pub async fn publish(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CircleRequest>,
) -> Result<Json<CircleResponse>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    let keys = request
        .keys
        .iter()
        .map(|key| {
            Ok(MemberKey {
                member: key.member.clone(),
                wrapped: unhex(&key.wrapped)?,
            })
        })
        .collect::<Result<_, ApiError>>()?;
    let circle = CircleUpdate {
        epoch: request.epoch,
        replace: request.replace,
        keys,
    };
    state.db.with(|connection| {
        let transaction = connection.unchecked_transaction()?;
        let outcome = update(&transaction, &me.account, &circle)?;
        if outcome.is_ok() {
            transaction.commit()?;
        }
        Ok(outcome)
    })??;
    Ok(Json(CircleResponse {
        epoch: request.epoch,
    }))
}

pub async fn key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(owner): Path<String>,
) -> Result<Json<WrappedKey>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    let found: Option<(u64, Vec<u8>)> = state.db.with(|connection| {
        connection
            .query_row(
                "SELECT epoch, wrapped FROM circle_keys WHERE owner = ?1 AND member = ?2",
                [&owner, &me.account],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
    })?;
    let (epoch, wrapped) = found.ok_or_else(|| ApiError::not_found("circle key"))?;
    Ok(Json(WrappedKey {
        epoch,
        wrapped: hex(&wrapped),
    }))
}

pub async fn pending(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Card>>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    Ok(Json(state.db.with(|connection| {
        pending_cards(connection, &me.account)
    })?))
}

#[cfg(test)]
mod tests;
