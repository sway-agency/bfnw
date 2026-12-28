mod store;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use bfnw_core::{
    AccountId, ProfileCard, ProfileDetails, ProfileFace, Signature, VerifyingKey, profile_message,
};
use serde::{Deserialize, Serialize};

use crate::api::bytes::{decode, hash32, hex};
use crate::api::error::ApiError;
use crate::api::media::unhex;
use crate::state::AppState;

use store::{Registration, SealedDetails, admit, store};

#[derive(Debug, Deserialize)]
pub struct ProfileRequest {
    social_key: String,
    username: String,
    seal_key: String,
    name: Option<String>,
    bio: Option<String>,
    avatar: Option<String>,
    commitment: Option<String>,
    details_envelope: Option<String>,
    details_epoch: Option<u64>,
    timestamp_ms: u64,
    signature: String,
}

#[derive(Debug, Serialize)]
pub struct ProfileResponse {
    account: String,
    token: String,
}

pub async fn handle(
    State(state): State<AppState>,
    Json(request): Json<ProfileRequest>,
) -> Result<Json<ProfileResponse>, ApiError> {
    let card = card(&request)?;
    card.check().map_err(|error| ApiError::invalid(&error))?;
    let details = details(&request, &card)?;
    let key_bytes = decode("social_key", &request.social_key)?;
    let key = VerifyingKey::ml_dsa_65(&key_bytes).map_err(|error| ApiError::invalid(&error))?;
    let account_id = AccountId::from_key(&key);
    let signature_bytes = decode("signature", &request.signature)?;
    let signature =
        Signature::ml_dsa_65(&signature_bytes).map_err(|error| ApiError::invalid(&error))?;
    let message = profile_message(&account_id, &card, request.timestamp_ms);
    key.verify(&message, &signature)
        .map_err(|error| ApiError::invalid(&error))?;
    let account = hex(account_id.as_bytes());
    let token = random_token()?;
    let registration = Registration {
        account: &account,
        key: &key_bytes,
        card: &card,
        details: details.as_ref(),
        signature: &signature_bytes,
        signed_at_ms: request.timestamp_ms,
        token: &token,
    };
    state.db.with(|connection| {
        let transaction = connection.unchecked_transaction()?;
        let outcome = admit(&transaction, &account, &card, request.timestamp_ms)?;
        if outcome.is_ok() {
            store(&transaction, &registration)?;
            transaction.commit()?;
        }
        Ok(outcome)
    })??;
    Ok(Json(ProfileResponse { account, token }))
}

fn card(request: &ProfileRequest) -> Result<ProfileCard, ApiError> {
    let face = match &request.commitment {
        Some(commitment) => ProfileFace::Sealed {
            commitment: hash32("commitment", commitment)?,
        },
        None => ProfileFace::Open(ProfileDetails {
            name: request.name.clone().unwrap_or_default(),
            bio: request.bio.clone().unwrap_or_default(),
            avatar: request
                .avatar
                .as_deref()
                .map(|avatar| hash32("avatar", avatar))
                .transpose()?,
        }),
    };
    Ok(ProfileCard {
        username: request.username.clone(),
        seal_key: unhex(&request.seal_key)?,
        face,
    })
}

fn details(
    request: &ProfileRequest,
    card: &ProfileCard,
) -> Result<Option<SealedDetails>, ApiError> {
    if !card.private() {
        return Ok(None);
    }
    match (&request.details_envelope, request.details_epoch) {
        (Some(envelope), Some(epoch)) => Ok(Some(SealedDetails {
            envelope: unhex(envelope)?,
            epoch,
        })),
        _ => Err(ApiError::bad_request(
            "a sealed profile comes with its details envelope and epoch".to_owned(),
        )),
    }
}

fn random_token() -> Result<String, ApiError> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes)
        .map_err(|_| ApiError::status(StatusCode::SERVICE_UNAVAILABLE, "randomness unavailable"))?;
    Ok(hex(&bytes))
}
