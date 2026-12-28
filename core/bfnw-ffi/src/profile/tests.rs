use libcrux_ml_dsa::ml_dsa_65;

use crate::{
    CoreError, FaceDraft, ProfileDraft, ProfileIssue, account_id, open_profile, profile_bytes,
    profile_issue, seal_profile, verified_seal_key,
};

const OWNER: [u8; 32] = [6; 32];

fn open_face() -> FaceDraft {
    FaceDraft::Open {
        name: "Louise".to_owned(),
        bio: String::new(),
        avatar: Some(vec![3; 32]),
    }
}

fn draft(username: &str, face: FaceDraft) -> ProfileDraft {
    ProfileDraft {
        username: username.to_owned(),
        seal_key: vec![1; 1184],
        face,
    }
}

#[test]
fn signs_a_valid_profile() {
    assert!(profile_bytes(vec![1; 32], draft("louise", open_face()), 9).is_ok());
    assert_eq!(profile_issue(draft("louise", open_face())), None);
}

#[test]
fn names_what_is_wrong_with_a_profile() {
    assert_eq!(
        profile_issue(draft("Louise", open_face())),
        Some(ProfileIssue::Username)
    );
    assert_eq!(
        profile_bytes(vec![1; 32], draft("x", open_face()), 9).err(),
        Some(CoreError::InvalidProfile)
    );
}

#[test]
fn seals_the_details_of_a_private_profile_for_the_circle() {
    let sealed = seal_profile(
        vec![7; 32],
        OWNER.to_vec(),
        open_face(),
        vec![2; 32],
        vec![1; 24],
    );
    let sealed = sealed.unwrap_or_else(|e| unreachable!("{e}"));
    let face = FaceDraft::Sealed {
        commitment: sealed.commitment.clone(),
    };
    assert!(profile_bytes(vec![1; 32], draft("louise", face), 9).is_ok());
    let opened = open_profile(
        vec![7; 32],
        OWNER.to_vec(),
        sealed.commitment.clone(),
        sealed.envelope.clone(),
    );
    assert!(matches!(opened, Ok(FaceDraft::Open { name, .. }) if name == "Louise"));
    assert_eq!(
        open_profile(vec![7; 32], OWNER.to_vec(), vec![0; 32], sealed.envelope).err(),
        Some(CoreError::Unreadable)
    );
}

#[test]
fn trusts_a_seal_key_only_when_the_account_signed_it() {
    let keys = ml_dsa_65::generate_key_pair([5; 32]);
    let social = keys.verification_key.as_slice().to_vec();
    let account = account_id(social.clone()).unwrap_or_default();
    let profile = draft("louise", open_face());
    let message = profile_bytes(account.clone(), profile.clone(), 9).unwrap_or_default();
    let signature = ml_dsa_65::sign(&keys.signing_key, &message, &[], [0; 32])
        .map(|signature| signature.as_slice().to_vec())
        .unwrap_or_default();
    let trusted = verified_seal_key(
        account.clone(),
        social.clone(),
        profile.clone(),
        9,
        signature.clone(),
    );
    assert_eq!(trusted, Ok(vec![1; 1184]));
    let mut swapped = profile;
    swapped.seal_key = vec![2; 1184];
    assert_eq!(
        verified_seal_key(account, social, swapped, 9, signature).err(),
        Some(CoreError::InvalidSignature)
    );
}
