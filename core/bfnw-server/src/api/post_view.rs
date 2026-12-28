use rusqlite::{Connection, Row, ToSql};
use serde::Serialize;

use crate::api::bytes::hex;
use crate::clock::now_ms;

pub const STORY: u8 = 3;
pub const COMMENT: u8 = 4;

const SELECT: &str = "SELECT p.id, p.author, sa.name, p.kind, p.media, m.mime, p.cover, p.text,
        p.origin, p.parent, p.root, p.created_ms, p.block_height, p.included_at_ms,
        (SELECT COUNT(*) FROM posts c WHERE c.parent = p.id AND c.kind != 4),
        COALESCE(sa.private, 0), p.expires_ms, sa.username, sa.avatar,
        (SELECT COUNT(*) FROM likes l WHERE l.post = p.id AND l.active = 1),
        EXISTS (SELECT 1 FROM likes l WHERE l.post = p.id AND l.account = :viewer AND l.active = 1),
        (SELECT COUNT(*) FROM posts c WHERE c.parent = p.id AND c.kind = 4),
        p.sealed, se.bytes, se.epoch, se.circle, CASE WHEN p.sealed = 1 THEN p.bytes END
    FROM posts p
    LEFT JOIN social_accounts sa ON sa.account = p.author
    LEFT JOIN media m ON m.hash = p.media
    LEFT JOIN sealed_envelopes se ON se.post = p.id";

pub const LIVE: &str = "(p.expires_ms IS NULL OR p.expires_ms > :now)";

pub const VISIBLE: &str = "(p.expires_ms IS NULL OR p.expires_ms > :now) AND
    (COALESCE(sa.private, 0) = 0 OR p.author = :viewer OR EXISTS (
        SELECT 1 FROM follows fv WHERE fv.follower = :viewer AND fv.followee = p.author
            AND fv.active = 1))";

#[derive(Debug, Serialize)]
pub struct PostView {
    pub id: String,
    pub author: String,
    pub author_name: Option<String>,
    pub author_username: Option<String>,
    pub author_avatar: Option<String>,
    pub kind: u8,
    pub media: Option<String>,
    pub mime: Option<String>,
    pub cover: Option<String>,
    pub text: String,
    pub origin: u8,
    pub parent: Option<String>,
    pub root: String,
    pub created_ms: Option<u64>,
    pub block_height: Option<u64>,
    pub included_at_ms: Option<u64>,
    pub reposts: u64,
    pub author_private: bool,
    pub expires_ms: Option<u64>,
    pub likes: u64,
    pub liked: bool,
    pub comments: u64,
    pub sealed: bool,
    pub envelope: Option<String>,
    pub epoch: Option<u64>,
    pub circle: Option<String>,
    pub bytes: Option<String>,
}

pub fn hex_column(row: &Row<'_>, index: usize) -> rusqlite::Result<Option<String>> {
    Ok(row
        .get::<_, Option<Vec<u8>>>(index)?
        .map(|bytes| hex(&bytes)))
}

pub fn from_row(row: &Row<'_>) -> rusqlite::Result<PostView> {
    Ok(PostView {
        id: hex(&row.get::<_, Vec<u8>>(0)?),
        author: row.get(1)?,
        author_name: row.get(2)?,
        author_username: row.get(17)?,
        author_avatar: hex_column(row, 18)?,
        kind: row.get(3)?,
        media: hex_column(row, 4)?,
        mime: row.get(5)?,
        cover: hex_column(row, 6)?,
        text: row.get(7)?,
        origin: row.get(8)?,
        parent: hex_column(row, 9)?,
        root: hex(&row.get::<_, Vec<u8>>(10)?),
        created_ms: row.get(11)?,
        block_height: row.get(12)?,
        included_at_ms: row.get(13)?,
        reposts: row.get(14)?,
        author_private: row.get(15)?,
        expires_ms: row.get(16)?,
        likes: row.get(19)?,
        liked: row.get(20)?,
        comments: row.get(21)?,
        sealed: row.get(22)?,
        envelope: hex_column(row, 23)?,
        epoch: row.get(24)?,
        circle: row.get(25)?,
        bytes: hex_column(row, 26)?,
    })
}

pub fn query(
    connection: &Connection,
    viewer: &str,
    condition: &str,
    tail: &str,
    params: &[(&str, &dyn ToSql)],
) -> rusqlite::Result<Vec<PostView>> {
    query_where(connection, viewer, VISIBLE, condition, tail, params)
}

pub fn query_where(
    connection: &Connection,
    viewer: &str,
    visibility: &str,
    condition: &str,
    tail: &str,
    params: &[(&str, &dyn ToSql)],
) -> rusqlite::Result<Vec<PostView>> {
    let sql = format!("{SELECT} WHERE {visibility} AND ({condition}) {tail}");
    let mut statement = connection.prepare(&sql)?;
    let now = now_ms();
    let mut named: Vec<(&str, &dyn ToSql)> = vec![(":viewer", &viewer), (":now", &now)];
    named.extend_from_slice(params);
    let rows = statement.query_map(named.as_slice(), from_row)?;
    rows.collect()
}

#[cfg(test)]
mod tests;
