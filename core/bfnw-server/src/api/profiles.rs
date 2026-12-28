use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use rusqlite::{Connection, OptionalExtension, Row, ToSql};
use serde::{Deserialize, Serialize};

use crate::api::bytes::hex;
use crate::api::error::ApiError;
use crate::api::follows::state_label;
use crate::api::mine::{SealedFace, sealed_face};
use crate::api::post_view::hex_column;
use crate::api::social_auth;
use crate::state::AppState;

const LIST_LIMIT: u32 = 100;
const SEARCH_LIMIT: u32 = 30;
const SHOWN_ADDRESS_CHARS: usize = 6;

pub const OPEN: &str = "(sa.private = 0 OR sa.account = :viewer OR EXISTS (
        SELECT 1 FROM follows fo WHERE fo.follower = :viewer AND fo.followee = sa.account
            AND fo.active = 1))";

const TARGET_OPEN: &str = "EXISTS (SELECT 1 FROM social_accounts sa WHERE sa.account = :account
        AND (sa.private = 0 OR sa.account = :viewer OR EXISTS (
            SELECT 1 FROM follows fo WHERE fo.follower = :viewer AND fo.followee = sa.account
                AND fo.active = 1)))";

#[derive(Debug, Serialize)]
pub struct Profile {
    account: String,
    pub username: String,
    short_address: String,
    name: Option<String>,
    bio: Option<String>,
    avatar: Option<String>,
    joined_ms: u64,
    private: bool,
    open: bool,
    posts: Option<u64>,
    followers: Option<u64>,
    following: Option<u64>,
    follow_state: &'static str,
    pending_requests: u64,
    seal_key: Option<String>,
    sealed: Option<SealedFace>,
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    q: String,
}

fn select() -> String {
    format!(
        "SELECT sa.account, sa.username, sa.name, sa.bio, sa.avatar, sa.created_ms, sa.private,
        {OPEN},
        (SELECT COUNT(*) FROM posts p WHERE p.author = sa.account AND p.kind NOT IN (3, 4)),
        (SELECT COUNT(*) FROM follows f WHERE f.followee = sa.account AND f.active = 1),
        (SELECT COUNT(*) FROM follows f WHERE f.follower = sa.account AND f.active = 1),
        (SELECT f.active FROM follows f WHERE f.follower = :viewer AND f.followee = sa.account),
        CASE WHEN sa.account = :viewer THEN
            (SELECT COUNT(*) FROM follows f WHERE f.followee = sa.account AND f.active = 2)
        ELSE 0 END,
        sa.seal_key, sa.face_commitment, sa.details_envelope, sa.details_epoch
    FROM social_accounts sa"
    )
}

fn shown<T>(open: bool, value: T) -> Option<T> {
    open.then_some(value)
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<Profile> {
    let account: String = row.get(0)?;
    let open: bool = row.get(7)?;
    let short_address = account
        .get(account.len().saturating_sub(SHOWN_ADDRESS_CHARS)..)
        .unwrap_or_default()
        .to_owned();
    Ok(Profile {
        username: row.get(1)?,
        short_address,
        name: shown(open, row.get(2)?),
        bio: shown(open, row.get(3)?),
        avatar: row
            .get::<_, Option<Vec<u8>>>(4)?
            .filter(|_| open)
            .map(|bytes| hex(&bytes)),
        joined_ms: row.get(5)?,
        private: row.get(6)?,
        open,
        posts: shown(open, row.get(8)?),
        followers: shown(open, row.get(9)?),
        following: shown(open, row.get(10)?),
        follow_state: state_label(row.get(11)?),
        pending_requests: row.get(12)?,
        seal_key: hex_column(row, 13)?,
        sealed: sealed_face(row.get(14)?, row.get(15)?, row.get(16)?).filter(|_| open),
        account,
    })
}

pub fn list(
    connection: &Connection,
    filter: &str,
    params: &[(&str, &dyn ToSql)],
) -> rusqlite::Result<Vec<Profile>> {
    let mut statement = connection.prepare(&format!("{} {filter}", select()))?;
    let rows = statement.query_map(params, from_row)?;
    rows.collect()
}

pub async fn one(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(account): Path<String>,
) -> Result<Json<Profile>, ApiError> {
    let viewer = social_auth::viewer_id(&state, &headers)?;
    let profile = state.db.with(|connection| {
        connection
            .query_row(
                &format!("{} WHERE sa.account = :account", select()),
                rusqlite::named_params! { ":viewer": &viewer, ":account": &account },
                from_row,
            )
            .optional()
    })?;
    Ok(Json(profile.ok_or_else(|| ApiError::not_found("profile"))?))
}

pub async fn search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Vec<Profile>>, ApiError> {
    let viewer = social_auth::viewer_id(&state, &headers)?;
    let words = query.q.trim().trim_start_matches('@').to_lowercase();
    if words.is_empty() {
        return Ok(Json(Vec::new()));
    }
    Ok(Json(state.db.with(|connection| {
        search_profiles(connection, &viewer, &words)
    })?))
}

pub fn search_profiles(
    connection: &Connection,
    viewer: &str,
    words: &str,
) -> rusqlite::Result<Vec<Profile>> {
    let escaped = words
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    let prefix = format!("{escaped}%");
    let anywhere = format!("%{escaped}%");
    let filter = format!(
        "WHERE sa.account != :viewer AND (sa.username LIKE :anywhere ESCAPE '\\'
            OR ({OPEN} AND lower(sa.name) LIKE :anywhere ESCAPE '\\'))
        ORDER BY sa.username LIKE :prefix ESCAPE '\\' DESC, 10 DESC LIMIT :limit"
    );
    list(
        connection,
        &filter,
        &[
            (":viewer", &viewer),
            (":anywhere", &anywhere),
            (":prefix", &prefix),
            (":limit", &SEARCH_LIMIT),
        ],
    )
}

pub async fn requests(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Profile>>, ApiError> {
    let me = social_auth::require(&state, &headers)?;
    let filter = "JOIN follows f ON f.follower = sa.account
        WHERE f.followee = :viewer AND f.active = 2 ORDER BY f.updated_ms DESC LIMIT :limit";
    Ok(Json(state.db.with(|connection| {
        list(
            connection,
            filter,
            &[(":viewer", &me.account), (":limit", &LIST_LIMIT)],
        )
    })?))
}

pub async fn followers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(account): Path<String>,
) -> Result<Json<Vec<Profile>>, ApiError> {
    relations(&state, &headers, &account, "f.follower", "f.followee")
}

pub async fn following(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(account): Path<String>,
) -> Result<Json<Vec<Profile>>, ApiError> {
    relations(&state, &headers, &account, "f.followee", "f.follower")
}

fn relations(
    state: &AppState,
    headers: &HeaderMap,
    account: &str,
    listed: &str,
    owner: &str,
) -> Result<Json<Vec<Profile>>, ApiError> {
    let viewer = social_auth::viewer_id(state, headers)?;
    let filter = format!(
        "JOIN follows f ON {listed} = sa.account
        WHERE {owner} = :account AND f.active = 1 AND {TARGET_OPEN}
        ORDER BY f.updated_ms DESC LIMIT :limit"
    );
    Ok(Json(state.db.with(|connection| {
        list(
            connection,
            &filter,
            &[
                (":viewer", &viewer),
                (":account", &account),
                (":limit", &LIST_LIMIT),
            ],
        )
    })?))
}

#[cfg(test)]
mod tests;
