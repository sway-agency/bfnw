use bfnw_core::{
    AccountId, ProfileCard, ProfileDetails, ProfileError, ProfileFace, SealedDetails, Signature,
    VerifyingKey, open, profile_message, seal,
};

use crate::CoreError;
use crate::seal::{SealUse, array, circle_key, context};

#[derive(Debug, Clone, uniffi::Enum)]
pub enum FaceDraft {
    Open {
        name: String,
        bio: String,
        avatar: Option<Vec<u8>>,
    },
    Sealed {
        commitment: Vec<u8>,
    },
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct ProfileDraft {
    pub username: String,
    pub seal_key: Vec<u8>,
    pub face: FaceDraft,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct SealedProfile {
    pub envelope: Vec<u8>,
    pub commitment: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ProfileIssue {
    Username,
    Name,
    Bio,
    SealKey,
}

#[uniffi::export]
pub fn profile_bytes(
    account_id: Vec<u8>,
    draft: ProfileDraft,
    timestamp_ms: u64,
) -> Result<Vec<u8>, CoreError> {
    let card = card(&draft)?;
    card.check().map_err(|_| CoreError::InvalidProfile)?;
    Ok(profile_message(&account(&account_id)?, &card, timestamp_ms))
}

#[uniffi::export]
#[must_use]
pub fn profile_issue(draft: ProfileDraft) -> Option<ProfileIssue> {
    let error = card(&draft).ok()?.check().err()?;
    Some(match error {
        ProfileError::Username => ProfileIssue::Username,
        ProfileError::Name => ProfileIssue::Name,
        ProfileError::Bio => ProfileIssue::Bio,
        ProfileError::SealKey => ProfileIssue::SealKey,
    })
}

#[uniffi::export]
pub fn seal_profile(
    circle: Vec<u8>,
    owner: Vec<u8>,
    details: FaceDraft,
    salt: Vec<u8>,
    nonce: Vec<u8>,
) -> Result<SealedProfile, CoreError> {
    let ProfileFace::Open(details) = face(&details)? else {
        return Err(CoreError::InvalidProfile);
    };
    let sealed = SealedDetails {
        salt: array(&salt)?,
        details,
    };
    let commitment = commitment(&sealed)?;
    let context = context(SealUse::Profile, &owner, &commitment)?;
    Ok(SealedProfile {
        envelope: seal(
            &circle_key(&circle)?,
            &sealed.to_bytes(),
            &context,
            array(&nonce)?,
        )?,
        commitment: commitment.to_vec(),
    })
}

#[uniffi::export]
pub fn open_profile(
    circle: Vec<u8>,
    owner: Vec<u8>,
    commitment: Vec<u8>,
    envelope: Vec<u8>,
) -> Result<FaceDraft, CoreError> {
    let commitment: [u8; 32] = array(&commitment)?;
    let context = context(SealUse::Profile, &owner, &commitment)?;
    let plain = open(&circle_key(&circle)?, &envelope, &context)?;
    let sealed = SealedDetails::from_bytes(&plain).map_err(|_| CoreError::Unreadable)?;
    if self::commitment(&sealed).ok() != Some(commitment) {
        return Err(CoreError::Unreadable);
    }
    Ok(draft_of(&ProfileFace::Open(sealed.details)))
}

#[uniffi::export]
pub fn verified_seal_key(
    account_id: Vec<u8>,
    social_key: Vec<u8>,
    draft: ProfileDraft,
    timestamp_ms: u64,
    signature: Vec<u8>,
) -> Result<Vec<u8>, CoreError> {
    let key = VerifyingKey::ml_dsa_65(&social_key)?;
    if AccountId::from_key(&key) != account(&account_id)? {
        return Err(CoreError::InvalidAccount);
    }
    let message = profile_bytes(account_id, draft.clone(), timestamp_ms)?;
    key.verify(&message, &Signature::ml_dsa_65(&signature)?)?;
    Ok(draft.seal_key)
}

fn commitment(sealed: &SealedDetails) -> Result<[u8; 32], CoreError> {
    match sealed.face().map_err(|_| CoreError::InvalidProfile)? {
        ProfileFace::Sealed { commitment } => Ok(commitment),
        ProfileFace::Open(_) => Err(CoreError::InvalidProfile),
    }
}

fn account(bytes: &[u8]) -> Result<AccountId, CoreError> {
    AccountId::from_slice(bytes).ok_or(CoreError::InvalidAccount)
}

fn card(draft: &ProfileDraft) -> Result<ProfileCard, CoreError> {
    Ok(ProfileCard {
        username: draft.username.clone(),
        seal_key: draft.seal_key.clone(),
        face: face(&draft.face)?,
    })
}

fn face(draft: &FaceDraft) -> Result<ProfileFace, CoreError> {
    Ok(match draft {
        FaceDraft::Open { name, bio, avatar } => ProfileFace::Open(ProfileDetails {
            name: name.clone(),
            bio: bio.clone(),
            avatar: avatar
                .as_deref()
                .map(array)
                .transpose()
                .map_err(|_| CoreError::InvalidProfile)?,
        }),
        FaceDraft::Sealed { commitment } => ProfileFace::Sealed {
            commitment: array(commitment).map_err(|_| CoreError::InvalidProfile)?,
        },
    })
}

fn draft_of(face: &ProfileFace) -> FaceDraft {
    match face {
        ProfileFace::Open(details) => FaceDraft::Open {
            name: details.name.clone(),
            bio: details.bio.clone(),
            avatar: details.avatar.map(|avatar| avatar.to_vec()),
        },
        ProfileFace::Sealed { commitment } => FaceDraft::Sealed {
            commitment: commitment.to_vec(),
        },
    }
}

#[cfg(test)]
mod tests;
