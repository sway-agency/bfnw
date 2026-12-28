use bfnw_core::{AccountId, Amount, Block, BlockHash, Mint};

use crate::{CoreError, Replica};

fn genesis() -> Vec<u8> {
    Block {
        height: 0,
        previous: BlockHash::ZERO,
        timestamp_ms: 10,
        mints: vec![Mint {
            account: AccountId::from_bytes([1; 32]),
            amount: Amount::new(50),
        }],
        transactions: vec![],
        posts: vec![],
        attestations: vec![],
    }
    .to_bytes()
    .unwrap_or_default()
}

#[test]
fn applies_a_block_and_reports_it() {
    let replica = Replica::new();
    let applied = replica
        .apply_block(genesis())
        .unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(applied.height, 0);
    assert_eq!(applied.mints, 1);
    assert_eq!(replica.next_height(), Ok(1));
    assert_eq!(replica.balance(vec![1; 32]), Ok(50));
}

#[test]
fn refuses_the_same_block_twice() {
    let replica = Replica::new();
    assert!(replica.apply_block(genesis()).is_ok());
    assert_eq!(
        replica.apply_block(genesis()).err(),
        Some(CoreError::UnexpectedHeight)
    );
}

#[test]
fn refuses_garbage() {
    assert_eq!(
        Replica::new().apply_block(vec![1, 2, 3]).err(),
        Some(CoreError::InvalidBlock)
    );
}

fn funded_transfer_block() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let keys = libcrux_ml_dsa::ml_dsa_65::generate_key_pair([4; 32]);
    let key = keys.verification_key.as_slice().to_vec();
    let sender = crate::account_id(key.clone()).unwrap_or_default();
    let message =
        crate::transfer_signing_bytes(key.clone(), vec![9; 32], 30, 0).unwrap_or_default();
    let signature = libcrux_ml_dsa::ml_dsa_65::sign(&keys.signing_key, &message, &[], [0; 32])
        .map(|signature| signature.as_slice().to_vec())
        .unwrap_or_default();
    let transaction =
        crate::signed_transfer(key, vec![9; 32], 30, 0, signature).unwrap_or_default();
    let block = Block {
        height: 0,
        previous: BlockHash::ZERO,
        timestamp_ms: 10,
        mints: vec![Mint {
            account: AccountId::from_slice(&sender).unwrap_or(AccountId::from_bytes([0; 32])),
            amount: Amount::new(100),
        }],
        transactions: vec![
            bfnw_core::SignedTransaction::from_bytes(&transaction)
                .unwrap_or_else(|e| unreachable!("{e}")),
        ],
        posts: vec![],
        attestations: vec![],
    };
    (block.to_bytes().unwrap_or_default(), sender, transaction)
}

#[test]
fn reports_the_credits_and_transfers_of_a_block() {
    let (block, sender, _) = funded_transfer_block();
    let applied = Replica::new()
        .apply_block(block)
        .unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(applied.credits.len(), 1);
    assert_eq!(applied.credits[0].account, sender);
    assert_eq!(applied.credits[0].units, 100);
    assert_eq!(applied.transfers.len(), 1);
    let transfer = &applied.transfers[0];
    assert_eq!(transfer.sender, sender);
    assert_eq!(transfer.recipient, vec![9; 32]);
    assert_eq!(transfer.units, 30);
    assert_eq!(transfer.nonce, 0);
    assert_eq!(transfer.hash.len(), 32);
}

#[test]
fn reports_the_security_rewards_of_a_block() {
    let replica = Replica::new();
    let genesis_applied = replica
        .apply_block(genesis())
        .unwrap_or_else(|e| unreachable!("{e}"));
    let keys = libcrux_ml_dsa::ml_dsa_65::generate_key_pair([7; 32]);
    let phone = vec![5; 32];
    let message = crate::attestation_bytes(0, genesis_applied.hash.clone(), phone.clone())
        .unwrap_or_default();
    let signature = libcrux_ml_dsa::ml_dsa_65::sign(&keys.signing_key, &message, &[], [0; 32])
        .map(|signature| signature.as_slice().to_vec())
        .unwrap_or_default();
    let attestation = bfnw_core::Attestation {
        validator: bfnw_core::VerifyingKey::ml_dsa_65(keys.verification_key.as_slice())
            .unwrap_or_else(|e| unreachable!("{e}")),
        height: 0,
        block: BlockHash::from_slice(&genesis_applied.hash).unwrap_or(BlockHash::ZERO),
        reward_to: AccountId::from_bytes([5; 32]),
    }
    .into_signed(
        bfnw_core::Signature::ml_dsa_65(&signature).unwrap_or_else(|e| unreachable!("{e}")),
    );
    let block = Block {
        height: 1,
        previous: BlockHash::from_slice(&genesis_applied.hash).unwrap_or(BlockHash::ZERO),
        timestamp_ms: 10 + bfnw_core::HEARTBEAT_MS,
        mints: vec![],
        transactions: vec![],
        posts: vec![],
        attestations: vec![attestation],
    };
    let applied = replica
        .apply_block(block.to_bytes().unwrap_or_default())
        .unwrap_or_else(|e| unreachable!("{e}"));
    let budget = bfnw_core::SECURITY_REWARD_PER_BLOCK.units();
    assert_eq!(applied.attestations, 1);
    assert_eq!(applied.rewards.len(), 1);
    assert_eq!(applied.rewards[0].account, phone.clone());
    assert_eq!(applied.rewards[0].units, budget);
    assert_eq!(replica.balance(phone), Ok(budget));
}
