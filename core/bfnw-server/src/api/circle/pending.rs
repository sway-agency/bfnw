use rusqlite::Connection;

use crate::api::circle::current_epoch;
use crate::api::profile_card::{Card, cards};

const FOLLOWER: &str = "JOIN follows f ON f.follower = sa.account";

const WITHOUT_KEY: &str = "f.followee = :owner AND f.active = 1 AND NOT EXISTS (
        SELECT 1 FROM circle_keys ck WHERE ck.owner = :owner AND ck.member = sa.account
            AND ck.epoch = :epoch)";

pub fn pending_cards(connection: &Connection, owner: &str) -> rusqlite::Result<Vec<Card>> {
    let epoch = current_epoch(connection, owner)?;
    cards(
        connection,
        FOLLOWER,
        WITHOUT_KEY,
        "ORDER BY f.updated_ms",
        &[(":owner", &owner), (":epoch", &epoch)],
    )
}
