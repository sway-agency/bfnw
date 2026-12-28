use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use bfnw_core::content_hash;
use rusqlite::OptionalExtension;
use serde::Serialize;

use crate::api::bytes::hex;
use crate::api::error::ApiError;
use crate::api::post_view::VISIBLE;
use crate::api::profiles::OPEN;
use crate::api::social_auth;
use crate::clock::now_ms;
use crate::fingerprint::{fingerprint, to_column};
use crate::state::AppState;

const ALLOWED: [&str; 5] = [
    "image/jpeg",
    "image/png",
    "video/mp4",
    "video/quicktime",
    "text/plain",
];

#[derive(Debug, Serialize)]
pub struct Stored {
    hash: String,
    size_bytes: usize,
    fingerprinted: bool,
}

pub async fn upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Stored>, ApiError> {
    social_auth::require(&state, &headers)?;
    let mime = mime_of(&headers)?;
    let hash = content_hash(&body);
    let print = fingerprint(&body).map(to_column);
    state.db.with(|connection| {
        connection.execute(
            "INSERT OR IGNORE INTO media (hash, mime, bytes, size_bytes, fingerprint, uploaded_by,
                uploaded_at_ms) VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6)",
            rusqlite::params![&hash[..], mime, &body[..], body.len(), print, now_ms()],
        )
    })?;
    Ok(Json(Stored {
        hash: hex(&hash),
        size_bytes: body.len(),
        fingerprinted: print.is_some(),
    }))
}

pub async fn download(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(hash): Path<String>,
) -> Result<Response, ApiError> {
    let viewer = social_auth::viewer_id(&state, &headers)?;
    let hash = unhex(&hash)?;
    let sql = format!(
        "SELECT m.mime, m.bytes FROM media m WHERE m.hash = :hash AND (EXISTS (
            SELECT 1 FROM posts p LEFT JOIN social_accounts sa ON sa.account = p.author
            WHERE (p.media = m.hash OR p.cover = m.hash) AND {VISIBLE})
            OR EXISTS (SELECT 1 FROM social_accounts sa WHERE sa.avatar = m.hash AND {OPEN}))"
    );
    let found: Option<(String, Vec<u8>)> = state.db.with(|connection| {
        connection
            .query_row(
                &sql,
                rusqlite::named_params! { ":hash": &hash, ":viewer": &viewer, ":now": now_ms() },
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
    })?;
    let (mime, bytes) = found.ok_or_else(|| ApiError::not_found("media"))?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, mime),
            (header::CACHE_CONTROL, "private, max-age=3600".to_owned()),
        ],
        bytes,
    )
        .into_response())
}

pub fn mime_of(headers: &HeaderMap) -> Result<String, ApiError> {
    let mime = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .unwrap_or_default()
        .trim()
        .to_owned();
    if ALLOWED.contains(&mime.as_str()) {
        return Ok(mime);
    }
    Err(ApiError::bad_request(format!(
        "unsupported content type {mime}"
    )))
}

pub fn unhex(text: &str) -> Result<Vec<u8>, ApiError> {
    let invalid = || ApiError::bad_request("expected a hex identifier".to_owned());
    if !text.len().is_multiple_of(2) {
        return Err(invalid());
    }
    (0..text.len())
        .step_by(2)
        .map(|index| {
            text.get(index..index.saturating_add(2))
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .ok_or_else(invalid)
        })
        .collect()
}
