use crate::test_support::TestSigner;
use crate::{AccountId, Amount, Block, BlockHash, DecodeError, Mint, Transaction};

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
        posts: vec![],
        attestations: vec![],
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
fn reads_back_a_block_that_carries_a_post() {
    let signer = TestSigner::from_seed(2);
    let post = crate::Post {
        author: signer.verifying_key(),
        body: crate::PostBody::Photo {
            photo: crate::content_hash(b"photo"),
            caption: "At the beach".to_owned(),
        },
        origin: crate::PostOrigin::Imported,
        parent: None,
        created_ms: 9,
    };
    let signature = signer.sign(&post.signing_bytes());
    let mut block = block_with_transfer(10);
    block.posts = vec![post.into_signed(signature)];
    let bytes = block.to_bytes().unwrap_or_default();
    assert_eq!(Block::from_bytes(&bytes), Ok(block));
}
