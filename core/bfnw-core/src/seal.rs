use libcrux_chacha20poly1305::xchacha20_poly1305;
use libcrux_ml_kem::mlkem768::{self, MlKem768Ciphertext, MlKem768PrivateKey, MlKem768PublicKey};
use thiserror::Error;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::AccountId;

pub const SEAL_PUBLIC_KEY_LEN: usize = 1184;
pub const SEAL_PRIVATE_KEY_LEN: usize = 2400;
pub const CIRCLE_KEY_LEN: usize = 32;

const VERSION: u8 = 1;
const NONCE_LEN: usize = 24;
const TAG_LEN: usize = 16;
const KEM_CIPHERTEXT_LEN: usize = 1088;
const WRAP_CONTEXT: &[u8] = b"bfnw/circle-key/v1";
const WRAP_NONCE: [u8; NONCE_LEN] = [0; NONCE_LEN];
const CONTEXT_DOMAIN: &[u8] = b"bfnw/sealed/v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealPurpose {
    Post,
    Media,
    Profile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SealError {
    #[error("not an ML-KEM-768 key")]
    InvalidKey,
    #[error("this content cannot be opened with this key")]
    Unreadable,
    #[error("this content is too large to seal")]
    TooLarge,
}

#[derive(Clone, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub struct CircleKey([u8; CIRCLE_KEY_LEN]);

impl std::fmt::Debug for CircleKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("CircleKey(..)")
    }
}

impl CircleKey {
    #[must_use]
    pub const fn from_bytes(bytes: [u8; CIRCLE_KEY_LEN]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; CIRCLE_KEY_LEN] {
        &self.0
    }
}

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SealKeyPair {
    public: Vec<u8>,
    private: Vec<u8>,
}

impl std::fmt::Debug for SealKeyPair {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("SealKeyPair(..)")
    }
}

impl SealKeyPair {
    #[must_use]
    pub fn from_seed(seed: [u8; 64]) -> Self {
        let pair = mlkem768::generate_key_pair(seed);
        Self {
            public: pair.public_key().as_slice().to_vec(),
            private: pair.private_key().as_slice().to_vec(),
        }
    }

    #[must_use]
    pub fn public(&self) -> &[u8] {
        &self.public
    }

    #[must_use]
    pub fn private(&self) -> &[u8] {
        &self.private
    }
}

pub fn wrap_circle(
    public: &[u8],
    circle: &CircleKey,
    randomness: [u8; 32],
) -> Result<Vec<u8>, SealError> {
    let key = MlKem768PublicKey::try_from(public).map_err(|_| SealError::InvalidKey)?;
    if !mlkem768::validate_public_key(&key) {
        return Err(SealError::InvalidKey);
    }
    let (ciphertext, shared) = mlkem768::encapsulate(&key, randomness);
    let mut wrapped = ciphertext.as_slice().to_vec();
    wrapped.extend(encrypt(&shared, &circle.0, WRAP_CONTEXT, &WRAP_NONCE)?);
    Ok(wrapped)
}

pub fn unwrap_circle(private: &[u8], wrapped: &[u8]) -> Result<CircleKey, SealError> {
    let key = MlKem768PrivateKey::try_from(private).map_err(|_| SealError::InvalidKey)?;
    let (kem, sealed) = wrapped
        .split_at_checked(KEM_CIPHERTEXT_LEN)
        .ok_or(SealError::Unreadable)?;
    let ciphertext = MlKem768Ciphertext::try_from(kem).map_err(|_| SealError::Unreadable)?;
    let shared = mlkem768::decapsulate(&key, &ciphertext);
    let bytes = decrypt(&shared, sealed, WRAP_CONTEXT, &WRAP_NONCE)?;
    let bytes: [u8; CIRCLE_KEY_LEN] = bytes.try_into().map_err(|_| SealError::Unreadable)?;
    Ok(CircleKey(bytes))
}

pub fn seal(
    circle: &CircleKey,
    plaintext: &[u8],
    context: &[u8],
    nonce: [u8; NONCE_LEN],
) -> Result<Vec<u8>, SealError> {
    let mut sealed = vec![VERSION];
    sealed.extend_from_slice(&nonce);
    sealed.extend(encrypt(&circle.0, plaintext, context, &nonce)?);
    Ok(sealed)
}

pub fn open(circle: &CircleKey, sealed: &[u8], context: &[u8]) -> Result<Vec<u8>, SealError> {
    let (version, rest) = sealed.split_first().ok_or(SealError::Unreadable)?;
    if *version != VERSION {
        return Err(SealError::Unreadable);
    }
    let (nonce, ciphertext) = rest
        .split_at_checked(NONCE_LEN)
        .ok_or(SealError::Unreadable)?;
    let nonce: [u8; NONCE_LEN] = nonce.try_into().map_err(|_| SealError::Unreadable)?;
    decrypt(&circle.0, ciphertext, context, &nonce)
}

#[must_use]
pub fn seal_context(purpose: SealPurpose, owner: &AccountId, digest: &[u8; 32]) -> Vec<u8> {
    let mut context = CONTEXT_DOMAIN.to_vec();
    context.push(match purpose {
        SealPurpose::Post => 0,
        SealPurpose::Media => 1,
        SealPurpose::Profile => 2,
    });
    context.extend_from_slice(owner.as_bytes());
    context.extend_from_slice(digest);
    context
}

fn encrypt(
    key: &[u8; 32],
    plaintext: &[u8],
    context: &[u8],
    nonce: &[u8; NONCE_LEN],
) -> Result<Vec<u8>, SealError> {
    let mut out = vec![0; plaintext.len().saturating_add(TAG_LEN)];
    xchacha20_poly1305::encrypt(key, plaintext, &mut out, context, nonce)
        .map_err(|_| SealError::TooLarge)?;
    Ok(out)
}

fn decrypt(
    key: &[u8; 32],
    ciphertext: &[u8],
    context: &[u8],
    nonce: &[u8; NONCE_LEN],
) -> Result<Vec<u8>, SealError> {
    let mut out = vec![0; ciphertext.len().saturating_sub(TAG_LEN)];
    xchacha20_poly1305::decrypt(key, &mut out, ciphertext, context, nonce)
        .map_err(|_| SealError::Unreadable)?;
    Ok(out)
}

#[cfg(test)]
mod tests;
