use std::fmt;

use libcrux_ml_dsa::ml_dsa_65::{self, MLDSA65KeyPair};

use crate::error::ServerError;

pub struct ServerSigner {
    key_pair: MLDSA65KeyPair,
}

impl fmt::Debug for ServerSigner {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ServerSigner")
    }
}

impl ServerSigner {
    pub fn from_seed(seed: [u8; 32]) -> Self {
        Self {
            key_pair: ml_dsa_65::generate_key_pair(seed),
        }
    }

    pub fn random_seed() -> Result<[u8; 32], ServerError> {
        let mut seed = [0; 32];
        getrandom::fill(&mut seed).map_err(|_| ServerError::Randomness)?;
        Ok(seed)
    }

    pub fn public_key(&self) -> &[u8] {
        self.key_pair.verification_key.as_slice()
    }

    pub fn sign(&self, message: &[u8]) -> Result<Vec<u8>, ServerError> {
        let randomness = Self::random_seed()?;
        let signature = ml_dsa_65::sign(&self.key_pair.signing_key, message, &[], randomness)
            .map_err(|_| ServerError::Signing)?;
        Ok(signature.as_slice().to_vec())
    }
}
