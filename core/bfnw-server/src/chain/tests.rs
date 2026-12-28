use bfnw_core::{
    AccountId, Amount, ChainState, HEARTBEAT_MS, SECURITY_REWARD_PER_BLOCK, Signature,
    SignedTransaction, Transaction, VerifyingKey, attestation_message,
};
use libcrux_ml_dsa::ml_dsa_65::{self, MLDSA65KeyPair};

use crate::chain::{Chain, SERVER_ID, Validator};
use crate::server_key::ServerSigner;

struct Phone {
    keys: MLDSA65KeyPair,
}

impl Phone {
    fn new(seed: u8) -> Self {
        Self {
            keys: ml_dsa_65::generate_key_pair([seed; 32]),
        }
    }

    fn key(&self) -> VerifyingKey {
        VerifyingKey::ml_dsa_65(self.keys.verification_key.as_slice())
            .unwrap_or_else(|e| unreachable!("{e}"))
    }

    fn sign(&self, message: &[u8]) -> Signature {
        let signature = ml_dsa_65::sign(&self.keys.signing_key, message, &[], [0; 32])
            .unwrap_or_else(|e| unreachable!("{e:?}"));
        Signature::ml_dsa_65(signature.as_slice()).unwrap_or_else(|e| unreachable!("{e}"))
    }

    fn account(&self) -> AccountId {
        AccountId::from_key(&self.key())
    }

    fn attest(&self, height: u64, hash: &bfnw_core::BlockHash) -> Signature {
        self.sign(&attestation_message(height, hash, &self.account()))
    }

    fn pay(&self, units: u64, nonce: u64) -> SignedTransaction {
        let transaction = Transaction {
            sender: self.key(),
            recipient: AccountId::from_bytes([9; 32]),
            amount: Amount::new(units),
            nonce,
        };
        let signature = self.sign(&transaction.signing_bytes());
        transaction.into_signed(signature)
    }
}

fn chain_with(phone: &Phone) -> Chain {
    let mut chain = Chain::new(ChainState::default(), ServerSigner::from_seed([1; 32]));
    chain.add_validator(
        "phone".to_owned(),
        Validator {
            key: phone.key(),
            account: phone.account(),
        },
    );
    chain.queue_mint(AccountId::from_key(&phone.key()), Amount::new(100));
    chain
}

#[test]
fn includes_accepted_transactions_in_the_next_block() {
    let phone = Phone::new(2);
    let mut chain = chain_with(&phone);
    assert!(chain.produce(1, 2).is_ok());
    assert!(chain.submit(phone.pay(30, 0)).is_ok());
    let produced = chain.produce(2, 2).unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(produced.block.transactions.len(), 1);
    assert_eq!(chain.mempool_len(), 0);
}

#[test]
fn refuses_a_transaction_that_overspends_the_mempool() {
    let phone = Phone::new(2);
    let mut chain = chain_with(&phone);
    assert!(chain.produce(1, 2).is_ok());
    assert!(chain.submit(phone.pay(80, 0)).is_ok());
    assert!(chain.submit(phone.pay(80, 1)).is_err());
}

#[test]
fn finalizes_a_block_once_two_thirds_of_its_committee_attested() {
    let phone = Phone::new(2);
    let mut chain = chain_with(&phone);
    let produced = chain.produce(1, 2).unwrap_or_else(|e| unreachable!("{e}"));
    assert!(produced.committee.iter().any(|member| member == SERVER_ID));
    assert!(!produced.finalized);
    let signature = phone.attest(0, &produced.hash);
    let outcome = chain.attest(0, "phone", &signature, 5);
    assert!(outcome.counted());
    assert!(outcome.finalized_now());
    assert_eq!(outcome.latency_ms, Some(4));
}

#[test]
fn refuses_an_attestation_signed_for_another_block() {
    let phone = Phone::new(2);
    let mut chain = chain_with(&phone);
    assert!(chain.produce(1, 2).is_ok());
    let signature = phone.sign(b"something else");
    assert_eq!(
        chain.attest(0, "phone", &signature, 5).label(),
        "invalid_signature"
    );
}

