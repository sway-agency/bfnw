use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, header};
use axum::response::{Html, IntoResponse};
use bfnw_core::content_hash;
use rusqlite::Connection;
use serde::Serialize;

use crate::api::bytes::hex;
use crate::api::error::ApiError;
use crate::api::media::{mime_of, unhex};
use crate::api::post_view::{PostView, query};
use crate::api::posts::{Provenance, lookup};
use crate::clock::now_ms;
use crate::fingerprint::{distance, fingerprint, from_column};
use crate::state::AppState;

const PAGE: &str = include_str!("verify.html");
const FONT: &[u8] = include_bytes!("../../assets/Satoshi.ttf");
const SIMILAR_DISTANCE: u32 = 10;
const MATCHES: &str = "(p.media = :hash OR p.cover = :hash OR (p.kind = 2 AND p.text_hash = :hash)
    OR EXISTS (SELECT 1 FROM post_hints h WHERE h.post = p.id AND h.hash = :hash))";

#[derive(Debug, Serialize)]
pub struct Similar {
    distance: u32,
    post: PostView,
}

#[derive(Debug, Serialize)]
pub struct Verdict {
    content_hash: String,
    size_bytes: usize,
    exact: Vec<PostView>,
    similar: Vec<Similar>,
    private_matches: u64,
}

pub fn exact_matches(
    connection: &Connection,
    hash: &[u8],
) -> rusqlite::Result<(Vec<PostView>, u64)> {
    let exact = query(
        connection,
        "",
        &format!("{MATCHES} AND p.sealed = 0"),
        "ORDER BY p.received_at_ms",
        &[(":hash", &hash)],
    )?;
    let private_matches: u64 = connection.query_row(
        &format!(
            "SELECT COUNT(*) FROM posts p JOIN social_accounts sa ON sa.account = p.author
             WHERE {MATCHES} AND (sa.private = 1 OR p.sealed = 1)"
        ),
        rusqlite::named_params! { ":hash": hash },
        |row| row.get(0),
    )?;
    Ok((exact, private_matches))
}

pub async fn page() -> Html<&'static str> {
    Html(PAGE)
}

pub async fn font() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "font/ttf")], FONT)
}

pub async fn post(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Provenance>, ApiError> {
    let found = lookup(&state, "", &unhex(&id)?)?;
    Ok(Json(found.ok_or_else(|| ApiError::not_found("post"))?))
}

pub async fn file(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Verdict>, ApiError> {
    let mime = mime_of(&headers)?;
    let hash = content_hash(&body);
    let print = fingerprint(&body);
    let verdict = state.db.with(|connection| {
        let (exact, private_matches) = exact_matches(connection, &hash)?;
        let mut similar = Vec::new();
        if let Some(print) = print {
            let mut statement = connection
                .prepare("SELECT hash, fingerprint FROM media WHERE fingerprint IS NOT NULL")?;
            let near: Vec<(Vec<u8>, u32)> = statement
                .query_map([], |row| {
                    Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, i64>(1)?))
                })?
                .filter_map(Result::ok)
                .map(|(media, column)| (media, distance(print, from_column(column))))
                .filter(|(media, gap)| {
                    *gap <= SIMILAR_DISTANCE && media.as_slice() != hash.as_slice()
                })
                .collect();
            for (media, gap) in near {
                for post in query(
                    connection,
                    "",
                    "p.media = :hash AND p.parent IS NULL",
                    "",
                    &[(":hash", &media)],
                )? {
                    similar.push(Similar {
                        distance: gap,
                        post,
                    });
                }
            }
            similar.sort_by_key(|item| item.distance);
        }
        connection.execute(
            "INSERT INTO verifications (ts_ms, content_hash, mime, size_bytes, exact_matches,
                similar_matches) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                now_ms(),
                &hash[..],
                mime,
                body.len(),
                exact.len(),
                similar.len(),
            ],
        )?;
        Ok(Verdict {
            content_hash: hex(&hash),
            size_bytes: body.len(),
            exact,
            similar,
            private_matches,
        })
    })?;
    Ok(Json(verdict))
}

#[cfg(test)]
mod tests;
