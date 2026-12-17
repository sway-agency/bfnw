use crate::test_support::TestSigner;
use crate::{AccountId, Amount, Transaction};

fn transfer(nonce: u64, units: u64) -> Transaction {
    Transaction {
        sender: TestSigner::from_seed(1).verifying_key(),
        recipient: AccountId::from_bytes([9; 32]),
        amount: Amount::new(units),
        nonce,
    }
}

#[test]
fn signs_different_bytes_for_a_different_nonce() {
    assert_ne!(
        transfer(0, 10).signing_bytes(),
        transfer(1, 10).signing_bytes()
    );
}

#[test]
fn signs_different_bytes_for_a_different_amount() {
    assert_ne!(
        transfer(0, 10).signing_bytes(),
        transfer(0, 11).signing_bytes()
    );
}

#[test]
fn verifies_a_transaction_signed_by_its_sender() {
    let transaction = transfer(0, 10);
    let signature = TestSigner::from_seed(1).sign(&transaction.signing_bytes());
    assert_eq!(transaction.into_signed(signature).verify(), Ok(()));
}

#[test]
fn rejects_a_transaction_signed_by_someone_else() {
    let transaction = transfer(0, 10);
    let signature = TestSigner::from_seed(2).sign(&transaction.signing_bytes());
    assert!(transaction.into_signed(signature).verify().is_err());
}
