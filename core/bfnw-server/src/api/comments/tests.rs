use rusqlite::Connection;

use crate::api::comments::thread;

const SCHEMA: &str = include_str!("../../schema.sql");

fn database() -> Connection {
    let connection = Connection::open_in_memory().unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(SCHEMA)
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(
            "INSERT INTO social_accounts (account, social_key, username, name, private, token_hash,
                updated_ms, created_ms) VALUES ('alice', x'00', 'alice', 'Alice', 1, x'01', 1, 1);
             INSERT INTO social_accounts (account, social_key, username, name, private, token_hash,
                updated_ms, created_ms) VALUES ('bob', x'00', 'bob', 'Bob', 0, x'02', 1, 1);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms) VALUES (x'aa', x'00', 'alice', 0, 'mine', x'10', 0, x'aa', 1);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms) VALUES (x'bb', x'00', 'bob', 0, 'open', x'11', 0, x'bb', 2);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, parent, root,
                received_at_ms) VALUES (x'c2', x'00', 'bob', 4, 'second', x'12', 0, x'bb', x'bb', 4);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, parent, root,
                received_at_ms) VALUES (x'c1', x'00', 'alice', 4, 'first', x'13', 0, x'bb', x'bb', 3);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, parent, root,
                received_at_ms) VALUES (x'd1', x'00', 'bob', 0, 'open', x'14', 0, x'bb', x'bb', 5);",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

fn texts(viewer: &str, post: &[u8]) -> Option<Vec<String>> {
    thread(&database(), viewer, post)
        .unwrap_or_else(|e| unreachable!("{e}"))
        .map(|comments| comments.into_iter().map(|comment| comment.text).collect())
}

#[test]
fn lists_the_comments_of_a_post_oldest_first_even_from_a_private_account() {
    assert_eq!(
        texts("carol", &[0xbb]),
        Some(vec!["first".to_owned(), "second".to_owned()])
    );
}

#[test]
fn hides_the_comments_of_a_post_the_viewer_cannot_see() {
    assert_eq!(texts("carol", &[0xaa]), None);
    assert_eq!(texts("alice", &[0xaa]), Some(Vec::new()));
}
