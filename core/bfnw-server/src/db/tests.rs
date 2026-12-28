use rusqlite::Connection;

use crate::db::prepare;

const OLD_TABLES: &str = "CREATE TABLE posts (
        id BLOB PRIMARY KEY, bytes BLOB NOT NULL, author TEXT NOT NULL, kind INTEGER NOT NULL,
        media BLOB, cover BLOB, text TEXT NOT NULL, text_hash BLOB NOT NULL,
        origin INTEGER NOT NULL, parent BLOB, root BLOB NOT NULL, created_ms INTEGER,
        received_at_ms INTEGER, expires_ms INTEGER, check_us INTEGER, block_height INTEGER,
        included_at_ms INTEGER);
    CREATE TABLE social_accounts (
        account TEXT PRIMARY KEY, social_key BLOB NOT NULL, username TEXT NOT NULL UNIQUE,
        name TEXT NOT NULL, bio TEXT NOT NULL DEFAULT '', avatar BLOB,
        private INTEGER NOT NULL DEFAULT 0, token_hash BLOB NOT NULL,
        updated_ms INTEGER NOT NULL, created_ms INTEGER NOT NULL);
    INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root)
        VALUES (x'aa', x'00', 'alice', 2, 'kept', x'10', 0, x'aa');
    INSERT INTO social_accounts (account, social_key, username, name, token_hash, updated_ms,
        created_ms) VALUES ('alice', x'00', 'alice', 'Alice', x'01', 1, 1);";

fn old_database() -> Connection {
    let connection = Connection::open_in_memory().unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(OLD_TABLES)
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

#[test]
fn adds_the_sealing_columns_to_an_old_database_and_keeps_its_rows() {
    let connection = old_database();
    prepare(&connection).unwrap_or_else(|e| unreachable!("{e}"));
    let post: (String, u8) = connection
        .query_row(
            "SELECT text, sealed FROM posts WHERE id = x'aa'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(post, ("kept".to_owned(), 0));
    connection
        .execute(
            "UPDATE social_accounts SET seal_key = x'01', face_commitment = x'02',
                profile_signature = x'03', details_envelope = x'04', details_epoch = 1",
            [],
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
}

#[test]
fn prepares_the_same_database_twice_without_error() {
    let connection = old_database();
    prepare(&connection).unwrap_or_else(|e| unreachable!("{e}"));
    prepare(&connection).unwrap_or_else(|e| unreachable!("{e}"));
    let hints: u64 = connection
        .query_row("SELECT COUNT(*) FROM post_hints", [], |row| row.get(0))
        .unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(hints, 0);
}
