use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use rusqlite::Connection;

use crate::api::error::ApiError;
use crate::api::media::unhex;
use crate::api::post_view::{LIVE, PostView, query, query_where};
use crate::api::social_auth;
use crate::state::AppState;

pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Vec<PostView>>, ApiError> {
    let viewer = social_auth::viewer_id(&state, &headers)?;
    let id = unhex(&id)?;
    let comments = state
        .db
        .with(|connection| thread(connection, &viewer, &id))?;
    Ok(Json(comments.ok_or_else(|| ApiError::not_found("post"))?))
}

pub fn thread(
    connection: &Connection,
    viewer: &str,
    post: &[u8],
) -> rusqlite::Result<Option<Vec<PostView>>> {
    if query(connection, viewer, "p.id = :id", "", &[(":id", &post)])?.is_empty() {
        return Ok(None);
    }
    query_where(
        connection,
        viewer,
        LIVE,
        "p.parent = :id AND p.kind = 4",
        "ORDER BY p.received_at_ms",
        &[(":id", &post)],
    )
    .map(Some)
}

#[cfg(test)]
mod tests;
