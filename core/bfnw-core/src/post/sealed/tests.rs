use crate::test_support::TestSigner;
use crate::{
    Envelope, Post, PostBody, PostError, PostId, PostOrigin, SealedKind, SignedPost, content_hash,
};

fn photo() -> PostBody {
    PostBody::Photo {
        photo: content_hash(b"jpeg bytes"),
        caption: "Only for my circle".to_owned(),
    }
}

fn envelope(body: PostBody) -> Envelope {
    Envelope {
        salt: [9; 32],
        body,
    }
}

fn sealed(body: PostBody) -> PostBody {
    envelope(body)
        .sealed()
        .unwrap_or_else(|e| unreachable!("{e}"))
}

fn post_with(body: PostBody, parent: Option<PostId>) -> Post {
    Post {
        author: TestSigner::from_seed(7).verifying_key(),
        body,
        origin: PostOrigin::Captured,
        parent,
        created_ms: 1_766_000_000_000,
    }
}

#[test]
fn shows_only_the_kind_and_the_media_hashes_of_a_sealed_photo() {
    let PostBody::Sealed { kind, hints, .. } = sealed(photo()) else {
        unreachable!("a sealed body")
    };
    assert_eq!(kind, SealedKind::Photo);
    assert_eq!(hints, vec![content_hash(b"jpeg bytes")]);
}

#[test]
fn hides_the_caption_behind_a_salted_commitment() {
    let other = PostBody::Photo {
        photo: content_hash(b"jpeg bytes"),
        caption: "Another caption".to_owned(),
    };
    let salted = Envelope {
        salt: [8; 32],
        body: photo(),
    };
    assert_ne!(sealed(photo()), sealed(other));
    assert_ne!(Ok(sealed(photo())), salted.sealed());
}

#[test]
fn reads_back_an_envelope_and_finds_it_matches_the_post() {
    let opened = Envelope::from_bytes(&envelope(photo()).to_bytes());
    let opened = opened.unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(opened.sealed(), Ok(sealed(photo())));
}

#[test]
fn refuses_to_seal_a_body_twice() {
    assert_eq!(
        envelope(sealed(photo())).sealed(),
        Err(PostError::SealedTwice)
    );
}

#[test]
fn reads_back_a_signed_sealed_post() {
    let post = post_with(sealed(photo()), None);
    let signature = TestSigner::from_seed(7).sign(&post.signing_bytes());
    let signed = post.into_signed(signature);
    assert_eq!(SignedPost::from_bytes(&signed.to_bytes()), Ok(signed));
}

#[test]
fn asks_a_sealed_comment_to_answer_a_post() {
    let comment = sealed(PostBody::Comment {
        text: "Lovely".to_owned(),
    });
    let parent = Some(PostId::from_slice(&[1; 32]).unwrap_or_else(|| unreachable!()));
    assert_eq!(
        post_with(comment.clone(), None).check(),
        Err(PostError::CommentWithoutPost)
    );
    assert_eq!(post_with(comment, parent).check(), Ok(()));
}

#[test]
fn refuses_a_sealed_repost() {
    let parent = Some(PostId::from_slice(&[1; 32]).unwrap_or_else(|| unreachable!()));
    assert_eq!(
        post_with(sealed(photo()), parent).check(),
        Err(PostError::SealedRepost)
    );
}

#[test]
fn refuses_more_than_two_hints() {
    let crowded = PostBody::Sealed {
        kind: SealedKind::Video,
        commitment: [1; 32],
        hints: vec![[2; 32]; 3],
    };
    assert_eq!(crowded.check(), Err(PostError::TooManyHints));
}

#[test]
fn shows_the_text_hash_of_a_sealed_sweet_then_its_photo() {
    let sweet = PostBody::Sweet {
        text: "Hello circle".to_owned(),
        photo: Some([3; 32]),
    };
    let PostBody::Sealed { hints, .. } = sealed(sweet) else {
        unreachable!("a sealed body")
    };
    assert_eq!(hints, vec![content_hash(b"Hello circle"), [3; 32]]);
}
