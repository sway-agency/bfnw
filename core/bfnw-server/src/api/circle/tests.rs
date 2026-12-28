use axum::http::StatusCode;
use rusqlite::Connection;

use crate::api::circle::{CircleUpdate, MemberKey, current_epoch, pending_cards, update};

const SCHEMA: &str = include_str!("../../schema.sql");

fn database() -> Connection {
    let connection = Connection::open_in_memory().unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(SCHEMA)
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(
            "INSERT INTO social_accounts (account, social_key, username, name, private, token_hash,
                updated_ms, created_ms, seal_key, profile_signature) VALUES
                ('bob', x'00', 'bob', 'Bob', 0, x'02', 1, 1, x'b0', x'b1'),
                ('carol', x'00', 'carol', 'Carol', 0, x'03', 1, 1, x'c0', x'c1'),
                ('dan', x'00', 'dan', 'Dan', 0, x'04', 1, 1, NULL, NULL),
                ('erin', x'00', 'erin', 'Erin', 0, x'05', 1, 1, x'e0', x'e1');
             INSERT INTO follows VALUES ('bob', 'alice', 1, 1);
             INSERT INTO follows VALUES ('carol', 'alice', 1, 2);
             INSERT INTO follows VALUES ('dan', 'alice', 1, 3);
             INSERT INTO follows VALUES ('erin', 'alice', 2, 4);",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

fn circle(epoch: u64, replace: bool, members: &[&str]) -> CircleUpdate {
    CircleUpdate {
        epoch,
        replace,
        keys: members
            .iter()
            .map(|member| MemberKey {
                member: (*member).to_owned(),
                wrapped: member.as_bytes().to_vec(),
            })
            .collect(),
    }
}

fn apply(connection: &Connection, update_with: &CircleUpdate) -> Option<StatusCode> {
    update(connection, "alice", update_with)
        .unwrap_or_else(|e| unreachable!("{e}"))
        .err()
        .map(|error| error.code())
}

fn members(connection: &Connection) -> Vec<(String, u64)> {
    let mut statement = connection
        .prepare("SELECT member, epoch FROM circle_keys WHERE owner = 'alice' ORDER BY member")
        .unwrap_or_else(|e| unreachable!("{e}"));
    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .and_then(Iterator::collect)
        .unwrap_or_else(|e| unreachable!("{e}"))
}

#[test]
fn refuses_a_key_for_someone_who_is_not_an_accepted_follower() {
    let connection = database();
    assert_eq!(
        apply(&connection, &circle(1, true, &["alice", "erin"])),
        Some(StatusCode::BAD_REQUEST)
    );
    assert_eq!(
        apply(&connection, &circle(1, true, &["alice", "zoe"])),
        Some(StatusCode::BAD_REQUEST)
    );
    assert_eq!(members(&connection), Vec::new());
}

#[test]
fn replaces_every_key_of_the_circle_on_a_new_epoch() {
    let connection = database();
    assert_eq!(
        apply(&connection, &circle(1, true, &["alice", "bob", "carol"])),
        None
    );
    assert_eq!(
        apply(&connection, &circle(2, true, &["alice", "bob"])),
        None
    );
    assert_eq!(
        members(&connection),
        vec![("alice".to_owned(), 2), ("bob".to_owned(), 2)]
    );
    assert_eq!(current_epoch(&connection, "alice").unwrap_or_default(), 2);
}

#[test]
fn refuses_a_new_epoch_without_the_owner_key() {
    let connection = database();
    assert_eq!(
        apply(&connection, &circle(1, true, &["bob"])),
        Some(StatusCode::BAD_REQUEST)
    );
}

#[test]
fn adds_a_member_only_at_the_current_epoch() {
    let connection = database();
    assert_eq!(
        apply(&connection, &circle(1, false, &["alice", "bob"])),
        None
    );
    assert_eq!(
        apply(&connection, &circle(2, false, &["carol"])),
        Some(StatusCode::BAD_REQUEST)
    );
    assert_eq!(apply(&connection, &circle(1, false, &["carol"])), None);
    assert_eq!(members(&connection).len(), 3);
}

#[test]
fn lists_accepted_followers_with_a_seal_key_still_missing_the_current_key() {
    let connection = database();
    assert_eq!(
        apply(&connection, &circle(2, true, &["alice", "bob"])),
        None
    );
    let pending: Vec<String> = pending_cards(&connection, "alice")
        .unwrap_or_else(|e| unreachable!("{e}"))
        .into_iter()
        .map(|card| card.account)
        .collect();
    assert_eq!(pending, vec!["carol"]);
}
