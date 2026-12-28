use rusqlite::Connection;

use crate::api::error::ApiError;
use crate::api::media::unhex;
use crate::api::post_view::{COMMENT, PostView, STORY, query};
use crate::api::social_auth;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};

const FEED_LIMIT: u32 = 50;

#[derive(Debug, Deserialize)]
pub struct FeedQuery {
    author: Option<String>,
    following: Option<bool>,
    kinds: Option<String>,
    limit: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct Provenance {
    post: PostView,
    lineage: Vec<PostView>,
    reposts: Vec<PostView>,
}

pub async fn feed(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(feed): Query<FeedQuery>,
) -> Result<Json<Vec<PostView>>, ApiError> {
    let viewer = social_auth::viewer_id(&state, &headers)?;
    let limit = feed.limit.unwrap_or(FEED_LIMIT).min(FEED_LIMIT);
    let kinds = kind_filter(feed.kinds.as_deref())?;
    let following = feed.following.unwrap_or(false);
    let posts = state.db.with(|connection| {
        list(
            connection,
            &viewer,
            feed.author.as_deref(),
            following,
            &kinds,
            limit,
        )
    })?;
    Ok(Json(posts))
}

pub fn list(
    connection: &Connection,
    viewer: &str,
    author: Option<&str>,
    following: bool,
    kinds: &str,
    limit: u32,
) -> rusqlite::Result<Vec<PostView>> {
    let authors = match (author, following) {
        (Some(_), _) => "p.author = :author",
        (None, true) => {
            "(p.author = :viewer OR p.author IN (SELECT followee FROM follows
                WHERE follower = :viewer AND active = 1))"
        }
        (None, false) => "1 = 1",
    };
    let condition = format!("{authors} AND {kinds}");
    let tail = "ORDER BY p.received_at_ms DESC LIMIT :limit";
    match author {
        Some(author) => query(
            connection,
            viewer,
            &condition,
            tail,
            &[(":author", &author), (":limit", &limit)],
        ),
        None => query(connection, viewer, &condition, tail, &[(":limit", &limit)]),
    }
}

pub fn kind_filter(kinds: Option<&str>) -> Result<String, ApiError> {
    let Some(kinds) = kinds else {
        return Ok(format!("p.kind NOT IN ({STORY}, {COMMENT})"));
    };
    let list: Vec<String> = kinds
        .split(',')
        .map(|kind| kind.trim().parse::<u8>().map(|kind| kind.to_string()))
        .collect::<Result<_, _>>()
        .map_err(|_| ApiError::bad_request("kinds lists post kinds".to_owned()))?;
    Ok(format!("p.kind IN ({})", list.join(",")))
}

pub async fn provenance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Provenance>, ApiError> {
    let viewer = social_auth::viewer_id(&state, &headers)?;
    let id = unhex(&id)?;
    Ok(Json(
        lookup(&state, &viewer, &id)?.ok_or_else(|| ApiError::not_found("post"))?,
    ))
}

pub fn lookup(state: &AppState, viewer: &str, id: &[u8]) -> Result<Option<Provenance>, ApiError> {
    let found = state.db.with(|connection| {
        let Some(post) = query(connection, viewer, "p.id = :id", "", &[(":id", &id)])?.pop() else {
            return Ok(None);
        };
        let mut lineage = Vec::new();
        let mut parent = post.parent.clone();
        while let Some(next) = parent.as_deref().and_then(|text| unhex(text).ok()) {
            let Some(ancestor) =
                query(connection, viewer, "p.id = :id", "", &[(":id", &next)])?.pop()
            else {
                break;
            };
            parent.clone_from(&ancestor.parent);
            lineage.insert(0, ancestor);
        }
        let reposts = query(
            connection,
            viewer,
            "p.parent = :id AND p.kind != 4",
            "ORDER BY p.received_at_ms",
            &[(":id", &id)],
        )?;
        Ok(Some(Provenance {
            post,
            lineage,
            reposts,
        }))
    })?;
    Ok(found)
}

#[cfg(test)]
mod tests;
