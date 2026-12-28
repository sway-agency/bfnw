use crate::test_support::TestSigner;
use crate::{
    AccountId, Amount, Block, BlockHash, ChainError, ChainState, HEARTBEAT_MS, Mint, Transaction,
};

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
        posts: vec![],
        attestations: vec![],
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
        posts: vec![],
        attestations: vec![],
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

fn post_block(chain: &ChainState, signer: &TestSigner, forged: bool) -> Block {
    sweet_block(chain, signer, forged, "hello")
}

fn sweet_block(chain: &ChainState, signer: &TestSigner, forged: bool, text: &str) -> Block {
    let post = crate::Post {
        author: signer.verifying_key(),
        body: crate::PostBody::Sweet {
            text: text.to_owned(),
            photo: None,
        },
        origin: crate::PostOrigin::Typed,
        parent: None,
        created_ms: 5,
    };
    let message = if forged {
        b"other".to_vec()
    } else {
        post.signing_bytes()
    };
    Block {
        height: chain.next_height(),
        previous: chain.tip(),
        timestamp_ms: 2,
        mints: vec![],
        transactions: vec![],
        posts: vec![post.into_signed(signer.sign(&message))],
        attestations: vec![],
    }
}

#[test]
fn accepts_a_block_with_a_signed_post() {
    let mut chain = ChainState::default();
    let signer = TestSigner::from_seed(3);
    assert!(
        chain
            .apply(&genesis(AccountId::from_bytes([1; 32])))
            .is_ok()
    );
    assert!(chain.apply(&post_block(&chain, &signer, false)).is_ok());
}

#[test]
fn refuses_a_block_with_a_forged_post() {
    let mut chain = ChainState::default();
    let signer = TestSigner::from_seed(3);
    assert!(
        chain
            .apply(&genesis(AccountId::from_bytes([1; 32])))
            .is_ok()
    );
    let tip = chain.tip();
    assert!(matches!(
        chain.apply(&post_block(&chain, &signer, true)),
        Err(ChainError::Post(_))
    ));
    assert_eq!(chain.tip(), tip);
}

fn attested_block(chain: &ChainState, attesters: &[(u8, AccountId)], target: BlockHash) -> Block {
    let height = chain.next_height().saturating_sub(1);
    let attestations = attesters
        .iter()
        .map(|(seed, reward_to)| {
            let signer = TestSigner::from_seed(*seed);
            let attestation = crate::Attestation {
                validator: signer.verifying_key(),
                height,
                block: target,
                reward_to: *reward_to,
            };
            let signature = signer.sign(&attestation.signing_bytes());
            attestation.into_signed(signature)
        })
        .collect();
    Block {
        height: chain.next_height(),
        previous: chain.tip(),
        timestamp_ms: HEARTBEAT_MS,
        mints: vec![],
        transactions: vec![],
        posts: vec![],
        attestations,
    }
}

#[test]
fn rewards_the_devices_that_attested_the_previous_block() {
    let mut chain = ChainState::default();
    assert!(
        chain
            .apply(&genesis(AccountId::from_bytes([1; 32])))
            .is_ok()
    );
    let phone = AccountId::from_bytes([5; 32]);
    let laptop = AccountId::from_bytes([6; 32]);
    let block = attested_block(&chain, &[(10, phone), (11, laptop)], chain.tip());
    assert!(chain.apply(&block).is_ok());
    let share = crate::SECURITY_REWARD_PER_BLOCK.units() / 2;
    assert_eq!(chain.ledger().account(&phone).balance, Amount::new(share));
    assert_eq!(chain.ledger().account(&laptop).balance, Amount::new(share));
}

#[test]
fn refuses_attestations_of_another_block() {
    let mut chain = ChainState::default();
    assert!(
        chain
            .apply(&genesis(AccountId::from_bytes([1; 32])))
            .is_ok()
    );
    let phone = AccountId::from_bytes([5; 32]);
    let block = attested_block(&chain, &[(10, phone)], BlockHash::from_bytes([9; 32]));
    let before = chain.clone();
    assert_eq!(
        chain.apply(&block),
        Err(ChainError::Attestation(crate::AttestationError::WrongBlock))
    );
    assert_eq!(chain, before);
}

#[test]
fn refuses_attestations_in_the_first_block() {
    let mut chain = ChainState::default();
    let mut block = attested_block(
        &chain,
        &[(10, AccountId::from_bytes([5; 32]))],
        BlockHash::ZERO,
    );
    block.height = 0;
    assert_eq!(chain.apply(&block), Err(ChainError::GenesisAttestation));
}

#[test]
fn refuses_a_sweet_longer_than_140_characters() {
    let mut chain = ChainState::default();
    let signer = TestSigner::from_seed(3);
    assert!(
        chain
            .apply(&genesis(AccountId::from_bytes([1; 32])))
            .is_ok()
    );
    let block = sweet_block(&chain, &signer, false, &"a".repeat(141));
    assert_eq!(
        chain.apply(&block),
        Err(ChainError::PostContent(crate::PostError::SweetLength))
    );
}

fn empty_block(chain: &ChainState, timestamp_ms: u64) -> Block {
    Block {
        height: chain.next_height(),
        previous: chain.tip(),
        timestamp_ms,
        mints: vec![],
        transactions: vec![],
        posts: vec![],
        attestations: vec![],
    }
}

fn started_chain() -> ChainState {
    let mut chain = ChainState::default();
    chain
        .apply(&genesis(AccountId::from_bytes([1; 32])))
        .unwrap_or_else(|e| unreachable!("{e}"));
    chain
}

#[test]
fn refuses_an_empty_block_before_the_eight_minute_heartbeat() {
    let mut chain = started_chain();
    let early = empty_block(&chain, HEARTBEAT_MS - 1);
    assert_eq!(chain.apply(&early), Err(ChainError::EmptyTooSoon));
    let due = empty_block(&chain, HEARTBEAT_MS);
    assert!(chain.apply(&due).is_ok());
}

#[test]
fn accepts_a_block_with_content_at_any_time() {
    let signer = TestSigner::from_seed(1);
    let mut chain = ChainState::default();
    let account = AccountId::from_key(&signer.verifying_key());
    assert!(chain.apply(&genesis(account)).is_ok());
    assert!(chain.apply(&transfer_block(&chain, &signer, 1)).is_ok());
}

#[test]
fn refuses_a_block_dated_before_its_parent() {
    let mut chain = started_chain();
    assert!(chain.apply(&empty_block(&chain, HEARTBEAT_MS * 2)).is_ok());
    assert_eq!(
        chain.apply(&empty_block(&chain, HEARTBEAT_MS * 3 - 1)),
        Err(ChainError::EmptyTooSoon)
    );
    let mut late = empty_block(&chain, HEARTBEAT_MS);
    late.mints.push(Mint {
        account: AccountId::from_bytes([2; 32]),
        amount: Amount::new(1),
    });
    assert_eq!(chain.apply(&late), Err(ChainError::TimeWentBack));
}

#[test]
fn says_when_the_next_block_is_due() {
    let chain = started_chain();
    assert!(chain.block_due(true, 1));
    assert!(!chain.block_due(false, HEARTBEAT_MS - 1));
    assert!(chain.block_due(false, HEARTBEAT_MS));
    assert!(ChainState::default().block_due(false, 0));
}
