use crate::test_support::TestSigner;
use crate::{
    DecodeError, Post, PostBody, PostError, PostId, PostOrigin, SignatureError, SignedPost,
    content_hash,
};

fn photo() -> PostBody {
    PostBody::Photo {
        photo: content_hash(b"jpeg bytes"),
        caption: "Sunset over the bay".to_owned(),
    }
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

fn signed(post: Post) -> SignedPost {
    let signature = TestSigner::from_seed(7).sign(&post.signing_bytes());
    post.into_signed(signature)
}

fn photo_post(parent: Option<PostId>) -> SignedPost {
    signed(post_with(photo(), parent))
}

fn sweet(text: &str) -> PostBody {
    PostBody::Sweet {
        text: text.to_owned(),
        photo: None,
    }
}

#[test]
fn reads_back_a_signed_post_from_its_bytes() {
    let post = photo_post(None);
    assert_eq!(SignedPost::from_bytes(&post.to_bytes()), Ok(post));
}

#[test]
fn accepts_the_signature_of_its_author() {
    assert_eq!(photo_post(None).verify(), Ok(()));
}

#[test]
fn refuses_a_post_whose_caption_was_swapped() {
    let signed = photo_post(None);
    let mut post = signed.post().clone();
    post.body = PostBody::Photo {
        photo: content_hash(b"jpeg bytes"),
        caption: "Edited by someone else".to_owned(),
    };
    let forged = post.into_signed(signed.signature().clone());
    assert_eq!(forged.verify(), Err(SignatureError::Invalid));
}

#[test]
fn a_repost_keeps_the_original_it_points_to() {
    let original = photo_post(None);
    let repost = photo_post(Some(original.id()));
    let read = SignedPost::from_bytes(&repost.to_bytes());
    assert_eq!(read.map(|post| post.post().parent), Ok(Some(original.id())));
    assert_ne!(repost.id(), original.id());
}

#[test]
fn hashes_content_like_any_sha3_256_tool() {
    let empty_sha3_256 = [
        0xa7, 0xff, 0xc6, 0xf8, 0xbf, 0x1e, 0xd7, 0x66, 0x51, 0xc1, 0x47, 0x56, 0xa0, 0x61, 0xd6,
        0x62, 0xf5, 0x80, 0xff, 0x4d, 0xe4, 0x3b, 0x49, 0xfa, 0x82, 0xd8, 0x0a, 0x4b, 0x80, 0xf8,
        0x43, 0x4a,
    ];
    assert_eq!(content_hash(b""), empty_sha3_256);
}

#[test]
fn refuses_an_unknown_kind_of_post() {
    let mut bytes = photo_post(None).to_bytes();
    let kind_at = b"bfnw/post/v1".len() + 1 + 1952;
    bytes[kind_at] = 9;
    assert_eq!(
        SignedPost::from_bytes(&bytes),
        Err(DecodeError::UnknownTag(9))
    );
}

#[test]
fn reads_back_every_kind_of_post() {
    let bodies = [
        PostBody::Video {
            video: content_hash(b"mp4"),
            cover: content_hash(b"cover"),
            caption: String::new(),
        },
        PostBody::Sweet {
            text: "Hello, réseau".to_owned(),
            photo: Some(content_hash(b"jpeg")),
        },
        sweet("Just words"),
        PostBody::Story {
            media: content_hash(b"story"),
        },
    ];
    for body in bodies {
        let post = signed(post_with(body, None));
        assert_eq!(SignedPost::from_bytes(&post.to_bytes()), Ok(post));
    }
}

#[test]
fn keeps_a_sweet_between_1_and_140_characters() {
    assert_eq!(post_with(sweet(&"é".repeat(140)), None).check(), Ok(()));
    assert_eq!(
        post_with(sweet(&"é".repeat(141)), None).check(),
        Err(PostError::SweetLength)
    );
    assert_eq!(
        post_with(sweet(""), None).check(),
        Err(PostError::SweetLength)
    );
}

#[test]
fn caps_a_caption_at_2200_characters() {
    let long = PostBody::Photo {
        photo: content_hash(b"jpeg"),
        caption: "a".repeat(2201),
    };
    assert_eq!(post_with(long, None).check(), Err(PostError::CaptionLength));
    assert_eq!(post_with(photo(), None).check(), Ok(()));
}

#[test]
fn refuses_to_repost_a_story() {
    let story = PostBody::Story {
        media: content_hash(b"story"),
    };
    let parent = photo_post(None).id();
    assert_eq!(
        post_with(story, Some(parent)).check(),
        Err(PostError::StoryRepost)
    );
}

#[test]
fn lists_the_files_a_post_signs() {
    let video = PostBody::Video {
        video: content_hash(b"mp4"),
        cover: content_hash(b"cover"),
        caption: String::new(),
    };
    assert_eq!(
        video.media(),
        vec![content_hash(b"mp4"), content_hash(b"cover")]
    );
    assert_eq!(sweet("hi").media(), Vec::<[u8; 32]>::new());
}

fn comment(text: &str) -> PostBody {
    PostBody::Comment {
        text: text.to_owned(),
    }
}

#[test]
fn reads_back_a_comment_on_a_post() {
    let original = photo_post(None);
    let reply = signed(post_with(comment("Magnifique"), Some(original.id())));
    assert_eq!(SignedPost::from_bytes(&reply.to_bytes()), Ok(reply));
}

#[test]
fn keeps_a_comment_between_1_and_300_characters() {
    let parent = Some(photo_post(None).id());
    let check = |text: &str| post_with(comment(text), parent).check();
    assert_eq!(check(&"a".repeat(300)), Ok(()));
    assert_eq!(check(&"a".repeat(301)), Err(PostError::CommentLength));
    assert_eq!(check("   "), Err(PostError::CommentLength));
}

#[test]
fn refuses_a_comment_on_nothing() {
    assert_eq!(
        post_with(comment("Hello"), None).check(),
        Err(PostError::CommentWithoutPost)
    );
}