#[test]
fn counts_an_attestation_only_once() {
    let phone = Phone::new(2);
    let mut chain = chain_with(&phone);
    let produced = chain.produce(1, 2).unwrap_or_else(|e| unreachable!("{e}"));
    let signature = phone.attest(0, &produced.hash);
    assert!(chain.attest(0, "phone", &signature, 5).counted());
    assert_eq!(chain.attest(0, "phone", &signature, 6).label(), "duplicate");
}

fn text_post(phone: &Phone, text: &str) -> bfnw_core::SignedPost {
    let post = bfnw_core::Post {
        author: phone.key(),
        body: bfnw_core::PostBody::Sweet {
            text: text.to_owned(),
            photo: None,
        },
        origin: bfnw_core::PostOrigin::Typed,
        parent: None,
        created_ms: 1,
    };
    let signature = phone.sign(&post.signing_bytes());
    post.into_signed(signature)
}

#[test]
fn includes_a_published_post_in_the_next_block_once() {
    let mut chain = Chain::new(ChainState::default(), ServerSigner::from_seed([1; 32]));
    let post = text_post(&Phone::new(4), "bonjour");
    assert_eq!(chain.publish(post.clone()), Ok(true));
    assert_eq!(chain.publish(post.clone()), Ok(false));
    let produced = chain.produce(10, 1).unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(produced.block.posts, vec![post]);
}

#[test]
fn refuses_to_publish_a_forged_post() {
    let mut chain = Chain::new(ChainState::default(), ServerSigner::from_seed([1; 32]));
    let phone = Phone::new(4);
    let post = text_post(&phone, "bonjour");
    let forged = bfnw_core::Post {
        body: bfnw_core::PostBody::Sweet {
            text: "autre".to_owned(),
            photo: None,
        },
        ..post.post().clone()
    }
    .into_signed(post.signature().clone());
    assert!(chain.publish(forged).is_err());
    assert_eq!(chain.post_pool_len(), 0);
}

#[test]
fn pays_the_attesters_of_a_block_in_the_next_one() {
    let phone = Phone::new(2);
    let mut chain = chain_with(&phone);
    let produced = chain.produce(1, 2).unwrap_or_else(|e| unreachable!("{e}"));
    let signature = phone.attest(0, &produced.hash);
    assert!(chain.attest(0, "phone", &signature, 5).counted());
    let next = chain
        .produce(HEARTBEAT_MS + 1, 2)
        .unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(next.block.attestations.len(), 2);
    let share = SECURITY_REWARD_PER_BLOCK.units() / 2;
    let balance = chain.state().ledger().account(&phone.account()).balance;
    assert_eq!(balance, Amount::new(100 + share));
}

#[test]
fn does_not_pay_an_attestation_that_arrives_too_late() {
    let phone = Phone::new(2);
    let mut chain = chain_with(&phone);
    let first = chain.produce(1, 2).unwrap_or_else(|e| unreachable!("{e}"));
    assert!(chain.produce(HEARTBEAT_MS + 1, 2).is_ok());
    let signature = phone.attest(0, &first.hash);
    assert!(chain.attest(0, "phone", &signature, 11).counted());
    let next = chain
        .produce(2 * HEARTBEAT_MS + 1, 2)
        .unwrap_or_else(|e| unreachable!("{e}"));
    assert!(
        next.block
            .attestations
            .iter()
            .all(|signed| signed.attestation().height == 1)
    );
}

#[test]
fn waits_for_content_or_the_heartbeat_before_the_next_block() {
    let phone = Phone::new(2);
    let mut chain = chain_with(&phone);
    assert!(chain.block_due(1));
    assert!(chain.produce(1, 2).is_ok());
    assert!(!chain.block_due(2));
    assert!(chain.block_due(HEARTBEAT_MS + 1));
}
