use libcrux_ml_dsa::ml_dsa_65;

use crate::{CoreError, DraftBody, PostDraft, hash_content, post_signing_bytes, signed_post};

fn draft(key: Vec<u8>, parent: Option<Vec<u8>>) -> PostDraft {
    PostDraft {
        author_key: key,
        body: DraftBody::Photo {
            photo: hash_content(b"a photo".to_vec()),
            caption: "Signed at capture".to_owned(),
        },
        origin: 2,
        parent,
        created_ms: 42,
    }
}

fn sign(keys: &ml_dsa_65::MLDSA65KeyPair, message: &[u8]) -> Vec<u8> {
    ml_dsa_65::sign(&keys.signing_key, message, &[], [0; 32])
        .map(|signature| signature.as_slice().to_vec())
        .unwrap_or_default()
}

#[test]
fn publishes_a_post_signed_by_its_author() {
    let keys = ml_dsa_65::generate_key_pair([5; 32]);
    let key = keys.verification_key.as_slice().to_vec();
    let message = post_signing_bytes(draft(key.clone(), None)).unwrap_or_default();
    let published = signed_post(draft(key, None), sign(&keys, &message));
    assert!(published.is_ok_and(|post| post.id.len() == 32 && post.bytes.len() > message.len()));
}

#[test]
fn refuses_a_signature_over_something_else() {
    let keys = ml_dsa_65::generate_key_pair([5; 32]);
    let key = keys.verification_key.as_slice().to_vec();
    assert_eq!(
        signed_post(draft(key, None), sign(&keys, b"other")).err(),
        Some(CoreError::InvalidSignature)
    );
}

#[test]
fn refuses_an_unknown_origin_or_a_broken_parent() {
    let key = ml_dsa_65::generate_key_pair([5; 32])
        .verification_key
        .as_slice()
        .to_vec();
    let mut unknown = draft(key.clone(), None);
    unknown.origin = 7;
    assert_eq!(
        post_signing_bytes(unknown).err(),
        Some(CoreError::InvalidPost)
    );
    assert_eq!(
        post_signing_bytes(draft(key, Some(vec![1; 5]))).err(),
        Some(CoreError::InvalidPost)
    );
}

#[test]
fn refuses_a_sweet_that_is_too_long() {
    let key = ml_dsa_65::generate_key_pair([5; 32])
        .verification_key
        .as_slice()
        .to_vec();
    let mut long = draft(key, None);
    long.body = DraftBody::Sweet {
        text: "a".repeat(141),
        photo: None,
    };
    assert_eq!(post_signing_bytes(long).err(), Some(CoreError::InvalidPost));
}

#[test]
fn signs_a_comment_only_when_it_answers_a_post() {
    let key = ml_dsa_65::generate_key_pair([5; 32])
        .verification_key
        .as_slice()
        .to_vec();
    let mut reply = draft(key, Some(vec![7; 32]));
    reply.body = DraftBody::Comment {
        text: "Trop beau".to_owned(),
    };
    assert!(post_signing_bytes(reply.clone()).is_ok());
    reply.parent = None;
    assert_eq!(
        post_signing_bytes(reply).err(),
        Some(CoreError::InvalidPost)
    );
}
