use axum::Json;
use axum::extract::{Path, State};
use rusqlite::{Connection, Row, ToSql};
use serde::Serialize;

use crate::api::bytes::hex;
use crate::api::error::ApiError;
use crate::state::AppState;

const SELECT: &str = "SELECT sa.account, sa.social_key, sa.username, sa.seal_key, sa.name, sa.bio,
        sa.avatar, sa.face_commitment, sa.updated_ms, sa.profile_signature
    FROM social_accounts sa";

const SIGNED: &str = "sa.seal_key IS NOT NULL AND sa.profile_signature IS NOT NULL";

#[derive(Debug, Serialize)]
pub struct Card {
    pub account: String,
    social_key: String,
    username: String,
    seal_key: String,
    name: Option<String>,
    bio: Option<String>,
    avatar: Option<String>,
    commitment: Option<String>,
    timestamp_ms: u64,
    signature: String,
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<Card> {
    let commitment: Option<Vec<u8>> = row.get(7)?;
    let open = commitment.is_none();
    Ok(Card {
        account: row.get(0)?,
        social_key: hex(&row.get::<_, Vec<u8>>(1)?),
        username: row.get(2)?,
        seal_key: hex(&row.get::<_, Vec<u8>>(3)?),
        name: row.get::<_, String>(4).map(|name| open.then_some(name))?,
        bio: row.get::<_, String>(5).map(|bio| open.then_some(bio))?,
        avatar: row
            .get::<_, Option<Vec<u8>>>(6)?
            .filter(|_| open)
            .map(|avatar| hex(&avatar)),
        commitment: commitment.map(|commitment| hex(&commitment)),
        timestamp_ms: row.get(8)?,
        signature: hex(&row.get::<_, Vec<u8>>(9)?),
    })
}

pub fn cards(
    connection: &Connection,
    join: &str,
    condition: &str,
    tail: &str,
    params: &[(&str, &dyn ToSql)],
) -> rusqlite::Result<Vec<Card>> {
    let sql = format!("{SELECT} {join} WHERE {SIGNED} AND ({condition}) {tail}");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params, from_row)?;
    rows.collect()
}

pub async fn one(
    State(state): State<AppState>,
    Path(account): Path<String>,
) -> Result<Json<Card>, ApiError> {
    let found = state.db.with(|connection| {
        cards(
            connection,
            "",
            "sa.account = :account",
            "",
            &[(":account", &account)],
        )
    })?;
    found
        .into_iter()
        .next()
        .map(Json)
        .ok_or_else(|| ApiError::not_found("profile card"))
}
