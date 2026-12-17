use libcrux_ml_dsa::ml_dsa_65::{self, MLDSA65KeyPair};
use bfnw_core::{
    AccountId, Amount, ChainState, Signature, SignedTransaction, Transaction, VerifyingKey,
    vote_message,
};

use crate::chain::{Chain, SERVER_ID};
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
    chain.add_validator("phone".to_owned(), phone.key());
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
fn finalizes_a_block_once_two_thirds_of_its_committee_voted() {
    let phone = Phone::new(2);
    let mut chain = chain_with(&phone);
    let produced = chain.produce(1, 2).unwrap_or_else(|e| unreachable!("{e}"));
    assert!(produced.committee.iter().any(|member| member == SERVER_ID));
    assert!(!produced.finalized);
    let signature = phone.sign(&vote_message(0, &produced.hash));
    let outcome = chain.vote(0, "phone", &signature, 5);
    assert!(outcome.counted());
    assert!(outcome.finalized_now());
    assert_eq!(outcome.latency_ms, Some(4));
}

#[test]
fn refuses_a_vote_signed_for_another_block() {
    let phone = Phone::new(2);
    let mut chain = chain_with(&phone);
    assert!(chain.produce(1, 2).is_ok());
    let signature = phone.sign(b"something else");
    assert_eq!(
        chain.vote(0, "phone", &signature, 5).label(),
        "invalid_signature"
    );
}

#[test]
fn counts_a_vote_only_once() {
    let phone = Phone::new(2);
    let mut chain = chain_with(&phone);
    let produced = chain.produce(1, 2).unwrap_or_else(|e| unreachable!("{e}"));
    let signature = phone.sign(&vote_message(0, &produced.hash));
    assert!(chain.vote(0, "phone", &signature, 5).counted());
    assert_eq!(chain.vote(0, "phone", &signature, 6).label(), "duplicate");
}
