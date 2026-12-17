use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::api::error::ApiError;
use crate::clock::now_ms;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct TelemetryRequest {
    device_id: String,
    events: Vec<EventIn>,
}

#[derive(Debug, Deserialize)]
pub struct EventIn {
    event_id: String,
    kind: String,
    device_ts_ms: i64,
    #[serde(default)]
    payload: Value,
}

#[derive(Debug, Serialize)]
pub struct TelemetryResponse {
    stored: usize,
    duplicates: usize,
}

pub async fn handle(
    State(state): State<AppState>,
    Json(request): Json<TelemetryRequest>,
) -> Result<Json<TelemetryResponse>, ApiError> {
    let received = now_ms();
    let stored = state.db.with(|connection| {
        let transaction = connection.unchecked_transaction()?;
        let mut stored: usize = 0;
        for event in &request.events {
            let inserted = transaction.execute(
                "INSERT OR IGNORE INTO telemetry (event_id, device_id, kind, device_ts_ms,
                    received_at_ms, payload)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                rusqlite::params![
                    event.event_id,
                    request.device_id,
                    event.kind,
                    event.device_ts_ms,
                    received,
                    event.payload.to_string(),
                ],
            )?;
            stored = stored.saturating_add(inserted);
        }
        transaction.commit()?;
        Ok(stored)
    })?;
    let duplicates = request.events.len().saturating_sub(stored);
    Ok(Json(TelemetryResponse { stored, duplicates }))
}
