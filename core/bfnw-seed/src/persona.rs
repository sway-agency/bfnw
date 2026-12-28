use std::fmt;
use std::fmt::Write;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bfnw_core::{AccountId, SealKeyPair, VerifyingKey, content_hash};
use libcrux_ml_dsa::ml_dsa_65::{self, MLDSA65KeyPair};

use crate::SeedError;

const SEAL_DOMAIN: &[u8] = b"bfnw/seed/seal-key/v1";

pub struct Persona {
    key_pair: MLDSA65KeyPair,
    pub key: VerifyingKey,
    pub account: AccountId,
    pub seal_key: Vec<u8>,
    pub token: String,
}

impl fmt::Debug for Persona {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Persona")
            .field("account", &self.account)
            .finish_non_exhaustive()
    }
}

impl Persona {
    pub fn from_seed(seed: u8) -> Result<Self, SeedError> {
        let mut bytes = [0x5e_u8; 32];
        bytes[0] = seed;
        let key_pair = ml_dsa_65::generate_key_pair(bytes);
        let key = VerifyingKey::ml_dsa_65(key_pair.verification_key.as_slice())
            .map_err(|error| SeedError::Server(error.to_string()))?;
        let account = AccountId::from_key(&key);
        Ok(Self {
            key_pair,
            key,
            account,
            seal_key: SealKeyPair::from_seed(seal_seed(&bytes)).public().to_vec(),
            token: String::new(),
        })
    }

    pub fn sign(&self, message: &[u8]) -> Result<Vec<u8>, SeedError> {
        let mut randomness = [0_u8; 32];
        getrandom::fill(&mut randomness).map_err(|_| SeedError::Randomness)?;
        ml_dsa_65::sign(&self.key_pair.signing_key, message, &[], randomness)
            .map(|signature| signature.as_slice().to_vec())
            .map_err(|_| SeedError::Randomness)
    }

    pub fn sign_base64(&self, message: &[u8]) -> Result<String, SeedError> {
        Ok(STANDARD.encode(self.sign(message)?))
    }

    pub fn hex(&self) -> String {
        hex(self.account.as_bytes())
    }
}

fn seal_seed(signing_seed: &[u8; 32]) -> [u8; 64] {
    let half = |part: u8| {
        let mut input = SEAL_DOMAIN.to_vec();
        input.push(part);
        input.extend_from_slice(signing_seed);
        content_hash(&input)
    };
    let mut seed = [0_u8; 64];
    let (first, second) = seed.split_at_mut(32);
    first.copy_from_slice(&half(0));
    second.copy_from_slice(&half(1));
    seed
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

pub fn unhex(text: &str) -> Option<Vec<u8>> {
    (0..text.len())
        .step_by(2)
        .map(|index| {
            text.get(index..index.checked_add(2)?)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect()
}
