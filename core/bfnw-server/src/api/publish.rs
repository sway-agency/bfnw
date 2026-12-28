mod sealing;
mod store;

use std::time::Instant;

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use bfnw_core::{AccountId, PostId, SignedPost};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::api::bytes::{decode, hex};
use crate::api::error::ApiError;
use crate::api::media::unhex;
use crate::api::post_view::query;
use crate::api::social_auth;
use crate::clock::micros_since;
use crate::state::AppState;

use sealing::plan;
use store::store;

#[derive(Debug, Deserialize)]
pub struct PublishRequest {
    post: String,
    envelope: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PublishResponse {
    id: String,
    status: &'static str,
    check_us: u64,
}

struct Known {
    missing_media: bool,
    already_published: bool,
    root: Option<Vec<u8>>,
}

pub async fn handle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<PublishRequest>,
) -> Result<Json<PublishResponse>, ApiError> {
    let author_account = social_auth::require(&state, &headers)?;
    let bytes = decode("post", &request.post)?;
    let signed = SignedPost::from_bytes(&bytes).map_err(|error| ApiError::invalid(&error))?;
    let id = signed.id();
    let post = signed.post();
    if post.author != author_account.key {
        return Err(ApiError::bad_request(
            "the post must be signed by your social key".to_owned(),
        ));
    }
    post.check().map_err(|error| ApiError::invalid(&error))?;
    let known = state
        .db
        .with(|connection| known(connection, &signed, &id))?;
    if known.already_published {
        return Ok(respond(&id, "known", 0));
    }
    if known.missing_media {
        return Err(ApiError::bad_request(
            "upload the files before the post".to_owned(),
        ));
    }
    let root = known
        .root
        .ok_or_else(|| ApiError::not_found("parent post"))?;
    let envelope = request.envelope.as_deref().map(unhex).transpose()?;
    let sealing = state
        .db
        .with(|connection| plan(connection, post, &author_account.account, envelope))??;
    let start = Instant::now();
    state
        .chain()?
        .publish(signed.clone())
        .map_err(|error| ApiError::invalid(&error))?;
    let check_us = micros_since(start);
    state.db.with(|connection| {
        store(
            connection,
            &signed,
            &bytes,
            &root,
            check_us,
            sealing.as_ref(),
        )
    })?;
    Ok(respond(&id, "pending", check_us))
}

fn respond(id: &PostId, status: &'static str, check_us: u64) -> Json<PublishResponse> {
    Json(PublishResponse {
        id: hex(id.as_bytes()),
        status,
        check_us,
    })
}

fn known(connection: &Connection, signed: &SignedPost, id: &PostId) -> rusqlite::Result<Known> {
    let post = signed.post();
    let mut missing_media = false;
    for hash in post.body.media() {
        missing_media |= connection
            .query_row("SELECT 1 FROM media WHERE hash = ?1", [&hash[..]], |_| {
                Ok(())
            })
            .optional()?
            .is_none();
    }
    let already_published = connection
        .query_row(
            "SELECT 1 FROM posts WHERE id = ?1",
            [&id.as_bytes()[..]],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    let author = hex(AccountId::from_key(&post.author).as_bytes());
    let root = match post.parent {
        Some(parent) => query(
            connection,
            &author,
            "p.id = :id",
            "",
            &[(":id", &&parent.as_bytes()[..])],
        )?
        .pop()
        .and_then(|seen| unhex(&seen.root).ok()),
        None => Some(id.as_bytes().to_vec()),
    };
    Ok(Known {
        missing_media,
        already_published,
        root,
    })
}

#[cfg(test)]
mod tests;
