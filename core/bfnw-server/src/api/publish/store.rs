use bfnw_core::{AccountId, PostBody, SignedPost, content_hash};
use rusqlite::Connection;

use crate::api::bytes::hex;
use crate::api::circle::current_epoch;
use crate::api::post_view::STORY;
use crate::clock::now_ms;

use super::sealing::Sealing;

const STORY_LIFETIME_MS: u64 = 24 * 60 * 60 * 1000;

fn files(body: &PostBody) -> (Option<[u8; 32]>, Option<[u8; 32]>) {
    match body {
        PostBody::Photo { photo, .. } => (Some(*photo), None),
        PostBody::Video { video, cover, .. } => (Some(*video), Some(*cover)),
        PostBody::Sweet { photo, .. } => (*photo, None),
        PostBody::Story { media } => (Some(*media), None),
        PostBody::Comment { .. } | PostBody::Sealed { .. } => (None, None),
    }
}

fn text_hash(body: &PostBody) -> [u8; 32] {
    match body {
        PostBody::Sealed { commitment, .. } => *commitment,
        _ => content_hash(body.text().as_bytes()),
    }
}

pub fn store(
    connection: &Connection,
    signed: &SignedPost,
    bytes: &[u8],
    root: &[u8],
    check_us: u64,
    sealing: Option<&Sealing>,
) -> rusqlite::Result<()> {
    let transaction = connection.unchecked_transaction()?;
    store_post(&transaction, signed, bytes, root, check_us)?;
    if let Some(sealing) = sealing {
        store_sealed(&transaction, signed, sealing)?;
    }
    transaction.commit()
}

fn store_post(
    connection: &Connection,
    signed: &SignedPost,
    bytes: &[u8],
    root: &[u8],
    check_us: u64,
) -> rusqlite::Result<usize> {
    let post = signed.post();
    let (media, cover) = files(&post.body);
    let received = now_ms();
    let kind = post.body.content_kind();
    let expires = (kind == STORY).then(|| received.saturating_add(STORY_LIFETIME_MS));
    connection.execute(
        "INSERT OR IGNORE INTO posts (id, bytes, author, kind, media, cover, text, text_hash,
            origin, parent, root, created_ms, received_at_ms, expires_ms, check_us, sealed)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        rusqlite::params![
            &signed.id().as_bytes()[..],
            bytes,
            hex(AccountId::from_key(&post.author).as_bytes()),
            kind,
            media.map(|hash| hash.to_vec()),
            cover.map(|hash| hash.to_vec()),
            post.body.text(),
            &text_hash(&post.body)[..],
            post.origin.id(),
            post.parent.map(|parent| parent.as_bytes().to_vec()),
            root,
            post.created_ms,
            received,
            expires,
            check_us,
            matches!(post.body, PostBody::Sealed { .. }),
        ],
    )
}

fn store_sealed(
    connection: &Connection,
    signed: &SignedPost,
    sealing: &Sealing,
) -> rusqlite::Result<()> {
    let PostBody::Sealed {
        commitment, hints, ..
    } = &signed.post().body
    else {
        return Ok(());
    };
    let id = signed.id();
    for hint in hints {
        connection.execute(
            "INSERT OR IGNORE INTO post_hints (post, hash) VALUES (?1, ?2)",
            [&id.as_bytes()[..], &hint[..]],
        )?;
    }
    connection.execute(
        "INSERT OR IGNORE INTO sealed_envelopes (post, circle, commitment, epoch, bytes)
            VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![
            &id.as_bytes()[..],
            sealing.circle,
            &commitment[..],
            current_epoch(connection, &sealing.circle)?,
            sealing.envelope,
        ],
    )?;
    Ok(())
}
