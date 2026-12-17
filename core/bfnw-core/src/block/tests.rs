use crate::test_support::TestSigner;
use crate::{AccountId, Amount, Block, BlockHash, DecodeError, Mint, Transaction, vote_message};

fn block_with_transfer(units: u64) -> Block {
    let signer = TestSigner::from_seed(1);
    let transaction = Transaction {
        sender: signer.verifying_key(),
        recipient: AccountId::from_bytes([9; 32]),
        amount: Amount::new(units),
        nonce: 0,
    };
    let signature = signer.sign(&transaction.signing_bytes());
    Block {
        height: 3,
        previous: BlockHash::from_bytes([1; 32]),
        timestamp_ms: 1_700_000_000_000,
        mints: vec![Mint {
            account: AccountId::from_bytes([2; 32]),
            amount: Amount::new(5),
        }],
        transactions: vec![transaction.into_signed(signature)],
    }
}

#[test]
fn reads_back_a_block_from_its_bytes() {
    let block = block_with_transfer(10);
    let bytes = block.to_bytes().unwrap_or_default();
    assert_eq!(Block::from_bytes(&bytes), Ok(block));
}

#[test]
fn changes_its_hash_when_a_transaction_changes() {
    assert_ne!(
        block_with_transfer(10).hash(),
        block_with_transfer(11).hash()
    );
}

#[test]
fn refuses_bytes_with_extra_data() {
    let mut bytes = block_with_transfer(10).to_bytes().unwrap_or_default();
    bytes.push(0);
    assert_eq!(Block::from_bytes(&bytes), Err(DecodeError::TrailingBytes));
}

#[test]
fn signs_a_different_vote_for_each_height() {
    let hash = BlockHash::from_bytes([4; 32]);
    assert_ne!(vote_message(1, &hash), vote_message(2, &hash));
}
