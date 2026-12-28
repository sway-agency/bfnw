use bfnw_core::{AccountId, Amount, Post, PostBody, PostOrigin, Signature, VerifyingKey};
use libcrux_ml_dsa::ml_dsa_65;

use crate::db::Db;
use crate::restore::chain;

fn signed_sweet() -> Vec<u8> {
    let keys = ml_dsa_65::generate_key_pair([4; 32]);
    let author = VerifyingKey::ml_dsa_65(keys.verification_key.as_slice())
        .unwrap_or_else(|e| unreachable!("{e}"));
    let post = Post {
        author,
        body: PostBody::Sweet {
            text: "Kept across a new chain".to_owned(),
            photo: None,
        },
        origin: PostOrigin::Typed,
        parent: None,
        created_ms: 1,
    };
    let signature = ml_dsa_65::sign(&keys.signing_key, &post.signing_bytes(), &[], [0; 32])
        .map(|signature| signature.as_slice().to_vec())
        .unwrap_or_default();
    let signature = Signature::ml_dsa_65(&signature).unwrap_or_else(|e| unreachable!("{e}"));
    post.into_signed(signature).to_bytes()
}

fn database() -> Db {
    let db = Db::open(":memory:").unwrap_or_else(|e| unreachable!("{e}"));
    let wallet = ml_dsa_65::generate_key_pair([5; 32]);
    let validator = ml_dsa_65::generate_key_pair([6; 32]);
    db.with(|connection| {
        connection.execute(
            "INSERT INTO devices (device_id, wallet_key, validator_key) VALUES ('phone', ?1, ?2)",
            (
                wallet.verification_key.as_slice(),
                validator.verification_key.as_slice(),
            ),
        )?;
        connection.execute(
            "INSERT INTO posts (id, bytes, author, kind, text, text_hash, origin, root,
                received_at_ms) VALUES (x'aa', ?1, 'someone', 2, 'kept', x'10', 0, x'aa', 1)",
            [signed_sweet()],
        )
    })
    .unwrap_or_else(|e| unreachable!("{e}"));
    db
}

#[test]
fn starts_a_new_chain_with_the_welcome_units_and_every_post_not_yet_inscribed() {
    let db = database();
    let mut restored = chain(&db, Amount::new(1_000)).unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(restored.post_pool_len(), 1);
    let produced = restored
        .produce(1, 1)
        .unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(produced.block.posts.len(), 1);
    let wallet = ml_dsa_65::generate_key_pair([5; 32]);
    let key = VerifyingKey::ml_dsa_65(wallet.verification_key.as_slice())
        .unwrap_or_else(|e| unreachable!("{e}"));
    let account = AccountId::from_key(&key);
    assert_eq!(
        restored.state().ledger().account(&account).balance,
        Amount::new(1_000)
    );
}
