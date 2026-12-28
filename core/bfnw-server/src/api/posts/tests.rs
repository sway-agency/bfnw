use rusqlite::Connection;

use crate::api::posts::{kind_filter, list};

const SCHEMA: &str = include_str!("../../schema.sql");

fn database() -> Connection {
    let connection = Connection::open_in_memory().unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(SCHEMA)
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(
            "INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms) VALUES (x'aa', x'00', 'alice', 0, 'photo', x'10', 1, x'aa', 1);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms) VALUES (x'bb', x'00', 'bob', 2, 'sweet', x'11', 0, x'bb', 2);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms) VALUES (x'cc', x'00', 'bob', 3, '', x'12', 1, x'cc', 3);",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

fn ids(author: Option<&str>, kinds: Option<&str>) -> Vec<String> {
    let kinds = kind_filter(kinds).unwrap_or_else(|_| unreachable!("valid kinds"));
    list(&database(), "", author, false, &kinds, 10)
        .unwrap_or_else(|e| unreachable!("{e}"))
        .into_iter()
        .map(|post| post.id)
        .collect()
}

#[test]
fn lists_every_post_but_stories_by_default() {
    assert_eq!(ids(None, None), vec!["bb", "aa"]);
}

#[test]
fn filters_by_author_and_kind() {
    assert_eq!(ids(Some("bob"), Some("2,3")), vec!["cc", "bb"]);
    assert_eq!(ids(None, Some("0")), vec!["aa"]);
}

#[test]
fn refuses_a_kind_that_is_not_a_number() {
    assert!(kind_filter(Some("0; DROP TABLE posts")).is_err());
}
