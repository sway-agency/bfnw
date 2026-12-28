use rusqlite::Connection;

use crate::api::likes::{likers, record};

const SCHEMA: &str = include_str!("../../schema.sql");

fn database() -> Connection {
    let connection = Connection::open_in_memory().unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(SCHEMA)
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(
            "INSERT INTO social_accounts (account, social_key, username, name, private, token_hash,
                updated_ms, created_ms) VALUES ('alice', x'00', 'alice', 'Alice', 0, x'01', 1, 1);
             INSERT INTO social_accounts (account, social_key, username, name, private, token_hash,
                updated_ms, created_ms) VALUES ('bob', x'00', 'bob', 'Bob', 0, x'02', 1, 1);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms) VALUES (x'aa', x'00', 'alice', 0, 'mine', x'10', 0, x'aa', 1);",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

fn usernames(connection: &Connection, viewer: &str) -> Option<Vec<String>> {
    likers(connection, viewer, &[0xaa])
        .unwrap_or_else(|e| unreachable!("{e}"))
        .map(|profiles| {
            profiles
                .into_iter()
                .map(|profile| profile.username)
                .collect()
        })
}

#[test]
fn shows_who_liked_a_post_to_its_author_only() {
    let connection = database();
    record(&connection, "bob", &[0xaa], true, 5).unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(
        usernames(&connection, "alice"),
        Some(vec!["bob".to_owned()])
    );
    assert_eq!(usernames(&connection, "bob"), None);
}

#[test]
fn takes_a_like_back() {
    let connection = database();
    record(&connection, "bob", &[0xaa], true, 5).unwrap_or_else(|e| unreachable!("{e}"));
    record(&connection, "bob", &[0xaa], false, 6).unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(usernames(&connection, "alice"), Some(Vec::new()));
}
