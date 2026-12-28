use rusqlite::Connection;

use crate::api::verify::exact_matches;

const SCHEMA: &str = include_str!("../../schema.sql");

fn database() -> Connection {
    let connection = Connection::open_in_memory().unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(SCHEMA)
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(
            "INSERT INTO social_accounts (account, social_key, username, name, private, token_hash,
                updated_ms, created_ms) VALUES ('alice', x'00', 'alice', '', 1, x'01', 1, 1),
                ('bob', x'00', 'bob', 'Bob', 0, x'02', 1, 1);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms, sealed) VALUES (x'aa', x'00', 'alice', 0, '', x'70', 0, x'aa', 1, 1);
             INSERT INTO post_hints VALUES (x'aa', x'99');
             INSERT INTO posts (id, bytes, author, kind, media, text, text_hash, origin, root,
                received_at_ms) VALUES (x'bb', x'00', 'bob', 0, x'99', '', x'71', 0, x'bb', 2);",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

#[test]
fn counts_a_sealed_post_whose_hint_matches_as_a_private_match() {
    let (exact, private) =
        exact_matches(&database(), &[0x99]).unwrap_or_else(|e| unreachable!("{e}"));
    let ids: Vec<String> = exact.into_iter().map(|post| post.id).collect();
    assert_eq!((ids, private), (vec!["bb".to_owned()], 1));
}

#[test]
fn never_matches_a_sealed_post_by_its_commitment() {
    let (exact, private) =
        exact_matches(&database(), &[0x70]).unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!((exact.len(), private), (0, 0));
}
