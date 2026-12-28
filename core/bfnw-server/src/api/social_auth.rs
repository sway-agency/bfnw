use axum::http::{HeaderMap, StatusCode};
use bfnw_core::{VerifyingKey, content_hash};
use rusqlite::OptionalExtension;

use crate::api::error::ApiError;
use crate::state::AppState;

const TOKEN_HEADER: &str = "x-social-token";

pub struct SocialAccount {
    pub account: String,
    pub key: VerifyingKey,
}

pub fn viewer(state: &AppState, headers: &HeaderMap) -> Result<Option<SocialAccount>, ApiError> {
    let Some(token) = headers
        .get(TOKEN_HEADER)
        .and_then(|value| value.to_str().ok())
    else {
        return Ok(None);
    };
    let digest = content_hash(token.as_bytes());
    let found: Option<(String, Vec<u8>)> = state.db.with(|connection| {
        connection
            .query_row(
                "SELECT account, social_key FROM social_accounts WHERE token_hash = ?1",
                [&digest[..]],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
    })?;
    let account = found.and_then(|(account, key)| {
        let key = VerifyingKey::ml_dsa_65(&key).ok()?;
        Some(SocialAccount { account, key })
    });
    session(true, account)
}

pub fn session(
    sent_token: bool,
    account: Option<SocialAccount>,
) -> Result<Option<SocialAccount>, ApiError> {
    if sent_token && account.is_none() {
        return Err(ApiError::status(
            StatusCode::UNAUTHORIZED,
            "unknown session, create your profile again",
        ));
    }
    Ok(account)
}

pub fn require(state: &AppState, headers: &HeaderMap) -> Result<SocialAccount, ApiError> {
    viewer(state, headers)?
        .ok_or_else(|| ApiError::status(StatusCode::UNAUTHORIZED, "create your profile first"))
}

pub fn viewer_id(state: &AppState, headers: &HeaderMap) -> Result<String, ApiError> {
    Ok(viewer(state, headers)?
        .map(|viewer| viewer.account)
        .unwrap_or_default())
}

#[cfg(test)]
mod tests;
