use axum::Json;
use axum::extract::{Query, State};
use serde::{Deserialize, Serialize};

use crate::api::bytes::encode;
use crate::api::error::ApiError;
use crate::state::AppState;

const DEFAULT_LIMIT: u32 = 200;
const MAX_LIMIT: u32 = 1_000;

#[derive(Debug, Deserialize)]
pub struct BlocksQuery {
    from: u64,
    limit: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct BlockView {
    height: u64,
    bytes: String,
    committee: Vec<String>,
    quorum: u64,
    proposed_at_ms: u64,
    finalized_at_ms: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct BlocksResponse {
    next_height: u64,
    blocks: Vec<BlockView>,
}

type BlockRow = (u64, Vec<u8>, String, u64, u64, Option<u64>);

pub async fn handle(
    State(state): State<AppState>,
    Query(query): Query<BlocksQuery>,
) -> Result<Json<BlocksResponse>, ApiError> {
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).min(MAX_LIMIT);
    let rows: Vec<BlockRow> = state.db.with(|connection| {
        let mut statement = connection.prepare(
            "SELECT height, bytes, committee, quorum, proposed_at_ms, finalized_at_ms
             FROM blocks WHERE height >= ?1 ORDER BY height LIMIT ?2",
        )?;
        let rows = statement.query_map((query.from, limit), |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
            ))
        })?;
        rows.collect()
    })?;
    let blocks = rows
        .into_iter()
        .map(
            |(height, bytes, committee, quorum, proposed_at_ms, finalized_at_ms)| BlockView {
                height,
                bytes: encode(&bytes),
                committee: serde_json::from_str(&committee).unwrap_or_default(),
                quorum,
                proposed_at_ms,
                finalized_at_ms,
            },
        )
        .collect();
    let next_height = state.chain()?.state().next_height();
    Ok(Json(BlocksResponse {
        next_height,
        blocks,
    }))
}
