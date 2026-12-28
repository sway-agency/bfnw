use rusqlite::{Connection, OptionalExtension};

use crate::api::circle::current_epoch;
use crate::api::error::ApiError;

#[derive(Debug)]
pub struct MemberKey {
    pub member: String,
    pub wrapped: Vec<u8>,
}

#[derive(Debug)]
pub struct CircleUpdate {
    pub epoch: u64,
    pub replace: bool,
    pub keys: Vec<MemberKey>,
}

pub fn update(
    connection: &Connection,
    owner: &str,
    circle: &CircleUpdate,
) -> rusqlite::Result<Result<(), ApiError>> {
    for key in &circle.keys {
        if !may_hold_key(connection, owner, &key.member)? {
            return Ok(Err(ApiError::bad_request(format!(
                "{} is not an accepted follower",
                key.member
            ))));
        }
    }
    let holds_owner = circle.keys.iter().any(|key| key.member == owner);
    if circle.replace && !holds_owner {
        return Ok(Err(ApiError::bad_request(
            "a new circle key is also wrapped for its owner".to_owned(),
        )));
    }
    let current = current_epoch(connection, owner)?;
    let extends = circle.epoch == current || (current == 0 && holds_owner);
    if !circle.replace && !extends {
        return Ok(Err(ApiError::bad_request(format!(
            "the circle is at epoch {current}"
        ))));
    }
    if circle.replace {
        connection.execute("DELETE FROM circle_keys WHERE owner = ?1", [owner])?;
    }
    for key in &circle.keys {
        connection.execute(
            "INSERT INTO circle_keys (owner, member, epoch, wrapped) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (owner, member) DO UPDATE SET epoch = ?3, wrapped = ?4",
            rusqlite::params![owner, key.member, circle.epoch, key.wrapped],
        )?;
    }
    Ok(Ok(()))
}

fn may_hold_key(connection: &Connection, owner: &str, member: &str) -> rusqlite::Result<bool> {
    if member == owner {
        return Ok(true);
    }
    Ok(connection
        .query_row(
            "SELECT 1 FROM follows WHERE follower = ?1 AND followee = ?2 AND active = 1",
            [member, owner],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}
