use rusqlite::Connection;

use crate::api::post_view::query;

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
                received_at_ms) VALUES (x'aa', x'00', 'alice', 2, 'hi', x'10', 0, x'aa', 1);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms) VALUES (x'bb', x'00', 'bob', 2, 'yo', x'11', 0, x'bb', 2);",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

fn authors(connection: &Connection, viewer: &str) -> Vec<String> {
    query(
        connection,
        viewer,
        "1 = 1",
        "ORDER BY p.received_at_ms",
        &[],
    )
    .unwrap_or_default()
    .into_iter()
    .map(|post| post.author)
    .collect()
}

#[test]
fn hides_a_private_account_from_strangers() {
    let connection = database();
    assert_eq!(authors(&connection, ""), vec!["bob"]);
    assert_eq!(authors(&connection, "carol"), vec!["bob"]);
}

#[test]
fn shows_a_private_account_to_itself() {
    assert_eq!(authors(&database(), "alice"), vec!["alice", "bob"]);
}

#[test]
fn shows_a_private_account_to_accepted_followers_only() {
    let connection = database();
    let follow = |state: u8| {
        connection
            .execute(
                "INSERT OR REPLACE INTO follows VALUES ('carol', 'alice', ?1, 1)",
                [state],
            )
            .unwrap_or_else(|e| unreachable!("{e}"));
    };
    follow(2);
    assert_eq!(authors(&connection, "carol"), vec!["bob"]);
    follow(1);
    assert_eq!(authors(&connection, "carol"), vec!["alice", "bob"]);
}

#[test]
fn hides_a_story_once_it_has_expired() {
    let connection = database();
    connection
        .execute_batch(
            "INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms, expires_ms) VALUES (x'cc', x'00', 'bob', 3, '', x'12', 0, x'cc', 3, 4);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms, expires_ms)
                VALUES (x'dd', x'00', 'bob', 3, '', x'13', 0, x'dd', 4, 99999999999999);",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    let stories: Vec<String> = query(&connection, "", "p.kind = 3", "", &[])
        .unwrap_or_default()
        .into_iter()
        .map(|post| post.id)
        .collect();
    assert_eq!(stories, vec!["dd"]);
}

#[test]
fn counts_likes_and_comments_and_tells_the_viewer_what_they_liked() {
    let connection = database();
    connection
        .execute_batch(
            "INSERT INTO likes (post, account, active, updated_ms) VALUES (x'bb', 'alice', 1, 1);
             INSERT INTO likes (post, account, active, updated_ms) VALUES (x'bb', 'carol', 1, 1);
             INSERT INTO likes (post, account, active, updated_ms) VALUES (x'bb', 'dan', 0, 1);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, parent, root,
                received_at_ms) VALUES (x'cc', x'00', 'alice', 4, 'top', x'12', 0, x'bb', x'bb', 3);",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    let bob = |viewer: &str| {
        query(&connection, viewer, "p.id = x'bb'", "", &[])
            .unwrap_or_default()
            .pop()
            .unwrap_or_else(|| unreachable!("bob's post is public"))
    };
    let seen = bob("alice");
    assert_eq!(
        (seen.likes, seen.liked, seen.comments, seen.reposts),
        (2, true, 1, 0)
    );
    assert!(!bob("dan").liked);
}
