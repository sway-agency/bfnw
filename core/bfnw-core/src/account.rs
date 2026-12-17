use crate::VerifyingKey;

pub const ACCOUNT_ID_LEN: usize = 32;
const ACCOUNT_DOMAIN: &[u8] = b"bfnw/account/v0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccountId([u8; ACCOUNT_ID_LEN]);

impl AccountId {
    #[must_use]
    pub const fn from_bytes(bytes: [u8; ACCOUNT_ID_LEN]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub fn from_slice(bytes: &[u8]) -> Option<Self> {
        bytes.try_into().ok().map(Self)
    }

    #[must_use]
    pub fn from_key(key: &VerifyingKey) -> Self {
        let mut input = Vec::new();
        input.extend_from_slice(ACCOUNT_DOMAIN);
        input.push(key.scheme().id());
        input.extend_from_slice(key.as_bytes());
        Self(libcrux_sha3::sha256(&input))
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; ACCOUNT_ID_LEN] {
        &self.0
    }
}

#[cfg(test)]
mod tests;
