use axum::Json;
use axum::extract::State;
use serde::Serialize;
use bfnw_core::{AccountId, VerifyingKey};

use crate::api::bytes::encode;
use crate::api::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct DeviceView {
    device_id: String,
    name: Option<String>,
    account: String,
    model: Option<String>,
    last_seen_ms: Option<u64>,
}

type DeviceRow = (String, Option<String>, Vec<u8>, Option<String>, Option<u64>);

pub async fn handle(State(state): State<AppState>) -> Result<Json<Vec<DeviceView>>, ApiError> {
    let rows: Vec<DeviceRow> = state.db.with(|connection| {
        let mut statement = connection.prepare(
            "SELECT device_id, name, wallet_key, model, last_seen_ms FROM devices ORDER BY name",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?;
        rows.collect()
    })?;
    let devices = rows
        .into_iter()
        .filter_map(|(device_id, name, wallet_key, model, last_seen_ms)| {
            let key = VerifyingKey::ml_dsa_65(&wallet_key).ok()?;
            let account = encode(AccountId::from_key(&key).as_bytes());
            Some(DeviceView {
                device_id,
                name,
                account,
                model,
                last_seen_ms,
            })
        })
        .collect();
    Ok(Json(devices))
}
