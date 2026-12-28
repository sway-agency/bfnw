use axum::Json;
use axum::extract::State;
use bfnw_core::{AccountId, Amount, VerifyingKey};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::api::bytes::{decode, encode, hex};
use crate::api::error::ApiError;
use crate::chain::Validator;
use crate::clock::now_ms;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    wallet_key: String,
    validator_key: String,
    model: Option<String>,
    os_version: Option<String>,
    app_version: Option<String>,
    #[serde(default)]
    metadata: Value,
}

#[derive(Debug, Serialize)]
pub struct RegisterResponse {
    device_id: String,
    account: String,
    server_key: String,
    new_device: bool,
    faucet_units: u64,
}

pub async fn handle(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<RegisterResponse>, ApiError> {
    let wallet_key = parse_key("wallet_key", &request.wallet_key)?;
    let validator_bytes = decode("validator_key", &request.validator_key)?;
    let validator_key =
        VerifyingKey::ml_dsa_65(&validator_bytes).map_err(|error| ApiError::invalid(&error))?;
    let account = AccountId::from_key(&wallet_key);
    let device_id = hex(account.as_bytes());
    let faucet = state.config.faucet_units;
    let (new_device, server_key) = {
        let mut chain = state.chain()?;
        let new_device = chain.add_validator(
            device_id.clone(),
            Validator {
                key: validator_key,
                account,
            },
        );
        if new_device {
            chain.queue_mint(account, Amount::new(faucet));
        }
        (new_device, encode(chain.server_key()))
    };
    let metadata = request.metadata.to_string();
    state.db.with(|connection| {
        connection.execute(
            "INSERT INTO devices (device_id, name, wallet_key, validator_key, model, os_version,
                app_version, registered_at_ms, last_seen_ms, metadata)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?9)
             ON CONFLICT (device_id) DO UPDATE SET name = ?2, validator_key = ?4, model = ?5,
                os_version = ?6, app_version = ?7, last_seen_ms = ?8, metadata = ?9",
            rusqlite::params![
                device_id,
                Option::<String>::None,
                wallet_key.as_bytes(),
                validator_bytes,
                request.model,
                request.os_version,
                request.app_version,
                now_ms(),
                metadata,
            ],
        )
    })?;
    Ok(Json(RegisterResponse {
        account: encode(account.as_bytes()),
        device_id,
        server_key,
        new_device,
        faucet_units: if new_device { faucet } else { 0 },
    }))
}

fn parse_key(field: &str, value: &str) -> Result<VerifyingKey, ApiError> {
    VerifyingKey::ml_dsa_65(&decode(field, value)?).map_err(|error| ApiError::invalid(&error))
}
