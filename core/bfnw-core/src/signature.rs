use libcrux_ml_dsa::ml_dsa_65::{self, MLDSA65Signature, MLDSA65VerificationKey};
use thiserror::Error;

pub(crate) const ML_DSA_65_KEY_LEN: usize = 1952;
pub(crate) const ML_DSA_65_SIGNATURE_LEN: usize = 3309;
const NO_CONTEXT: &[u8] = &[];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SignatureScheme {
    MlDsa65,
}

impl SignatureScheme {
    #[must_use]
    pub const fn id(self) -> u8 {
        match self {
            Self::MlDsa65 => 1,
        }
    }

    #[must_use]
    pub const fn from_id(id: u8) -> Option<Self> {
        match id {
            1 => Some(Self::MlDsa65),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SignatureError {
    #[error("the key is {actual} bytes long instead of {expected}")]
    InvalidKeyLength { expected: usize, actual: usize },
    #[error("the signature is {actual} bytes long instead of {expected}")]
    InvalidSignatureLength { expected: usize, actual: usize },
    #[error("the signature does not match")]
    Invalid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyingKey {
    scheme: SignatureScheme,
    bytes: [u8; ML_DSA_65_KEY_LEN],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    scheme: SignatureScheme,
    bytes: [u8; ML_DSA_65_SIGNATURE_LEN],
}

impl VerifyingKey {
    pub fn ml_dsa_65(bytes: &[u8]) -> Result<Self, SignatureError> {
        let bytes = bytes
            .try_into()
            .map_err(|_| SignatureError::InvalidKeyLength {
                expected: ML_DSA_65_KEY_LEN,
                actual: bytes.len(),
            })?;
        Ok(Self {
            scheme: SignatureScheme::MlDsa65,
            bytes,
        })
    }

    #[must_use]
    pub const fn scheme(&self) -> SignatureScheme {
        self.scheme
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn verify(&self, message: &[u8], signature: &Signature) -> Result<(), SignatureError> {
        if signature.scheme != self.scheme {
            return Err(SignatureError::Invalid);
        }
        let key = MLDSA65VerificationKey::new(self.bytes);
        let signature = MLDSA65Signature::new(signature.bytes);
        ml_dsa_65::verify(&key, message, NO_CONTEXT, &signature)
            .map_err(|_| SignatureError::Invalid)
    }
}

impl Signature {
    pub fn ml_dsa_65(bytes: &[u8]) -> Result<Self, SignatureError> {
        let bytes = bytes
            .try_into()
            .map_err(|_| SignatureError::InvalidSignatureLength {
                expected: ML_DSA_65_SIGNATURE_LEN,
                actual: bytes.len(),
            })?;
        Ok(Self {
            scheme: SignatureScheme::MlDsa65,
            bytes,
        })
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

#[cfg(test)]
mod tests;
