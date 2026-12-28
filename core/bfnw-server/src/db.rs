use std::sync::Mutex;

use rusqlite::Connection;
use serde_json::Value;

use crate::clock::now_ms;
use crate::error::ServerError;

const SCHEMA: &str = include_str!("schema.sql");

const ADDED_COLUMNS: [(&str, &str, &str); 6] = [
    ("posts", "sealed", "INTEGER NOT NULL DEFAULT 0"),
    ("social_accounts", "seal_key", "BLOB"),
    ("social_accounts", "face_commitment", "BLOB"),
    ("social_accounts", "profile_signature", "BLOB"),
    ("social_accounts", "details_envelope", "BLOB"),
    ("social_accounts", "details_epoch", "INTEGER"),
];

#[derive(Debug)]
pub struct Db {
    connection: Mutex<Connection>,
}

impl Db {
    pub fn open(path: &str) -> Result<Self, ServerError> {
        let connection = Connection::open(path)?;
        prepare(&connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    pub fn with<T>(
        &self,
        work: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, ServerError> {
        let connection = self.connection.lock().map_err(|_| ServerError::Poisoned)?;
        Ok(work(&connection)?)
    }
}

pub fn prepare(connection: &Connection) -> rusqlite::Result<()> {
    connection.execute_batch(SCHEMA)?;
    for (table, column, definition) in ADDED_COLUMNS {
        if !has_column(connection, table, column)? {
            connection.execute_batch(&format!(
                "ALTER TABLE {table} ADD COLUMN {column} {definition}"
            ))?;
        }
    }
    Ok(())
}

fn has_column(connection: &Connection, table: &str, column: &str) -> rusqlite::Result<bool> {
    let mut statement = connection.prepare(&format!("PRAGMA table_info({table})"))?;
    let names = statement.query_map([], |row| row.get::<_, String>(1))?;
    for name in names {
        if name? == column {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn event(db: &Db, kind: &str, payload: &Value) -> Result<(), ServerError> {
    let payload = serde_json::to_string(payload)?;
    db.with(|connection| {
        connection.execute(
            "INSERT INTO server_events (ts_ms, kind, payload) VALUES (?1, ?2, ?3)",
            (now_ms(), kind, payload),
        )
    })?;
    Ok(())
}

#[cfg(test)]
mod tests;
