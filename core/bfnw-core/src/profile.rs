use thiserror::Error;

use crate::AccountId;
use crate::SEAL_PUBLIC_KEY_LEN;
use crate::codec::{DecodeError, Reader, sha3};

pub const USERNAME_MIN_CHARS: usize = 3;
pub const USERNAME_MAX_CHARS: usize = 30;
pub const NAME_MAX_CHARS: usize = 40;
pub const BIO_MAX_CHARS: usize = 150;

const PROFILE_DOMAIN: &[u8] = b"bfnw/profile/v2";
const DETAILS_DOMAIN: &[u8] = b"bfnw/sealed-profile/v1";
const OPEN: u8 = 0;
const SEALED: u8 = 1;
const NO_AVATAR: u8 = 0;
const HAS_AVATAR: u8 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileDetails {
    pub name: String,
    pub bio: String,
    pub avatar: Option<[u8; 32]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileFace {
    Open(ProfileDetails),
    Sealed { commitment: [u8; 32] },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileCard {
    pub username: String,
    pub seal_key: Vec<u8>,
    pub face: ProfileFace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedDetails {
    pub salt: [u8; 32],
    pub details: ProfileDetails,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ProfileError {
    #[error("a username holds 3 to 30 lowercase letters, digits, dots or underscores")]
    Username,
    #[error("a name holds 1 to 40 characters")]
    Name,
    #[error("a bio holds at most 150 characters")]
    Bio,
    #[error("the sealing key is not an ML-KEM-768 public key")]
    SealKey,
}

impl ProfileDetails {
    pub fn check(&self) -> Result<(), ProfileError> {
        let name = self.name.trim().chars().count();
        if name == 0 || name > NAME_MAX_CHARS {
            return Err(ProfileError::Name);
        }
        if self.bio.chars().count() > BIO_MAX_CHARS {
            return Err(ProfileError::Bio);
        }
        Ok(())
    }

    fn encode(&self, bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&sha3(self.name.as_bytes()));
        bytes.extend_from_slice(&sha3(self.bio.as_bytes()));
        match self.avatar {
            Some(avatar) => {
                bytes.push(HAS_AVATAR);
                bytes.extend_from_slice(&avatar);
            }
            None => bytes.push(NO_AVATAR),
        }
    }
}

impl ProfileCard {
    #[must_use]
    pub const fn private(&self) -> bool {
        matches!(self.face, ProfileFace::Sealed { .. })
    }

    pub fn check(&self) -> Result<(), ProfileError> {
        check_username(&self.username)?;
        if self.seal_key.len() != SEAL_PUBLIC_KEY_LEN {
            return Err(ProfileError::SealKey);
        }
        match &self.face {
            ProfileFace::Open(details) => details.check(),
            ProfileFace::Sealed { .. } => Ok(()),
        }
    }
}

impl SealedDetails {
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = self.salt.to_vec();
        encode_text(&mut bytes, &self.details.name);
        encode_text(&mut bytes, &self.details.bio);
        match self.details.avatar {
            Some(avatar) => {
                bytes.push(HAS_AVATAR);
                bytes.extend_from_slice(&avatar);
            }
            None => bytes.push(NO_AVATAR),
        }
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(bytes);
        let salt = reader.array()?;
        let name = reader.text()?;
        let bio = reader.text()?;
        let avatar = match reader.u8()? {
            NO_AVATAR => None,
            HAS_AVATAR => Some(reader.array()?),
            other => return Err(DecodeError::UnknownTag(other)),
        };
        reader.finish()?;
        Ok(Self {
            salt,
            details: ProfileDetails { name, bio, avatar },
        })
    }

    pub fn face(&self) -> Result<ProfileFace, ProfileError> {
        self.details.check()?;
        let mut committed = DETAILS_DOMAIN.to_vec();
        committed.extend(self.to_bytes());
        Ok(ProfileFace::Sealed {
            commitment: sha3(&committed),
        })
    }
}

#[must_use]
pub fn profile_message(account: &AccountId, card: &ProfileCard, timestamp_ms: u64) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(PROFILE_DOMAIN);
    bytes.extend_from_slice(account.as_bytes());
    bytes.extend_from_slice(&sha3(card.username.as_bytes()));
    bytes.extend_from_slice(&sha3(&card.seal_key));
    match &card.face {
        ProfileFace::Open(details) => {
            bytes.push(OPEN);
            details.encode(&mut bytes);
        }
        ProfileFace::Sealed { commitment } => {
            bytes.push(SEALED);
            bytes.extend_from_slice(commitment);
        }
    }
    bytes.extend_from_slice(&timestamp_ms.to_be_bytes());
    bytes
}

fn check_username(username: &str) -> Result<(), ProfileError> {
    let length = username.chars().count();
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_';
    if !(USERNAME_MIN_CHARS..=USERNAME_MAX_CHARS).contains(&length)
        || !username.chars().all(allowed)
    {
        return Err(ProfileError::Username);
    }
    Ok(())
}

fn encode_text(bytes: &mut Vec<u8>, text: &str) {
    let length = u64::try_from(text.len()).unwrap_or(u64::MAX);
    bytes.extend_from_slice(&length.to_be_bytes());
    bytes.extend_from_slice(text.as_bytes());
}

#[cfg(test)]
mod tests;
