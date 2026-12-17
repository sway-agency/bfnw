use crate::AccountId;
use crate::test_support::TestSigner;

#[test]
fn derives_the_same_account_from_the_same_key() {
    let signer = TestSigner::from_seed(1);
    assert_eq!(
        AccountId::from_key(&signer.verifying_key()),
        AccountId::from_key(&signer.verifying_key())
    );
}

#[test]
fn derives_different_accounts_from_different_keys() {
    let first = AccountId::from_key(&TestSigner::from_seed(1).verifying_key());
    let second = AccountId::from_key(&TestSigner::from_seed(2).verifying_key());
    assert_ne!(first, second);
}

#[test]
fn reads_an_account_from_its_bytes() {
    assert_eq!(
        AccountId::from_slice(&[7; 32]),
        Some(AccountId::from_bytes([7; 32]))
    );
}

#[test]
fn refuses_bytes_of_the_wrong_length() {
    assert_eq!(AccountId::from_slice(&[7; 31]), None);
}
