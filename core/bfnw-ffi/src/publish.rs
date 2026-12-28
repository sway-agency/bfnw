use bfnw_core::{
    AccountId, Post, PostBody, PostId, PostOrigin, SealedKind, Signature, SignedPost, VerifyingKey,
    content_hash,
};

use crate::CoreError;

#[derive(Debug, Clone, uniffi::Enum)]
pub enum DraftBody {
    Photo {
        photo: Vec<u8>,
        caption: String,
    },
    Video {
        video: Vec<u8>,
        cover: Vec<u8>,
        caption: String,
    },
    Sweet {
        text: String,
        photo: Option<Vec<u8>>,
    },
    Story {
        media: Vec<u8>,
    },
    Comment {
        text: String,
    },
    Sealed {
        kind: u8,
        commitment: Vec<u8>,
        hints: Vec<Vec<u8>>,
    },
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct PostDraft {
    pub author_key: Vec<u8>,
    pub body: DraftBody,
    pub origin: u8,
    pub parent: Option<Vec<u8>>,
    pub created_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PublishedPost {
    pub id: Vec<u8>,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct ChainPost {
    pub id: Vec<u8>,
    pub author: Vec<u8>,
    pub kind: u8,
    pub sealed: bool,
    pub media: Vec<Vec<u8>>,
    pub origin: u8,
    pub parent: Option<Vec<u8>>,
    pub created_ms: u64,
}

#[uniffi::export]
#[must_use]
pub fn hash_content(content: Vec<u8>) -> Vec<u8> {
    content_hash(&content).to_vec()
}

#[uniffi::export]
pub fn post_signing_bytes(draft: PostDraft) -> Result<Vec<u8>, CoreError> {
    Ok(post(&draft)?.signing_bytes())
}

#[uniffi::export]
pub fn signed_post(draft: PostDraft, signature: Vec<u8>) -> Result<PublishedPost, CoreError> {
    let signed = post(&draft)?.into_signed(Signature::ml_dsa_65(&signature)?);
    signed.verify()?;
    Ok(PublishedPost {
        id: signed.id().as_bytes().to_vec(),
        bytes: signed.to_bytes(),
    })
}

impl From<&SignedPost> for ChainPost {
    fn from(signed: &SignedPost) -> Self {
        let post = signed.post();
        Self {
            id: signed.id().as_bytes().to_vec(),
            author: AccountId::from_key(&post.author).as_bytes().to_vec(),
            kind: post.body.content_kind(),
            sealed: matches!(post.body, PostBody::Sealed { .. }),
            media: post.body.media().iter().map(|hash| hash.to_vec()).collect(),
            origin: post.origin.id(),
            parent: post.parent.map(|parent| parent.as_bytes().to_vec()),
            created_ms: post.created_ms,
        }
    }
}

fn post(draft: &PostDraft) -> Result<Post, CoreError> {
    let parent = match &draft.parent {
        Some(bytes) => Some(PostId::from_slice(bytes).ok_or(CoreError::InvalidPost)?),
        None => None,
    };
    let post = Post {
        author: VerifyingKey::ml_dsa_65(&draft.author_key)?,
        body: body(&draft.body)?,
        origin: PostOrigin::from_id(draft.origin).ok_or(CoreError::InvalidPost)?,
        parent,
        created_ms: draft.created_ms,
    };
    post.check().map_err(|_| CoreError::InvalidPost)?;
    Ok(post)
}

pub(crate) fn body(draft: &DraftBody) -> Result<PostBody, CoreError> {
    Ok(match draft {
        DraftBody::Photo { photo, caption } => PostBody::Photo {
            photo: hash(photo)?,
            caption: caption.clone(),
        },
        DraftBody::Video {
            video,
            cover,
            caption,
        } => PostBody::Video {
            video: hash(video)?,
            cover: hash(cover)?,
            caption: caption.clone(),
        },
        DraftBody::Sweet { text, photo } => PostBody::Sweet {
            text: text.clone(),
            photo: photo.as_deref().map(hash).transpose()?,
        },
        DraftBody::Story { media } => PostBody::Story {
            media: hash(media)?,
        },
        DraftBody::Comment { text } => PostBody::Comment { text: text.clone() },
        DraftBody::Sealed {
            kind,
            commitment,
            hints,
        } => PostBody::Sealed {
            kind: SealedKind::from_id(*kind).ok_or(CoreError::InvalidPost)?,
            commitment: hash(commitment)?,
            hints: hints
                .iter()
                .map(|hint| hash(hint))
                .collect::<Result<_, _>>()?,
        },
    })
}

pub(crate) fn draft_of(body: &PostBody) -> DraftBody {
    match body {
        PostBody::Photo { photo, caption } => DraftBody::Photo {
            photo: photo.to_vec(),
            caption: caption.clone(),
        },
        PostBody::Video {
            video,
            cover,
            caption,
        } => DraftBody::Video {
            video: video.to_vec(),
            cover: cover.to_vec(),
            caption: caption.clone(),
        },
        PostBody::Sweet { text, photo } => DraftBody::Sweet {
            text: text.clone(),
            photo: photo.map(|photo| photo.to_vec()),
        },
        PostBody::Story { media } => DraftBody::Story {
            media: media.to_vec(),
        },
        PostBody::Comment { text } => DraftBody::Comment { text: text.clone() },
        PostBody::Sealed {
            kind,
            commitment,
            hints,
        } => DraftBody::Sealed {
            kind: kind.id(),
            commitment: commitment.to_vec(),
            hints: hints.iter().map(|hint| hint.to_vec()).collect(),
        },
    }
}

fn hash(bytes: &[u8]) -> Result<[u8; 32], CoreError> {
    bytes.try_into().map_err(|_| CoreError::InvalidPost)
}

#[cfg(test)]
mod tests;
