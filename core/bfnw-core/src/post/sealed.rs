use crate::codec::{DecodeError, Reader, sha3};
use crate::content_hash;

use super::body::{PostBody, PostError};

pub const SEALED_HINTS_MAX: usize = 2;

const COMMITMENT_DOMAIN: &[u8] = b"bfnw/sealed-post/v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealedKind {
    Photo,
    Video,
    Sweet,
    Story,
    Comment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub salt: [u8; 32],
    pub body: PostBody,
}

impl SealedKind {
    #[must_use]
    pub const fn id(self) -> u8 {
        match self {
            Self::Photo => 0,
            Self::Video => 1,
            Self::Sweet => 2,
            Self::Story => 3,
            Self::Comment => 4,
        }
    }

    #[must_use]
    pub const fn from_id(id: u8) -> Option<Self> {
        match id {
            0 => Some(Self::Photo),
            1 => Some(Self::Video),
            2 => Some(Self::Sweet),
            3 => Some(Self::Story),
            4 => Some(Self::Comment),
            _ => None,
        }
    }
}

impl Envelope {
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = self.salt.to_vec();
        self.body.encode(&mut bytes);
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(bytes);
        let salt = reader.array()?;
        let body = PostBody::decode(&mut reader)?;
        reader.finish()?;
        Ok(Self { salt, body })
    }

    pub fn sealed(&self) -> Result<PostBody, PostError> {
        let kind = SealedKind::from_id(self.body.kind()).ok_or(PostError::SealedTwice)?;
        let mut committed = COMMITMENT_DOMAIN.to_vec();
        committed.extend(self.to_bytes());
        Ok(PostBody::Sealed {
            kind,
            commitment: sha3(&committed),
            hints: hints(&self.body),
        })
    }
}

fn hints(body: &PostBody) -> Vec<[u8; 32]> {
    match body {
        PostBody::Sweet { text, photo } => std::iter::once(content_hash(text.as_bytes()))
            .chain(*photo)
            .collect(),
        _ => body.media(),
    }
}

#[cfg(test)]
mod tests;
