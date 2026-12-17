use libcrux_ml_dsa::ml_dsa_65::{self, MLDSA65KeyPair};

use crate::{Signature, VerifyingKey};

pub struct TestSigner {
    key_pair: MLDSA65KeyPair,
}

impl TestSigner {
    pub fn from_seed(seed: u8) -> Self {
        Self {
            key_pair: ml_dsa_65::generate_key_pair([seed; 32]),
        }
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        VerifyingKey::ml_dsa_65(self.key_pair.verification_key.as_slice())
            .unwrap_or_else(|error| unreachable!("{error}"))
    }

    pub fn sign(&self, message: &[u8]) -> Signature {
        let signature = ml_dsa_65::sign(&self.key_pair.signing_key, message, &[], [0; 32])
            .unwrap_or_else(|error| unreachable!("{error:?}"));
        Signature::ml_dsa_65(signature.as_slice()).unwrap_or_else(|error| unreachable!("{error}"))
    }
}
