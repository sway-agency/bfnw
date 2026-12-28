use axum::http::StatusCode;
use rusqlite::Connection;

use crate::api::follows::settle;
use crate::clock::now_ms;

const SCHEMA: &str = include_str!("../../schema.sql");

fn database() -> Connection {
    let connection = Connection::open_in_memory().unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(SCHEMA)
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(
            "INSERT INTO follows VALUES ('bob', 'alice', 1, 1);
             INSERT INTO follows VALUES ('carol', 'alice', 2, 1);
             INSERT INTO circle_keys VALUES ('alice', 'alice', 1, x'00');
             INSERT INTO circle_keys VALUES ('alice', 'bob', 1, x'01');",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

fn decide(connection: &Connection, follower: &str, accepts: bool) -> Result<u8, StatusCode> {
    decide_at(connection, follower, accepts, now_ms())
}

fn decide_at(
    connection: &Connection,
    follower: &str,
    accepts: bool,
    signed_at_ms: u64,
) -> Result<u8, StatusCode> {
    settle(connection, "alice", follower, accepts, signed_at_ms)
        .unwrap_or_else(|e| unreachable!("{e}"))
        .map_err(|error| error.code())
}

fn count(connection: &Connection, sql: &str) -> u64 {
    connection
        .query_row(sql, [], |row| row.get(0))
        .unwrap_or_else(|e| unreachable!("{e}"))
}

#[test]
fn removes_an_accepted_follower_and_their_circle_key() {
    let connection = database();
    assert_eq!(decide(&connection, "bob", false), Ok(0));
    assert_eq!(
        count(
            &connection,
            "SELECT active FROM follows WHERE follower = 'bob'"
        ),
        0
    );
    assert_eq!(
        count(
            &connection,
            "SELECT COUNT(*) FROM circle_keys WHERE member = 'bob'"
        ),
        0
    );
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM circle_keys"), 1);
}

#[test]
fn still_accepts_or_declines_a_pending_request() {
    let connection = database();
    let signed_at_ms = now_ms();
    assert_eq!(decide_at(&connection, "carol", true, signed_at_ms), Ok(1));
    assert_eq!(
        decide_at(&connection, "carol", false, signed_at_ms.saturating_add(1)),
        Ok(0)
    );
}

#[test]
fn refuses_a_decision_about_someone_who_never_asked() {
    let connection = database();
    assert_eq!(
        decide(&connection, "dan", false),
        Err(StatusCode::NOT_FOUND)
    );
    assert_eq!(decide(&connection, "bob", true), Err(StatusCode::NOT_FOUND));
}
