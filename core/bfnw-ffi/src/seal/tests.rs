use libcrux_ml_dsa::ml_dsa_65;

use crate::{
    CoreError, DraftBody, PostDraft, SealUse, hash_content, open_media, open_post,
    post_signing_bytes, reseal, seal_keys, seal_media, seal_post, signed_post, unwrap_circle_key,
    wrap_circle_key,
};

const OWNER: [u8; 32] = [6; 32];

fn photo() -> DraftBody {
    DraftBody::Photo {
        photo: hash_content(b"a photo".to_vec()),
        caption: "For my circle".to_owned(),
    }
}

fn published(sealed_body: DraftBody) -> Vec<u8> {
    let keys = ml_dsa_65::generate_key_pair([5; 32]);
    let draft = PostDraft {
        author_key: keys.verification_key.as_slice().to_vec(),
        body: sealed_body,
        origin: 2,
        parent: None,
        created_ms: 42,
    };
    let message = post_signing_bytes(draft.clone()).unwrap_or_default();
    let signature = ml_dsa_65::sign(&keys.signing_key, &message, &[], [0; 32])
        .map(|signature| signature.as_slice().to_vec())
        .unwrap_or_default();
    signed_post(draft, signature)
        .map(|post| post.bytes)
        .unwrap_or_default()
}

#[test]
fn hands_the_circle_key_to_a_follower() {
    let follower = seal_keys(vec![1; 64]).unwrap_or_else(|e| unreachable!("{e}"));
    let wrapped = wrap_circle_key(follower.public, vec![7; 32], vec![3; 32]).unwrap_or_default();
    assert_eq!(
        unwrap_circle_key(follower.private, wrapped),
        Ok(vec![7; 32])
    );
}

#[test]
fn opens_a_sealed_post_for_a_follower_and_finds_its_body() {
    let sealed = seal_post(
        vec![7; 32],
        OWNER.to_vec(),
        photo(),
        vec![2; 32],
        vec![1; 24],
    );
    let sealed = sealed.unwrap_or_else(|e| unreachable!("{e}"));
    let bytes = published(sealed.body);
    let opened = open_post(
        vec![7; 32],
        OWNER.to_vec(),
        bytes.clone(),
        sealed.envelope.clone(),
    );
    assert!(matches!(opened, Ok(DraftBody::Photo { caption, .. }) if caption == "For my circle"));
    assert_eq!(
        open_post(vec![8; 32], OWNER.to_vec(), bytes, sealed.envelope).err(),
        Some(CoreError::Unreadable)
    );
}

#[test]
fn opens_a_sealed_media_only_when_it_is_the_promised_file() {
    let plain = b"jpeg bytes".to_vec();
    let hash = hash_content(plain.clone());
    let sealed = seal_media(vec![7; 32], OWNER.to_vec(), plain.clone(), vec![1; 24]);
    let sealed = sealed.unwrap_or_default();
    assert_eq!(
        open_media(vec![7; 32], OWNER.to_vec(), hash, sealed.clone()),
        Ok(plain)
    );
    let other = hash_content(b"other".to_vec());
    assert_eq!(
        open_media(vec![7; 32], OWNER.to_vec(), other, sealed).err(),
        Some(CoreError::Unreadable)
    );
}

#[test]
fn reseals_a_media_for_the_new_circle_key() {
    let plain = b"jpeg bytes".to_vec();
    let hash = hash_content(plain.clone());
    let sealed = seal_media(vec![7; 32], OWNER.to_vec(), plain.clone(), vec![1; 24]);
    let moved = reseal(
        vec![7; 32],
        vec![9; 32],
        sealed.unwrap_or_default(),
        SealUse::Media,
        OWNER.to_vec(),
        hash.clone(),
        vec![2; 24],
    );
    let opened = open_media(vec![9; 32], OWNER.to_vec(), hash, moved.unwrap_or_default());
    assert_eq!(opened, Ok(plain));
}
