use rusqlite::Connection;

use crate::api::sealed_media::{SealedFile, fetch, store};

const SCHEMA: &str = include_str!("../../schema.sql");

fn database() -> Connection {
    let connection = Connection::open_in_memory().unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(SCHEMA)
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(
            "INSERT INTO follows VALUES ('bob', 'alice', 1, 1);
             INSERT INTO follows VALUES ('carol', 'alice', 2, 1);",
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    let file = SealedFile {
        mime: "image/jpeg".to_owned(),
        epoch: 2,
        bytes: vec![1, 2, 3],
    };
    store(&connection, "alice", &[0xaa], &file).unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

fn seen_by(connection: &Connection, viewer: &str) -> Option<(String, u64, Vec<u8>)> {
    fetch(connection, viewer, "alice", &[0xaa])
        .unwrap_or_else(|e| unreachable!("{e}"))
        .map(|file| (file.mime, file.epoch, file.bytes))
}

#[test]
fn gives_a_sealed_file_to_its_owner_and_accepted_followers() {
    let connection = database();
    let expected = Some(("image/jpeg".to_owned(), 2, vec![1, 2, 3]));
    assert_eq!(seen_by(&connection, "alice"), expected);
    assert_eq!(seen_by(&connection, "bob"), expected);
}

#[test]
fn hides_a_sealed_file_from_pending_followers_and_strangers() {
    let connection = database();
    assert_eq!(seen_by(&connection, "carol"), None);
    assert_eq!(seen_by(&connection, "dan"), None);
    assert_eq!(seen_by(&connection, ""), None);
}

#[test]
fn replaces_a_sealed_file_uploaded_again_under_a_new_epoch() {
    let connection = database();
    let file = SealedFile {
        mime: "image/png".to_owned(),
        epoch: 3,
        bytes: vec![9],
    };
    store(&connection, "alice", &[0xaa], &file).unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(
        seen_by(&connection, "bob"),
        Some(("image/png".to_owned(), 3, vec![9]))
    );
}
