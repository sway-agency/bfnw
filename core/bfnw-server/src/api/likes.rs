use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use bfnw_core::{AccountId, PostId, Signature, like_message};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::api::bytes::decode;
use crate::api::error::ApiError;
use crate::api::media::unhex;
use crate::api::post_view::query;
use crate::api::profiles::{Profile, list};
use crate::api::social_auth;
use crate::clock::now_ms;
use crate::freshness;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct LikeRequest {
    post: String,
    likes: bool,
    timestamp_ms: u64,
    signature: String,
}

#[derive(Debug, Serialize)]
pub struct LikeResponse {
    likes: u64,
    liked: bool,
}

pub async fn like(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LikeRequest>,
) -> Result<Json<LikeResponse>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    let post = unhex(&request.post)?;
    let post_id = PostId::from_slice(&post)
        .ok_or_else(|| ApiError::bad_request("expected a post id".to_owned()))?;
    let account = AccountId::from_slice(&unhex(&me.account)?)
        .ok_or_else(|| ApiError::bad_request("expected an account".to_owned()))?;
    let message = like_message(&account, &post_id, request.likes, request.timestamp_ms);
    let signature = Signature::ml_dsa_65(&decode("signature", &request.signature)?)
        .map_err(|error| ApiError::invalid(&error))?;
    me.key
        .verify(&message, &signature)
        .map_err(|error| ApiError::invalid(&error))?;
    let seen = state.db.with(|connection| {
        let mut found = query(connection, &me.account, "p.id = :id", "", &[(":id", &post)])?;
        let last = last_update(connection, &me.account, &post)?;
        Ok((found.pop(), last))
    })?;
    let (Some(_), last) = seen else {
        return Err(ApiError::not_found("post"));
    };
    freshness::check(now_ms(), request.timestamp_ms, last)
        .map_err(|reason| ApiError::bad_request(reason.to_owned()))?;
    let counted = state.db.with(|connection| {
        record(
            connection,
            &me.account,
            &post,
            request.likes,
            request.timestamp_ms,
        )?;
        query(connection, &me.account, "p.id = :id", "", &[(":id", &post)])
    })?;
    let view = counted.first().ok_or_else(|| ApiError::not_found("post"))?;
    Ok(Json(LikeResponse {
        likes: view.likes,
        liked: view.liked,
    }))
}

pub async fn likers_of(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Vec<Profile>>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    let post = unhex(&id)?;
    let found = state
        .db
        .with(|connection| likers(connection, &me.account, &post))?;
    found
        .map(Json)
        .ok_or_else(|| ApiError::status(StatusCode::FORBIDDEN, "only the author sees who liked"))
}

pub fn record(
    connection: &Connection,
    account: &str,
    post: &[u8],
    likes: bool,
    signed_at_ms: u64,
) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO likes (post, account, active, updated_ms) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (post, account) DO UPDATE SET active = ?3, updated_ms = ?4",
        (post, account, likes, signed_at_ms),
    )
}

pub fn likers(
    connection: &Connection,
    viewer: &str,
    post: &[u8],
) -> rusqlite::Result<Option<Vec<Profile>>> {
    let author: Option<String> = connection
        .query_row("SELECT author FROM posts WHERE id = ?1", [post], |row| {
            row.get(0)
        })
        .optional()?;
    if author.as_deref() != Some(viewer) {
        return Ok(None);
    }
    list(
        connection,
        "JOIN likes l ON l.account = sa.account
         WHERE l.post = :post AND l.active = 1 ORDER BY l.updated_ms DESC",
        &[(":viewer", &viewer), (":post", &post)],
    )
    .map(Some)
}

fn last_update(
    connection: &Connection,
    account: &str,
    post: &[u8],
) -> rusqlite::Result<Option<u64>> {
    connection
        .query_row(
            "SELECT updated_ms FROM likes WHERE post = ?1 AND account = ?2",
            (post, account),
            |row| row.get(0),
        )
        .optional()
}

#[cfg(test)]
mod tests;
