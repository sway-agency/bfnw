use crate::seal::{
    CircleKey, SealError, SealKeyPair, SealPurpose, open, seal, seal_context, unwrap_circle,
    wrap_circle,
};

const AAD: &[u8] = b"bfnw/test";

fn keys(seed: u8) -> SealKeyPair {
    SealKeyPair::from_seed([seed; 64])
}

#[test]
fn hands_the_circle_key_to_a_follower_and_only_to_them() {
    let follower = keys(1);
    let stranger = keys(2);
    let circle = CircleKey::from_bytes([7; 32]);
    let wrapped = wrap_circle(follower.public(), &circle, [3; 32]).unwrap_or_default();
    assert_eq!(
        unwrap_circle(follower.private(), &wrapped),
        Ok(circle.clone())
    );
    assert_ne!(unwrap_circle(stranger.private(), &wrapped), Ok(circle));
}

#[test]
fn refuses_a_public_key_that_is_not_ml_kem() {
    let circle = CircleKey::from_bytes([7; 32]);
    assert_eq!(
        wrap_circle(&[1, 2, 3], &circle, [3; 32]),
        Err(SealError::InvalidKey)
    );
}

#[test]
fn opens_what_it_sealed_with_the_same_key_and_context() {
    let circle = CircleKey::from_bytes([7; 32]);
    let sealed = seal(&circle, b"private caption", AAD, [9; 24]).unwrap_or_default();
    assert_eq!(open(&circle, &sealed, AAD), Ok(b"private caption".to_vec()));
    assert!(!sealed.windows(7).any(|window| window == b"private"));
}

#[test]
fn refuses_another_key_another_context_or_a_changed_byte() {
    let circle = CircleKey::from_bytes([7; 32]);
    let mut sealed = seal(&circle, b"private caption", AAD, [9; 24]).unwrap_or_default();
    let other = CircleKey::from_bytes([8; 32]);
    assert_eq!(open(&other, &sealed, AAD), Err(SealError::Unreadable));
    assert_eq!(
        open(&circle, &sealed, b"elsewhere"),
        Err(SealError::Unreadable)
    );
    if let Some(last) = sealed.last_mut() {
        *last ^= 1;
    }
    assert_eq!(open(&circle, &sealed, AAD), Err(SealError::Unreadable));
}

#[test]
fn binds_a_context_to_its_purpose_its_owner_and_its_digest() {
    let me = crate::AccountId::from_bytes([1; 32]);
    let them = crate::AccountId::from_bytes([2; 32]);
    let base = seal_context(SealPurpose::Post, &me, &[3; 32]);
    assert_ne!(base, seal_context(SealPurpose::Media, &me, &[3; 32]));
    assert_ne!(base, seal_context(SealPurpose::Profile, &me, &[3; 32]));
    assert_ne!(base, seal_context(SealPurpose::Post, &them, &[3; 32]));
    assert_ne!(base, seal_context(SealPurpose::Post, &me, &[4; 32]));
}
