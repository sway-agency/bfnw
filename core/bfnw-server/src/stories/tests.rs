use rusqlite::Connection;

use crate::stories::purge_expired;

const SCHEMA: &str = include_str!("../schema.sql");

fn database() -> Connection {
    let connection = Connection::open_in_memory().unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(SCHEMA)
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(
            "INSERT INTO media (hash, mime, bytes) VALUES (x'01', 'image/jpeg', x'00');
             INSERT INTO media (hash, mime, bytes) VALUES (x'02', 'image/jpeg', x'00');
             INSERT INTO media (hash, mime, bytes) VALUES (x'03', 'image/jpeg', x'00');
             INSERT INTO posts (id, bytes, author, kind, media, text, text_hash, origin, root,
                expires_ms) VALUES (x'a1', x'00', 'bob', 3, x'01', '', x'00', 1, x'a1', 10);
             INSERT INTO posts (id, bytes, author, kind, media, text, text_hash, origin, root,
                expires_ms) VALUES (x'a2', x'00', 'bob', 3, x'02', '', x'00', 1, x'a2', 10);
             INSERT INTO posts (id, bytes, author, kind, media, text, text_hash, origin, root)
                VALUES (x'a3', x'00', 'bob', 0, x'02', '', x'00', 1, x'a3');
             INSERT INTO posts (id, bytes, author, kind, media, text, text_hash, origin, root,
                expires_ms) VALUES (x'a4', x'00', 'bob', 3, x'03', '', x'00', 1, x'a4', 50);",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

fn stored(connection: &Connection) -> Vec<Vec<u8>> {
    let mut statement = connection
        .prepare("SELECT hash FROM media ORDER BY hash")
        .unwrap_or_else(|e| unreachable!("{e}"));
    statement
        .query_map([], |row| row.get(0))
        .unwrap_or_else(|e| unreachable!("{e}"))
        .filter_map(Result::ok)
        .collect()
}

#[test]
fn erases_the_file_of_an_expired_story_but_keeps_its_post() {
    let connection = database();
    assert_eq!(purge_expired(&connection, 20), Ok(1));
    assert_eq!(stored(&connection), vec![vec![2], vec![3]]);
    let posts: u32 = connection
        .query_row("SELECT COUNT(*) FROM posts", [], |row| row.get(0))
        .unwrap_or_default();
    assert_eq!(posts, 4);
}

#[test]
fn erases_the_sealed_file_of_an_expired_private_story() {
    let connection = database();
    connection
        .execute_batch(
            "INSERT INTO sealed_media (owner, hash, mime, epoch, bytes) VALUES ('eve', x'05', 'image/jpeg', 1, x'00');
             INSERT INTO sealed_media (owner, hash, mime, epoch, bytes) VALUES ('eve', x'06', 'image/jpeg', 1, x'00');
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root, expires_ms, sealed)
                VALUES (x'b1', x'00', 'eve', 3, '', x'00', 1, x'b1', 10, 1);
             INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root, sealed)
                VALUES (x'b2', x'00', 'eve', 0, '', x'00', 1, x'b2', 1);
             INSERT INTO post_hints (post, hash) VALUES (x'b1', x'05'), (x'b1', x'06'), (x'b2', x'06');",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    assert!(purge_expired(&connection, 20).is_ok());
    let mut statement = connection
        .prepare("SELECT hash FROM sealed_media ORDER BY hash")
        .unwrap_or_else(|e| unreachable!("{e}"));
    let kept: Vec<Vec<u8>> = statement
        .query_map([], |row| row.get(0))
        .unwrap_or_else(|e| unreachable!("{e}"))
        .filter_map(Result::ok)
        .collect();
    assert_eq!(kept, vec![vec![6]]);
}
