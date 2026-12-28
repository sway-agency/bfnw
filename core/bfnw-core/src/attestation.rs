use std::collections::BTreeSet;

use thiserror::Error;

use crate::codec::{DecodeError, Reader};
use crate::signature::{ML_DSA_65_KEY_LEN, ML_DSA_65_SIGNATURE_LEN};
use crate::{
    AccountId, Amount, BlockHash, Mint, Signature, SignatureError, SignatureScheme, VerifyingKey,
};

const ATTESTATION_DOMAIN: &[u8] = b"bfnw/attestation/v0";
pub const SECURITY_REWARD_PER_BLOCK: Amount = Amount::new(60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attestation {
    pub validator: VerifyingKey,
    pub height: u64,
    pub block: BlockHash,
    pub reward_to: AccountId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedAttestation {
    attestation: Attestation,
    signature: Signature,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum AttestationError {
    #[error("an attestation does not target the previous block")]
    WrongBlock,
    #[error("a validator attested twice")]
    Duplicate,
    #[error(transparent)]
    Signature(#[from] SignatureError),
}

#[must_use]
pub fn attestation_message(height: u64, block: &BlockHash, reward_to: &AccountId) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(ATTESTATION_DOMAIN);
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(block.as_bytes());
    bytes.extend_from_slice(reward_to.as_bytes());
    bytes
}

#[must_use]
pub fn security_rewards(attestations: &[SignedAttestation]) -> Vec<Mint> {
    let Ok(count) = u64::try_from(attestations.len()) else {
        return Vec::new();
    };
    let Some(share) = SECURITY_REWARD_PER_BLOCK.units().checked_div(count) else {
        return Vec::new();
    };
    attestations
        .iter()
        .map(|signed| Mint {
            account: signed.attestation.reward_to,
            amount: Amount::new(share),
        })
        .collect()
}

impl Attestation {
    #[must_use]
    pub fn signing_bytes(&self) -> Vec<u8> {
        attestation_message(self.height, &self.block, &self.reward_to)
    }

    #[must_use]
    pub const fn into_signed(self, signature: Signature) -> SignedAttestation {
        SignedAttestation {
            attestation: self,
            signature,
        }
    }
}

impl SignedAttestation {
    #[must_use]
    pub const fn attestation(&self) -> &Attestation {
        &self.attestation
    }

    #[must_use]
    pub const fn signature(&self) -> &Signature {
        &self.signature
    }

    pub fn verify(&self) -> Result<(), SignatureError> {
        self.attestation
            .validator
            .verify(&self.attestation.signing_bytes(), &self.signature)
    }

    pub fn check_all(
        attestations: &[Self],
        height: u64,
        block: BlockHash,
    ) -> Result<(), AttestationError> {
        let mut validators = BTreeSet::new();
        for signed in attestations {
            let attestation = &signed.attestation;
            if attestation.height != height || attestation.block != block {
                return Err(AttestationError::WrongBlock);
            }
            if !validators.insert(attestation.validator.as_bytes()) {
                return Err(AttestationError::Duplicate);
            }
            signed.verify()?;
        }
        Ok(())
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let attestation = &self.attestation;
        let mut bytes = vec![attestation.validator.scheme().id()];
        bytes.extend_from_slice(attestation.validator.as_bytes());
        bytes.extend_from_slice(&attestation.height.to_be_bytes());
        bytes.extend_from_slice(attestation.block.as_bytes());
        bytes.extend_from_slice(attestation.reward_to.as_bytes());
        bytes.extend_from_slice(self.signature.as_bytes());
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(bytes);
        let signed = Self::decode(&mut reader)?;
        reader.finish()?;
        Ok(signed)
    }

    pub(crate) fn decode(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let scheme = reader.u8()?;
        if SignatureScheme::from_id(scheme).is_none() {
            return Err(DecodeError::UnknownScheme(scheme));
        }
        let validator = VerifyingKey::ml_dsa_65(reader.take(ML_DSA_65_KEY_LEN)?)?;
        let attestation = Attestation {
            validator,
            height: reader.u64()?,
            block: BlockHash::from_bytes(reader.array()?),
            reward_to: AccountId::from_bytes(reader.array()?),
        };
        let signature = Signature::ml_dsa_65(reader.take(ML_DSA_65_SIGNATURE_LEN)?)?;
        Ok(attestation.into_signed(signature))
    }
}

#[cfg(test)]
mod tests;
