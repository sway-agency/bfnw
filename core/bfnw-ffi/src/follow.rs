use bfnw_core::{AccountId, PostId, follow_decision_message, follow_message, like_message};

use crate::CoreError;

fn account(bytes: &[u8]) -> Result<AccountId, CoreError> {
    AccountId::from_slice(bytes).ok_or(CoreError::InvalidAccount)
}

#[uniffi::export]
pub fn follow_bytes(
    account_id: Vec<u8>,
    target: Vec<u8>,
    follows: bool,
    timestamp_ms: u64,
) -> Result<Vec<u8>, CoreError> {
    Ok(follow_message(
        &account(&account_id)?,
        &account(&target)?,
        follows,
        timestamp_ms,
    ))
}

#[uniffi::export]
pub fn like_bytes(
    account_id: Vec<u8>,
    post_id: Vec<u8>,
    likes: bool,
    timestamp_ms: u64,
) -> Result<Vec<u8>, CoreError> {
    let post = PostId::from_slice(&post_id).ok_or(CoreError::InvalidPost)?;
    Ok(like_message(
        &account(&account_id)?,
        &post,
        likes,
        timestamp_ms,
    ))
}

#[uniffi::export]
pub fn follow_decision_bytes(
    owner: Vec<u8>,
    follower: Vec<u8>,
    accepts: bool,
    timestamp_ms: u64,
) -> Result<Vec<u8>, CoreError> {
    Ok(follow_decision_message(
        &account(&owner)?,
        &account(&follower)?,
        accepts,
        timestamp_ms,
    ))
}

#[cfg(test)]
mod tests;
