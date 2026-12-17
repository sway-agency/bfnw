use axum::Json;
use axum::extract::State;
use serde_json::{Value, json};

use crate::api::bytes::{encode, hex};
use crate::api::error::ApiError;
use crate::metrics::snapshot;
use crate::state::AppState;

pub async fn handle(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let (tip, server_key) = {
        let chain = state.chain()?;
        (
            hex(chain.state().tip().as_bytes()),
            encode(chain.server_key()),
        )
    };
    let finality: (u64, Option<f64>, Option<u64>) = state.db.with(|connection| {
        connection.query_row(
            "SELECT COUNT(*), AVG(finalized_at_ms - proposed_at_ms),
                MAX(finalized_at_ms - proposed_at_ms)
             FROM blocks WHERE finalized_at_ms IS NOT NULL",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
    })?;
    Ok(Json(json!({
        "tip": tip,
        "server_key": server_key,
        "finalized_blocks": finality.0,
        "average_finality_ms": finality.1,
        "max_finality_ms": finality.2,
        "node": snapshot(&state)?,
        "config": state.config.describe(),
    })))
}
