use rusqlite::Connection;

use crate::api::profiles::{list, search_profiles};

const SCHEMA: &str = include_str!("../../schema.sql");

fn database() -> Connection {
    let connection = Connection::open_in_memory().unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(SCHEMA)
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(
            "INSERT INTO social_accounts (account, social_key, username, name, bio, avatar, private,
                token_hash, updated_ms, created_ms)
                VALUES ('aaaa11223344', x'00', 'theo', 'Théo Martin', 'Chiens', x'01', 1, x'01', 1, 1);
             INSERT INTO social_accounts (account, social_key, username, name, bio, private,
                token_hash, updated_ms, created_ms)
                VALUES ('bbbb55667788', x'00', 'camille.voyage', 'Camille', 'Voyages', 0, x'02', 1, 1);",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

fn json(connection: &Connection, viewer: &str, account: &str) -> serde_json::Value {
    let found = list(
        connection,
        "WHERE sa.account = :account",
        &[(":viewer", &viewer), (":account", &account)],
    )
    .unwrap_or_default();
    serde_json::to_value(&found).unwrap_or_default()[0].clone()
}

#[test]
fn shows_a_stranger_only_the_username_and_the_end_of_the_address() {
    let theo = json(&database(), "carol", "aaaa11223344");
    assert_eq!(theo["username"], "theo");
    assert_eq!(theo["short_address"], "223344");
    assert_eq!(theo["name"], serde_json::Value::Null);
    assert_eq!(theo["bio"], serde_json::Value::Null);
    assert_eq!(theo["avatar"], serde_json::Value::Null);
    assert_eq!(theo["followers"], serde_json::Value::Null);
}

#[test]
fn shows_a_private_profile_to_an_accepted_follower() {
    let connection = database();
    connection
        .execute(
            "INSERT INTO follows VALUES ('carol', 'aaaa11223344', 1, 1)",
            [],
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    let theo = json(&connection, "carol", "aaaa11223344");
    assert_eq!(theo["name"], "Théo Martin");
    assert_eq!(theo["followers"], 1);
}

fn usernames(words: &str) -> Vec<String> {
    let found = search_profiles(&database(), "carol", words).unwrap_or_default();
    serde_json::to_value(&found)
        .unwrap_or_default()
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|profile| profile["username"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn finds_a_profile_by_username_or_by_the_name_of_a_public_account() {
    assert_eq!(usernames("cami"), vec!["camille.voyage"]);
    assert_eq!(usernames("the"), vec!["theo"]);
    assert_eq!(usernames("martin"), Vec::<String>::new());
    assert_eq!(usernames("_"), Vec::<String>::new());
}
