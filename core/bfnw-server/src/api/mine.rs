use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use rusqlite::{Connection, OptionalExtension, Row};
use serde::Serialize;

use crate::api::bytes::hex;
use crate::api::circle::current_epoch;
use crate::api::error::ApiError;
use crate::api::social_auth;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct SealedFace {
    commitment: String,
    envelope: String,
    epoch: u64,
}

#[derive(Debug, Serialize)]
pub struct OwnEnvelope {
    post: String,
    commitment: String,
    epoch: u64,
    envelope: String,
}

#[derive(Debug, Serialize)]
pub struct OwnMedia {
    hash: String,
    epoch: u64,
    mime: String,
}

#[derive(Debug, Serialize)]
pub struct Mine {
    epoch: u64,
    envelopes: Vec<OwnEnvelope>,
    media: Vec<OwnMedia>,
    details: Option<SealedFace>,
}

pub fn sealed_face(
    commitment: Option<Vec<u8>>,
    envelope: Option<Vec<u8>>,
    epoch: Option<u64>,
) -> Option<SealedFace> {
    Some(SealedFace {
        commitment: hex(&commitment?),
        envelope: hex(&envelope?),
        epoch: epoch?,
    })
}

pub async fn handle(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Mine>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    Ok(Json(
        state.db.with(|connection| mine(connection, &me.account))?,
    ))
}

pub fn mine(connection: &Connection, owner: &str) -> rusqlite::Result<Mine> {
    Ok(Mine {
        epoch: current_epoch(connection, owner)?,
        envelopes: rows(
            connection,
            "SELECT post, commitment, epoch, bytes FROM sealed_envelopes WHERE circle = ?1",
            owner,
            envelope_from_row,
        )?,
        media: rows(
            connection,
            "SELECT hash, epoch, mime FROM sealed_media WHERE owner = ?1",
            owner,
            media_from_row,
        )?,
        details: details(connection, owner)?,
    })
}

fn rows<T>(
    connection: &Connection,
    sql: &str,
    owner: &str,
    map: fn(&Row<'_>) -> rusqlite::Result<T>,
) -> rusqlite::Result<Vec<T>> {
    let mut statement = connection.prepare(sql)?;
    let found = statement.query_map([owner], map)?;
    found.collect()
}

fn envelope_from_row(row: &Row<'_>) -> rusqlite::Result<OwnEnvelope> {
    Ok(OwnEnvelope {
        post: hex(&row.get::<_, Vec<u8>>(0)?),
        commitment: hex(&row.get::<_, Vec<u8>>(1)?),
        epoch: row.get(2)?,
        envelope: hex(&row.get::<_, Vec<u8>>(3)?),
    })
}

fn media_from_row(row: &Row<'_>) -> rusqlite::Result<OwnMedia> {
    Ok(OwnMedia {
        hash: hex(&row.get::<_, Vec<u8>>(0)?),
        epoch: row.get(1)?,
        mime: row.get(2)?,
    })
}

fn details(connection: &Connection, owner: &str) -> rusqlite::Result<Option<SealedFace>> {
    Ok(connection
        .query_row(
            "SELECT face_commitment, details_envelope, details_epoch FROM social_accounts
             WHERE account = ?1",
            [owner],
            |row| Ok(sealed_face(row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?
        .flatten())
}
