use std::sync::Mutex;

use rusqlite::Connection;
use serde_json::Value;

use crate::clock::now_ms;
use crate::error::ServerError;

const SCHEMA: &str = include_str!("schema.sql");

#[derive(Debug)]
pub struct Db {
    connection: Mutex<Connection>,
}

impl Db {
    pub fn open(path: &str) -> Result<Self, ServerError> {
        let connection = Connection::open(path)?;
        connection.execute_batch(SCHEMA)?;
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
