use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::api::error::ApiError;
use crate::api::media::unhex;
use crate::api::social_auth;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct ResealRequest {
    epoch: u64,
    envelope: String,
}

#[derive(Debug, Serialize)]
pub struct Resealed {
    epoch: u64,
}

pub async fn post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(post): Path<String>,
    Json(request): Json<ResealRequest>,
) -> Result<Json<Resealed>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    let post = unhex(&post)?;
    let envelope = unhex(&request.envelope)?;
    let changed = state
        .db
        .with(|connection| reseal_post(connection, &me.account, &post, request.epoch, &envelope))?;
    if changed == 0 {
        return Err(ApiError::not_found("envelope"));
    }
    Ok(Json(Resealed {
        epoch: request.epoch,
    }))
}

pub async fn profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ResealRequest>,
) -> Result<Json<Resealed>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    let envelope = unhex(&request.envelope)?;
    let changed = state
        .db
        .with(|connection| reseal_profile(connection, &me.account, request.epoch, &envelope))?;
    if changed == 0 {
        return Err(ApiError::bad_request(
            "the profile is not sealed".to_owned(),
        ));
    }
    Ok(Json(Resealed {
        epoch: request.epoch,
    }))
}

pub fn reseal_post(
    connection: &Connection,
    owner: &str,
    post: &[u8],
    epoch: u64,
    envelope: &[u8],
) -> rusqlite::Result<usize> {
    connection.execute(
        "UPDATE sealed_envelopes SET epoch = ?1, bytes = ?2 WHERE post = ?3 AND circle = ?4",
        rusqlite::params![epoch, envelope, post, owner],
    )
}

pub fn reseal_profile(
    connection: &Connection,
    owner: &str,
    epoch: u64,
    envelope: &[u8],
) -> rusqlite::Result<usize> {
    connection.execute(
        "UPDATE social_accounts SET details_epoch = ?1, details_envelope = ?2
         WHERE account = ?3 AND face_commitment IS NOT NULL",
        rusqlite::params![epoch, envelope, owner],
    )
}
