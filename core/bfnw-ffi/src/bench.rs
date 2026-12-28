use std::sync::Arc;

use bfnw_core::{Signature, VerifyingKey};
use libcrux_ml_dsa::ml_dsa_65;

use crate::CoreError;

const MAX_BATCH: u32 = 10_000;
const BENCH_MESSAGE: &[u8] = b"bfnw/bench/v0";

#[derive(Debug)]
struct SignedMessage {
    key: VerifyingKey,
    signature: Signature,
}

#[derive(Debug, uniffi::Object)]
pub struct SignatureBatch {
    messages: Vec<SignedMessage>,
}

#[uniffi::export]
impl SignatureBatch {
    #[uniffi::constructor]
    pub fn generate(count: u32) -> Result<Arc<Self>, CoreError> {
        if count > MAX_BATCH {
            return Err(CoreError::BatchTooLarge);
        }
        let messages = (0..count).map(signed_message).collect::<Result<_, _>>()?;
        Ok(Arc::new(Self { messages }))
    }

    #[must_use]
    pub fn len(&self) -> u32 {
        u32::try_from(self.messages.len()).unwrap_or(u32::MAX)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    #[must_use]
    pub fn verify_all(&self) -> u32 {
        let valid = self
            .messages
            .iter()
            .filter(|message| {
                message
                    .key
                    .verify(BENCH_MESSAGE, &message.signature)
                    .is_ok()
            })
            .count();
        u32::try_from(valid).unwrap_or(u32::MAX)
    }
}

fn signed_message(index: u32) -> Result<SignedMessage, CoreError> {
    let seed = libcrux_sha3::sha256(&index.to_be_bytes());
    let key_pair = ml_dsa_65::generate_key_pair(seed);
    let signature = ml_dsa_65::sign(&key_pair.signing_key, BENCH_MESSAGE, &[], seed)
        .map_err(|_| CoreError::InvalidSignature)?;
    Ok(SignedMessage {
        key: VerifyingKey::ml_dsa_65(key_pair.verification_key.as_slice())?,
        signature: Signature::ml_dsa_65(signature.as_slice())?,
    })
}

#[cfg(test)]
mod tests;
