use crate::test_support::TestSigner;
use crate::{AccountId, Amount, Block, BlockHash, ChainError, ChainState, Mint, Transaction};

fn genesis(account: AccountId) -> Block {
    Block {
        height: 0,
        previous: BlockHash::ZERO,
        timestamp_ms: 0,
        mints: vec![Mint {
            account,
            amount: Amount::new(100),
        }],
        transactions: vec![],
    }
}

fn transfer_block(chain: &ChainState, signer: &TestSigner, units: u64) -> Block {
    let transaction = Transaction {
        sender: signer.verifying_key(),
        recipient: AccountId::from_bytes([9; 32]),
        amount: Amount::new(units),
        nonce: 0,
    };
    let signature = signer.sign(&transaction.signing_bytes());
    Block {
        height: chain.next_height(),
        previous: chain.tip(),
        timestamp_ms: 1,
        mints: vec![],
        transactions: vec![transaction.into_signed(signature)],
    }
}

#[test]
fn applies_blocks_in_order() {
    let signer = TestSigner::from_seed(1);
    let account = AccountId::from_key(&signer.verifying_key());
    let mut chain = ChainState::default();
    assert!(chain.apply(&genesis(account)).is_ok());
    let block = transfer_block(&chain, &signer, 40);
    assert!(chain.apply(&block).is_ok());
    assert_eq!(chain.next_height(), 2);
    assert_eq!(chain.ledger().account(&account).balance, Amount::new(60));
}

#[test]
fn refuses_a_block_at_the_wrong_height() {
    let mut chain = ChainState::default();
    let mut block = genesis(AccountId::from_bytes([1; 32]));
    block.height = 5;
    assert_eq!(
        chain.apply(&block),
        Err(ChainError::UnexpectedHeight {
            expected: 0,
            actual: 5
        })
    );
}

#[test]
fn refuses_a_block_that_does_not_follow_the_tip() {
    let mut chain = ChainState::default();
    let mut block = genesis(AccountId::from_bytes([1; 32]));
    block.previous = BlockHash::from_bytes([3; 32]);
    assert_eq!(chain.apply(&block), Err(ChainError::WrongPrevious));
}

#[test]
fn leaves_the_chain_untouched_when_a_block_is_invalid() {
    let signer = TestSigner::from_seed(1);
    let account = AccountId::from_key(&signer.verifying_key());
    let mut chain = ChainState::default();
    assert!(chain.apply(&genesis(account)).is_ok());
    let before = chain.clone();
    let block = transfer_block(&chain, &signer, 500);
    assert!(chain.apply(&block).is_err());
    assert_eq!(chain, before);
}

#[test]
fn gives_the_same_state_root_to_two_replicas() {
    let account = AccountId::from_bytes([1; 32]);
    let mut first = ChainState::default();
    let mut second = ChainState::default();
    assert!(first.apply(&genesis(account)).is_ok());
    assert!(second.apply(&genesis(account)).is_ok());
    assert_eq!(first.state_root(), second.state_root());
    assert_ne!(first.state_root(), ChainState::default().state_root());
}
