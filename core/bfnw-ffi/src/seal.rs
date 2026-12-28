use bfnw_core::{
    AccountId, CircleKey, Envelope, PostBody, SealError, SealKeyPair, SealPurpose, SignedPost,
    content_hash, open, seal, seal_context, unwrap_circle, wrap_circle,
};

use crate::CoreError;
use crate::publish::{body, draft_of};

#[derive(Debug, Clone, uniffi::Record)]
pub struct SealKeys {
    pub public: Vec<u8>,
    pub private: Vec<u8>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct SealedPost {
    pub envelope: Vec<u8>,
    pub body: crate::DraftBody,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SealUse {
    Post,
    Media,
    Profile,
}

#[uniffi::export]
pub fn seal_keys(seed: Vec<u8>) -> Result<SealKeys, CoreError> {
    let pair = SealKeyPair::from_seed(array(&seed)?);
    Ok(SealKeys {
        public: pair.public().to_vec(),
        private: pair.private().to_vec(),
    })
}

#[uniffi::export]
pub fn wrap_circle_key(
    public: Vec<u8>,
    circle: Vec<u8>,
    randomness: Vec<u8>,
) -> Result<Vec<u8>, CoreError> {
    Ok(wrap_circle(
        &public,
        &circle_key(&circle)?,
        array(&randomness)?,
    )?)
}

#[uniffi::export]
pub fn unwrap_circle_key(private: Vec<u8>, wrapped: Vec<u8>) -> Result<Vec<u8>, CoreError> {
    Ok(unwrap_circle(&private, &wrapped)?.as_bytes().to_vec())
}

#[uniffi::export]
pub fn seal_post(
    circle: Vec<u8>,
    owner: Vec<u8>,
    inner: crate::DraftBody,
    salt: Vec<u8>,
    nonce: Vec<u8>,
) -> Result<SealedPost, CoreError> {
    let envelope = Envelope {
        salt: array(&salt)?,
        body: body(&inner)?,
    };
    let sealed = envelope.sealed().map_err(|_| CoreError::InvalidPost)?;
    let PostBody::Sealed { commitment, .. } = &sealed else {
        return Err(CoreError::InvalidPost);
    };
    let context = context(SealUse::Post, &owner, commitment)?;
    Ok(SealedPost {
        envelope: seal(
            &circle_key(&circle)?,
            &envelope.to_bytes(),
            &context,
            array(&nonce)?,
        )?,
        body: draft_of(&sealed),
    })
}

#[uniffi::export]
pub fn open_post(
    circle: Vec<u8>,
    owner: Vec<u8>,
    post: Vec<u8>,
    envelope: Vec<u8>,
) -> Result<crate::DraftBody, CoreError> {
    let signed = SignedPost::from_bytes(&post)?;
    signed.verify()?;
    let PostBody::Sealed { commitment, .. } = &signed.post().body else {
        return Err(CoreError::InvalidPost);
    };
    let context = context(SealUse::Post, &owner, commitment)?;
    let plain = open(&circle_key(&circle)?, &envelope, &context)?;
    let opened = Envelope::from_bytes(&plain).map_err(|_| CoreError::Unreadable)?;
    if opened.sealed().as_ref() != Ok(&signed.post().body) {
        return Err(CoreError::Unreadable);
    }
    Ok(draft_of(&opened.body))
}

#[uniffi::export]
pub fn seal_media(
    circle: Vec<u8>,
    owner: Vec<u8>,
    plain: Vec<u8>,
    nonce: Vec<u8>,
) -> Result<Vec<u8>, CoreError> {
    let context = context(SealUse::Media, &owner, &content_hash(&plain))?;
    Ok(seal(
        &circle_key(&circle)?,
        &plain,
        &context,
        array(&nonce)?,
    )?)
}

#[uniffi::export]
pub fn open_media(
    circle: Vec<u8>,
    owner: Vec<u8>,
    hash: Vec<u8>,
    sealed: Vec<u8>,
) -> Result<Vec<u8>, CoreError> {
    let hash: [u8; 32] = array(&hash)?;
    let plain = open(
        &circle_key(&circle)?,
        &sealed,
        &context(SealUse::Media, &owner, &hash)?,
    )?;
    if content_hash(&plain) != hash {
        return Err(CoreError::Unreadable);
    }
    Ok(plain)
}

#[uniffi::export]
pub fn reseal(
    old_circle: Vec<u8>,
    new_circle: Vec<u8>,
    sealed: Vec<u8>,
    purpose: SealUse,
    owner: Vec<u8>,
    digest: Vec<u8>,
    nonce: Vec<u8>,
) -> Result<Vec<u8>, CoreError> {
    let context = context(purpose, &owner, &array(&digest)?)?;
    let plain = open(&circle_key(&old_circle)?, &sealed, &context)?;
    Ok(seal(
        &circle_key(&new_circle)?,
        &plain,
        &context,
        array(&nonce)?,
    )?)
}

pub(crate) fn context(
    purpose: SealUse,
    owner: &[u8],
    digest: &[u8; 32],
) -> Result<Vec<u8>, CoreError> {
    let owner = AccountId::from_slice(owner).ok_or(CoreError::InvalidAccount)?;
    let purpose = match purpose {
        SealUse::Post => SealPurpose::Post,
        SealUse::Media => SealPurpose::Media,
        SealUse::Profile => SealPurpose::Profile,
    };
    Ok(seal_context(purpose, &owner, digest))
}

pub(crate) fn circle_key(bytes: &[u8]) -> Result<CircleKey, CoreError> {
    Ok(CircleKey::from_bytes(array(bytes)?))
}

pub(crate) fn array<const N: usize>(bytes: &[u8]) -> Result<[u8; N], CoreError> {
    bytes.try_into().map_err(|_| CoreError::InvalidKey)
}

impl From<SealError> for CoreError {
    fn from(error: SealError) -> Self {
        match error {
            SealError::InvalidKey => Self::InvalidKey,
            SealError::Unreadable => Self::Unreadable,
            SealError::TooLarge => Self::TooLarge,
        }
    }
}

#[cfg(test)]
mod tests;
