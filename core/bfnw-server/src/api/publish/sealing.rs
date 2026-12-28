use bfnw_core::{Post, PostBody, PostId};
use rusqlite::{Connection, OptionalExtension};

use crate::api::error::ApiError;

#[derive(Debug)]
pub struct Sealing {
    pub circle: String,
    pub envelope: Vec<u8>,
}

struct Parent {
    sealed: bool,
    author_private: bool,
    root_author: String,
}

pub fn plan(
    connection: &Connection,
    post: &Post,
    author: &str,
    envelope: Option<Vec<u8>>,
) -> rusqlite::Result<Result<Option<Sealing>, ApiError>> {
    let parent = match post.parent {
        Some(id) => match parent(connection, &id)? {
            Some(found) => Some(found),
            None => return Ok(Err(ApiError::not_found("parent post"))),
        },
        None => None,
    };
    if !matches!(post.body, PostBody::Sealed { .. }) {
        return Ok(clear_answer(parent.as_ref()).map(|()| None));
    }
    let Some(envelope) = envelope else {
        return Ok(Err(refuse("a sealed post comes with its envelope")));
    };
    let circle = match parent {
        Some(parent) => sealed_answer(parent),
        None => sealed_root(connection, author)?,
    };
    Ok(circle.map(|circle| Some(Sealing { circle, envelope })))
}

fn refuse(reason: &str) -> ApiError {
    ApiError::bad_request(reason.to_owned())
}

fn clear_answer(parent: Option<&Parent>) -> Result<(), ApiError> {
    match parent {
        Some(parent) if parent.sealed => {
            Err(refuse("a private post is answered by a sealed comment"))
        }
        _ => Ok(()),
    }
}

fn sealed_answer(parent: Parent) -> Result<String, ApiError> {
    if parent.sealed || parent.author_private {
        return Ok(parent.root_author);
    }
    Err(refuse("a comment on a public post is not sealed"))
}

fn sealed_root(
    connection: &Connection,
    author: &str,
) -> rusqlite::Result<Result<String, ApiError>> {
    let private: Option<bool> = connection
        .query_row(
            "SELECT private FROM social_accounts WHERE account = ?1",
            [author],
            |row| row.get(0),
        )
        .optional()?;
    if private == Some(true) {
        return Ok(Ok(author.to_owned()));
    }
    Ok(Err(refuse("only a private account seals its posts")))
}

fn parent(connection: &Connection, id: &PostId) -> rusqlite::Result<Option<Parent>> {
    connection
        .query_row(
            "SELECT p.sealed, COALESCE(sa.private, 0), r.author FROM posts p
             LEFT JOIN social_accounts sa ON sa.account = p.author
             JOIN posts r ON r.id = p.root
             WHERE p.id = ?1",
            [&id.as_bytes()[..]],
            |row| {
                Ok(Parent {
                    sealed: row.get(0)?,
                    author_private: row.get(1)?,
                    root_author: row.get(2)?,
                })
            },
        )
        .optional()
}
