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
