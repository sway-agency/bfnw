use axum::http::StatusCode;
use bfnw_core::{ProfileCard, ProfileFace, content_hash};
use rusqlite::{Connection, OptionalExtension};

use crate::api::error::ApiError;
use crate::clock::now_ms;
use crate::freshness;

#[derive(Debug)]
pub struct SealedDetails {
    pub envelope: Vec<u8>,
    pub epoch: u64,
}

#[derive(Debug)]
pub struct Registration<'a> {
    pub account: &'a str,
    pub key: &'a [u8],
    pub card: &'a ProfileCard,
    pub details: Option<&'a SealedDetails>,
    pub signature: &'a [u8],
    pub signed_at_ms: u64,
    pub token: &'a str,
}

struct Face<'a> {
    name: &'a str,
    bio: &'a str,
    avatar: Option<Vec<u8>>,
    commitment: Option<Vec<u8>>,
}

pub fn admit(
    connection: &Connection,
    account: &str,
    card: &ProfileCard,
    signed_at_ms: u64,
) -> rusqlite::Result<Result<(), ApiError>> {
    let last_update: Option<u64> = connection
        .query_row(
            "SELECT updated_ms FROM social_accounts WHERE account = ?1",
            [account],
            |row| row.get(0),
        )
        .optional()?;
    if let Err(reason) = freshness::check(now_ms(), signed_at_ms, last_update) {
        return Ok(Err(ApiError::bad_request(reason.to_owned())));
    }
    if username_taken(connection, account, &card.username)? {
        return Ok(Err(ApiError::status(
            StatusCode::CONFLICT,
            "username taken",
        )));
    }
    if avatar_missing(connection, card)? {
        return Ok(Err(ApiError::bad_request(
            "upload the avatar before the profile".to_owned(),
        )));
    }
    Ok(Ok(()))
}

fn username_taken(
    connection: &Connection,
    account: &str,
    username: &str,
) -> rusqlite::Result<bool> {
    Ok(connection
        .query_row(
            "SELECT 1 FROM social_accounts WHERE username = ?1 AND account != ?2",
            [username, account],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

fn avatar_missing(connection: &Connection, card: &ProfileCard) -> rusqlite::Result<bool> {
    let ProfileFace::Open(details) = &card.face else {
        return Ok(false);
    };
    let Some(avatar) = details.avatar else {
        return Ok(false);
    };
    Ok(connection
        .query_row("SELECT 1 FROM media WHERE hash = ?1", [&avatar[..]], |_| {
            Ok(())
        })
        .optional()?
        .is_none())
}

fn face(card: &ProfileCard) -> Face<'_> {
    match &card.face {
        ProfileFace::Open(details) => Face {
            name: details.name.trim(),
            bio: &details.bio,
            avatar: details.avatar.map(|avatar| avatar.to_vec()),
            commitment: None,
        },
        ProfileFace::Sealed { commitment } => Face {
            name: "",
            bio: "",
            avatar: None,
            commitment: Some(commitment.to_vec()),
        },
    }
}

pub fn store(connection: &Connection, registration: &Registration<'_>) -> rusqlite::Result<()> {
    let card = registration.card;
    let face = face(card);
    let digest = content_hash(registration.token.as_bytes());
    connection.execute(
        "INSERT INTO social_accounts (account, social_key, username, name, bio, avatar, private,
            token_hash, updated_ms, created_ms, seal_key, face_commitment, profile_signature,
            details_envelope, details_epoch)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
         ON CONFLICT (account) DO UPDATE SET username = ?3, name = ?4, bio = ?5, avatar = ?6,
            private = ?7, token_hash = ?8, updated_ms = ?9, seal_key = ?11,
            face_commitment = ?12, profile_signature = ?13, details_envelope = ?14,
            details_epoch = ?15",
        rusqlite::params![
            registration.account,
            registration.key,
            card.username,
            face.name,
            face.bio,
            face.avatar,
            card.private(),
            &digest[..],
            registration.signed_at_ms,
            now_ms(),
            card.seal_key,
            face.commitment,
            registration.signature,
            registration
                .details
                .map(|details| details.envelope.as_slice()),
            registration.details.map(|details| details.epoch),
        ],
    )?;
    if !card.private() {
        connection.execute(
            "UPDATE follows SET active = 1 WHERE followee = ?1 AND active = 2",
            [registration.account],
        )?;
    }
    Ok(())
}
