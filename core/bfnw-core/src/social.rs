use crate::{AccountId, PostId};

const FOLLOW_DOMAIN: &[u8] = b"bfnw/follow/v0";
const DECISION_DOMAIN: &[u8] = b"bfnw/follow-decision/v0";
const LIKE_DOMAIN: &[u8] = b"bfnw/like/v0";

#[must_use]
pub fn follow_message(
    account: &AccountId,
    target: &AccountId,
    follows: bool,
    timestamp_ms: u64,
) -> Vec<u8> {
    pair_message(FOLLOW_DOMAIN, account, target, follows, timestamp_ms)
}

#[must_use]
pub fn follow_decision_message(
    owner: &AccountId,
    follower: &AccountId,
    accepts: bool,
    timestamp_ms: u64,
) -> Vec<u8> {
    pair_message(DECISION_DOMAIN, owner, follower, accepts, timestamp_ms)
}

#[must_use]
pub fn like_message(account: &AccountId, post: &PostId, likes: bool, timestamp_ms: u64) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(LIKE_DOMAIN);
    bytes.extend_from_slice(account.as_bytes());
    bytes.extend_from_slice(post.as_bytes());
    bytes.push(u8::from(likes));
    bytes.extend_from_slice(&timestamp_ms.to_be_bytes());
    bytes
}

fn pair_message(
    domain: &[u8],
    first: &AccountId,
    second: &AccountId,
    flag: bool,
    timestamp_ms: u64,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(domain);
    bytes.extend_from_slice(first.as_bytes());
    bytes.extend_from_slice(second.as_bytes());
    bytes.push(u8::from(flag));
    bytes.extend_from_slice(&timestamp_ms.to_be_bytes());
    bytes
}

#[cfg(test)]
mod tests;
