use axum::http::StatusCode;
use bfnw_core::{
    AccountId, Post, PostBody, PostId, PostOrigin, SealedKind, Signature, SignedPost, VerifyingKey,
};
use libcrux_ml_dsa::ml_dsa_65;
use rusqlite::Connection;

use super::{plan, store};
use crate::api::bytes::hex;
use crate::api::error::ApiError;
use crate::api::post_view::query;

const SCHEMA: &str = include_str!("../../schema.sql");
const SEALED_ROOT: [u8; 32] = [0xaa; 32];

struct Author {
    keys: ml_dsa_65::MLDSA65KeyPair,
    key: VerifyingKey,
    account: String,
}

fn author(seed: u8) -> Author {
    let keys = ml_dsa_65::generate_key_pair([seed; 32]);
    let key = VerifyingKey::ml_dsa_65(keys.verification_key.as_slice())
        .unwrap_or_else(|e| unreachable!("{e}"));
    let account = hex(AccountId::from_key(&key).as_bytes());
    Author { keys, key, account }
}

fn sign(author: &Author, body: PostBody, parent: Option<[u8; 32]>) -> SignedPost {
    let post = Post {
        author: author.key.clone(),
        body,
        origin: PostOrigin::Typed,
        parent: parent.and_then(|id| PostId::from_slice(&id)),
        created_ms: 1,
    };
    let signature = ml_dsa_65::sign(
        &author.keys.signing_key,
        &post.signing_bytes(),
        &[],
        [0; 32],
    )
    .map(|signature| signature.as_slice().to_vec())
    .unwrap_or_default();
    post.into_signed(Signature::ml_dsa_65(&signature).unwrap_or_else(|e| unreachable!("{e}")))
}

fn sealed(kind: SealedKind) -> PostBody {
    PostBody::Sealed {
        kind,
        commitment: [7; 32],
        hints: vec![[8; 32], [9; 32]],
    }
}

fn database(alice: &Author, bob: &Author) -> Connection {
    let connection = Connection::open_in_memory().unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute_batch(SCHEMA)
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute(
            "INSERT INTO social_accounts (account, social_key, username, name, private, token_hash,
                updated_ms, created_ms) VALUES (?1, x'00', 'alice', '', 1, x'01', 1, 1),
                (?2, x'00', 'bob', 'Bob', 0, x'02', 1, 1)",
            [&alice.account, &bob.account],
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
        .execute(
            "INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms, sealed) VALUES (?1, x'00', ?2, 2, '', x'10', 0, ?1, 1, 1)",
            rusqlite::params![&SEALED_ROOT[..], &alice.account],
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    connection
}

fn refusal(
    connection: &Connection,
    signed: &SignedPost,
    account: &str,
    envelope: Option<Vec<u8>>,
) -> Option<StatusCode> {
    plan(connection, signed.post(), account, envelope)
        .unwrap_or_else(|e| unreachable!("{e}"))
        .err()
        .map(|error: ApiError| error.code())
}

#[test]
fn stores_a_sealed_post_with_its_hints_and_its_envelope_at_the_circle_epoch() {
    let (alice, bob) = (author(1), author(2));
    let connection = database(&alice, &bob);
    connection
        .execute(
            "INSERT INTO circle_keys VALUES (?1, ?1, 3, x'00')",
            [&alice.account],
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    let signed = sign(&alice, sealed(SealedKind::Photo), None);
    let sealing = plan(&connection, signed.post(), &alice.account, Some(vec![0xee]))
        .unwrap_or_else(|e| unreachable!("{e}"))
        .unwrap_or_else(|e| unreachable!("{e:?}"));
    let id = signed.id().as_bytes().to_vec();
    store(
        &connection,
        &signed,
        &signed.to_bytes(),
        &id,
        1,
        sealing.as_ref(),
    )
    .unwrap_or_else(|e| unreachable!("{e}"));
    let seen = query(
        &connection,
        &alice.account,
        "p.id = :id",
        "",
        &[(":id", &id)],
    )
    .unwrap_or_default()
    .pop()
    .unwrap_or_else(|| unreachable!("alice sees her post"));
    assert_eq!((seen.sealed, seen.kind, seen.text.as_str()), (true, 0, ""));
    assert_eq!(seen.envelope.as_deref(), Some("ee"));
    assert_eq!(
        (seen.epoch, seen.circle),
        (Some(3), Some(alice.account.clone()))
    );
    assert_eq!(seen.bytes, Some(hex(&signed.to_bytes())));
    let hints: u64 = connection
        .query_row(
            "SELECT COUNT(*) FROM post_hints WHERE post = ?1",
            [&id],
            |row| row.get(0),
        )
        .unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(hints, 2);
}

#[test]
fn seals_a_comment_on_a_sealed_post_for_the_circle_of_the_root_author() {
    let (alice, bob) = (author(1), author(2));
    let connection = database(&alice, &bob);
    let comment = sign(&bob, sealed(SealedKind::Comment), Some(SEALED_ROOT));
    let sealing = plan(&connection, comment.post(), &bob.account, Some(vec![1]))
        .unwrap_or_else(|e| unreachable!("{e}"))
        .unwrap_or_else(|e| unreachable!("{e:?}"));
    assert_eq!(sealing.map(|sealing| sealing.circle), Some(alice.account));
}

#[test]
fn refuses_a_clear_answer_to_a_sealed_post() {
    let (alice, bob) = (author(1), author(2));
    let connection = database(&alice, &bob);
    let comment = PostBody::Comment {
        text: "in clear".to_owned(),
    };
    let answer = sign(&bob, comment, Some(SEALED_ROOT));
    assert_eq!(
        refusal(&connection, &answer, &bob.account, None),
        Some(StatusCode::BAD_REQUEST)
    );
}

#[test]
fn refuses_a_sealed_post_from_a_public_account_or_without_envelope() {
    let (alice, bob) = (author(1), author(2));
    let connection = database(&alice, &bob);
    let from_bob = sign(&bob, sealed(SealedKind::Sweet), None);
    assert_eq!(
        refusal(&connection, &from_bob, &bob.account, Some(vec![1])),
        Some(StatusCode::BAD_REQUEST)
    );
    let from_alice = sign(&alice, sealed(SealedKind::Sweet), None);
    assert_eq!(
        refusal(&connection, &from_alice, &alice.account, None),
        Some(StatusCode::BAD_REQUEST)
    );
}
