use crate::codec::{DecodeError, Reader, sha3};
use crate::signature::{ML_DSA_65_KEY_LEN, ML_DSA_65_SIGNATURE_LEN};
use crate::{Signature, SignatureError, SignatureScheme, VerifyingKey};

mod body;
mod sealed;

pub use body::{CAPTION_MAX_CHARS, COMMENT_MAX_CHARS, PostBody, PostError, SWEET_MAX_CHARS};
pub use sealed::{Envelope, SEALED_HINTS_MAX, SealedKind};

const POST_DOMAIN: &[u8] = b"bfnw/post/v1";
const NO_PARENT: u8 = 0;
const HAS_PARENT: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PostId([u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostOrigin {
    Typed,
    Imported,
    Captured,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Post {
    pub author: VerifyingKey,
    pub body: PostBody,
    pub origin: PostOrigin,
    pub parent: Option<PostId>,
    pub created_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedPost {
    post: Post,
    signature: Signature,
}

#[must_use]
pub fn content_hash(content: &[u8]) -> [u8; 32] {
    sha3(content)
}

impl PostId {
    #[must_use]
    pub fn from_slice(bytes: &[u8]) -> Option<Self> {
        bytes.try_into().ok().map(Self)
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl PostOrigin {
    #[must_use]
    pub const fn id(self) -> u8 {
        match self {
            Self::Typed => 0,
            Self::Imported => 1,
            Self::Captured => 2,
        }
    }

    #[must_use]
    pub const fn from_id(id: u8) -> Option<Self> {
        match id {
            0 => Some(Self::Typed),
            1 => Some(Self::Imported),
            2 => Some(Self::Captured),
            _ => None,
        }
    }
}

impl Post {
    #[must_use]
    pub fn signing_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(POST_DOMAIN);
        bytes.push(self.author.scheme().id());
        bytes.extend_from_slice(self.author.as_bytes());
        self.body.encode(&mut bytes);
        bytes.push(self.origin.id());
        match self.parent {
            Some(parent) => {
                bytes.push(HAS_PARENT);
                bytes.extend_from_slice(parent.as_bytes());
            }
            None => bytes.push(NO_PARENT),
        }
        bytes.extend_from_slice(&self.created_ms.to_be_bytes());
        bytes
    }

    pub fn check(&self) -> Result<(), PostError> {
        match (&self.body, self.parent) {
            (PostBody::Story { .. }, Some(_)) => return Err(PostError::StoryRepost),
            (PostBody::Comment { .. }, None) => return Err(PostError::CommentWithoutPost),
            (PostBody::Sealed { kind, .. }, parent) => check_sealed(*kind, parent)?,
            _ => {}
        }
        self.body.check()
    }

    #[must_use]
    pub const fn into_signed(self, signature: Signature) -> SignedPost {
        SignedPost {
            post: self,
            signature,
        }
    }

    fn decode(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        reader.expect(POST_DOMAIN)?;
        let scheme = reader.u8()?;
        if SignatureScheme::from_id(scheme).is_none() {
            return Err(DecodeError::UnknownScheme(scheme));
        }
        let author = VerifyingKey::ml_dsa_65(reader.take(ML_DSA_65_KEY_LEN)?)?;
        let body = PostBody::decode(reader)?;
        let origin_id = reader.u8()?;
        let origin = PostOrigin::from_id(origin_id).ok_or(DecodeError::UnknownTag(origin_id))?;
        let parent = match reader.u8()? {
            NO_PARENT => None,
            HAS_PARENT => Some(PostId(reader.array()?)),
            other => return Err(DecodeError::UnknownTag(other)),
        };
        Ok(Self {
            author,
            body,
            origin,
            parent,
            created_ms: reader.u64()?,
        })
    }
}

const fn check_sealed(kind: SealedKind, parent: Option<PostId>) -> Result<(), PostError> {
    match (kind, parent) {
        (SealedKind::Comment, None) => Err(PostError::CommentWithoutPost),
        (SealedKind::Comment, Some(_)) | (_, None) => Ok(()),
        (_, Some(_)) => Err(PostError::SealedRepost),
    }
}

impl SignedPost {
    #[must_use]
    pub const fn post(&self) -> &Post {
        &self.post
    }

    #[must_use]
    pub const fn signature(&self) -> &Signature {
        &self.signature
    }

    pub fn verify(&self) -> Result<(), SignatureError> {
        self.post
            .author
            .verify(&self.post.signing_bytes(), &self.signature)
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = self.post.signing_bytes();
        bytes.extend_from_slice(self.signature.as_bytes());
        bytes
    }

    #[must_use]
    pub fn id(&self) -> PostId {
        PostId(sha3(&self.to_bytes()))
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(bytes);
        let signed = Self::decode(&mut reader)?;
        reader.finish()?;
        Ok(signed)
    }

    pub(crate) fn decode(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let post = Post::decode(reader)?;
        let signature = Signature::ml_dsa_65(reader.take(ML_DSA_65_SIGNATURE_LEN)?)?;
        Ok(post.into_signed(signature))
    }
}

#[cfg(test)]
mod tests;
