use rusqlite::Connection;

pub fn purge_expired(connection: &Connection, now: u64) -> rusqlite::Result<usize> {
    purge_sealed(connection, now)?;
    connection.execute(
        "DELETE FROM media WHERE hash IN (
            SELECT media FROM posts WHERE expires_ms IS NOT NULL AND expires_ms <= ?1)
         AND hash NOT IN (SELECT media FROM posts WHERE media IS NOT NULL
            AND (expires_ms IS NULL OR expires_ms > ?1))
         AND hash NOT IN (SELECT cover FROM posts WHERE cover IS NOT NULL)",
        [now],
    )
}

fn purge_sealed(connection: &Connection, now: u64) -> rusqlite::Result<usize> {
    connection.execute(
        "DELETE FROM sealed_media WHERE EXISTS (
            SELECT 1 FROM posts p JOIN post_hints h ON h.post = p.id
            WHERE p.author = sealed_media.owner AND h.hash = sealed_media.hash
                AND p.expires_ms IS NOT NULL AND p.expires_ms <= ?1)
         AND NOT EXISTS (
            SELECT 1 FROM posts p JOIN post_hints h ON h.post = p.id
            WHERE p.author = sealed_media.owner AND h.hash = sealed_media.hash
                AND (p.expires_ms IS NULL OR p.expires_ms > ?1))",
        [now],
    )
}

#[cfg(test)]
mod tests;
