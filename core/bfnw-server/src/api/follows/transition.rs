use rusqlite::{Connection, OptionalExtension};

use crate::api::error::ApiError;
use crate::clock::now_ms;
use crate::freshness;

use super::{ACTIVE, NONE, PENDING};

pub fn settle(
    connection: &Connection,
    owner: &str,
    follower: &str,
    accepts: bool,
    signed_at_ms: u64,
) -> rusqlite::Result<Result<u8, ApiError>> {
    let (next, required) = if accepts {
        (ACTIVE, &[PENDING][..])
    } else {
        (NONE, &[PENDING, ACTIVE][..])
    };
    let outcome = transition(connection, follower, owner, next, signed_at_ms, required)?;
    if outcome.is_ok() && !accepts {
        connection.execute(
            "DELETE FROM circle_keys WHERE owner = ?1 AND member = ?2",
            [owner, follower],
        )?;
    }
    Ok(outcome.map(|()| next))
}

pub fn transition(
    connection: &Connection,
    source: &str,
    target: &str,
    next: u8,
    signed_at_ms: u64,
    required: &[u8],
) -> rusqlite::Result<Result<(), ApiError>> {
    let current: Option<(u8, u64)> = connection
        .query_row(
            "SELECT active, updated_ms FROM follows WHERE follower = ?1 AND followee = ?2",
            (source, target),
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let state = current.map(|(active, _)| active);
    if !required.is_empty() && !state.is_some_and(|state| required.contains(&state)) {
        return Ok(Err(ApiError::not_found("follow request")));
    }
    if let Err(reason) = freshness::check(now_ms(), signed_at_ms, current.map(|(_, at)| at)) {
        return Ok(Err(ApiError::bad_request(reason.to_owned())));
    }
    connection.execute(
        "INSERT INTO follows (follower, followee, active, updated_ms) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (follower, followee) DO UPDATE SET active = ?3, updated_ms = ?4",
        (source, target, next, signed_at_ms),
    )?;
    Ok(Ok(()))
}
