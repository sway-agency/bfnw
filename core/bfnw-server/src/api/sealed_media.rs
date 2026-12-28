use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

use crate::api::bytes::{hash32, hex};
use crate::api::circle::IN_CIRCLE;
use crate::api::error::ApiError;
use crate::api::media::{mime_of, unhex};
use crate::api::social_auth;
use crate::clock::now_ms;
use crate::state::AppState;

const PLAIN_HASH_HEADER: &str = "x-plain-hash";
const EPOCH_HEADER: &str = "x-seal-epoch";

#[derive(Debug, Serialize)]
pub struct Stored {
    hash: String,
    size_bytes: usize,
}

#[derive(Debug)]
pub struct SealedFile {
    pub mime: String,
    pub epoch: u64,
    pub bytes: Vec<u8>,
}

pub async fn upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Stored>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    let file = SealedFile {
        mime: mime_of(&headers)?,
        epoch: epoch_of(&headers)?,
        bytes: body.to_vec(),
    };
    let hash = hash32(PLAIN_HASH_HEADER, header_text(&headers, PLAIN_HASH_HEADER)?)?;
    state
        .db
        .with(|connection| store(connection, &me.account, &hash, &file))?;
    Ok(Json(Stored {
        hash: hex(&hash),
        size_bytes: file.bytes.len(),
    }))
}

pub async fn download(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((owner, hash)): Path<(String, String)>,
) -> Result<Response, ApiError> {
    let viewer = social_auth::viewer_id(&state, &headers)?;
    let hash = unhex(&hash)?;
    let found = state
        .db
        .with(|connection| fetch(connection, &viewer, &owner, &hash))?;
    let file = found.ok_or_else(|| ApiError::not_found("media"))?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE.as_str(), file.mime),
            (EPOCH_HEADER, file.epoch.to_string()),
            (
                header::CACHE_CONTROL.as_str(),
                "private, max-age=3600".to_owned(),
            ),
        ],
        file.bytes,
    )
        .into_response())
}

pub fn store(
    connection: &Connection,
    owner: &str,
    hash: &[u8],
    file: &SealedFile,
) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO sealed_media (owner, hash, mime, epoch, bytes, uploaded_at_ms)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (owner, hash) DO UPDATE SET mime = ?3, epoch = ?4, bytes = ?5,
            uploaded_at_ms = ?6",
        rusqlite::params![owner, hash, file.mime, file.epoch, file.bytes, now_ms()],
    )
}

pub fn fetch(
    connection: &Connection,
    viewer: &str,
    owner: &str,
    hash: &[u8],
) -> rusqlite::Result<Option<SealedFile>> {
    connection
        .query_row(
            &format!(
                "SELECT mime, epoch, bytes FROM sealed_media
                 WHERE owner = :owner AND hash = :hash AND {IN_CIRCLE}"
            ),
            rusqlite::named_params! { ":owner": owner, ":hash": hash, ":viewer": viewer },
            |row| {
                Ok(SealedFile {
                    mime: row.get(0)?,
                    epoch: row.get(1)?,
                    bytes: row.get(2)?,
                })
            },
        )
        .optional()
}

fn header_text<'a>(headers: &'a HeaderMap, name: &str) -> Result<&'a str, ApiError> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| ApiError::bad_request(format!("missing {name} header")))
}

fn epoch_of(headers: &HeaderMap) -> Result<u64, ApiError> {
    header_text(headers, EPOCH_HEADER)?
        .trim()
        .parse()
        .map_err(|_| ApiError::bad_request(format!("{EPOCH_HEADER} is a number")))
}

#[cfg(test)]
mod tests;
