use crate::test_support::TestSigner;
use crate::{AccountId, Amount, AmountError, Ledger, LedgerError, SignedTransaction, Transaction};

const RECIPIENT: AccountId = AccountId::from_bytes([9; 32]);

fn funded_ledger(signer: &TestSigner, units: u64) -> Ledger {
    let sender = AccountId::from_key(&signer.verifying_key());
    Ledger::with_genesis(&[(sender, Amount::new(units))]).unwrap_or_else(|e| unreachable!("{e}"))
}

fn signed(signer: &TestSigner, recipient: AccountId, units: u64, nonce: u64) -> SignedTransaction {
    let transaction = Transaction {
        sender: signer.verifying_key(),
        recipient,
        amount: Amount::new(units),
        nonce,
    };
    let signature = signer.sign(&transaction.signing_bytes());
    transaction.into_signed(signature)
}

#[test]
fn moves_the_amount_and_advances_the_nonce() {
    let signer = TestSigner::from_seed(1);
    let sender = AccountId::from_key(&signer.verifying_key());
    let mut ledger = funded_ledger(&signer, 100);
    assert_eq!(ledger.apply(&signed(&signer, RECIPIENT, 30, 0)), Ok(()));
    assert_eq!(ledger.account(&sender).balance, Amount::new(70));
    assert_eq!(ledger.account(&sender).next_nonce, 1);
    assert_eq!(ledger.account(&RECIPIENT).balance, Amount::new(30));
}

#[test]
fn refuses_to_replay_a_transaction() {
    let signer = TestSigner::from_seed(1);
    let mut ledger = funded_ledger(&signer, 100);
    let transaction = signed(&signer, RECIPIENT, 30, 0);
    assert_eq!(ledger.apply(&transaction), Ok(()));
    assert_eq!(
        ledger.apply(&transaction),
        Err(LedgerError::UnexpectedNonce {
            expected: 1,
            actual: 0
        })
    );
}

#[test]
fn leaves_the_ledger_untouched_when_the_balance_is_too_low() {
    let signer = TestSigner::from_seed(1);
    let mut ledger = funded_ledger(&signer, 10);
    let before = ledger.clone();
    assert_eq!(
        ledger.apply(&signed(&signer, RECIPIENT, 11, 0)),
        Err(LedgerError::Amount(AmountError::Insufficient))
    );
    assert_eq!(ledger, before);
}

#[test]
fn refuses_a_forged_signature() {
    let signer = TestSigner::from_seed(1);
    let forger = TestSigner::from_seed(2);
    let mut ledger = funded_ledger(&signer, 100);
    let transaction = Transaction {
        sender: signer.verifying_key(),
        recipient: RECIPIENT,
        amount: Amount::new(30),
        nonce: 0,
    };
    let signature = forger.sign(&transaction.signing_bytes());
    assert!(matches!(
        ledger.apply(&transaction.into_signed(signature)),
        Err(LedgerError::Signature(_))
    ));
}

#[test]
fn refuses_a_transfer_to_oneself() {
    let signer = TestSigner::from_seed(1);
    let sender = AccountId::from_key(&signer.verifying_key());
    let mut ledger = funded_ledger(&signer, 100);
    assert_eq!(
        ledger.apply(&signed(&signer, sender, 10, 0)),
        Err(LedgerError::SelfTransfer)
    );
}

#[test]
fn refuses_an_empty_transfer() {
    let signer = TestSigner::from_seed(1);
    let mut ledger = funded_ledger(&signer, 100);
    assert_eq!(
        ledger.apply(&signed(&signer, RECIPIENT, 0, 0)),
        Err(LedgerError::ZeroAmount)
    );
}

#[test]
fn refuses_a_genesis_that_overflows() {
    let account = AccountId::from_bytes([1; 32]);
    let allocations = [(account, Amount::new(u64::MAX)), (account, Amount::new(1))];
    assert_eq!(
        Ledger::with_genesis(&allocations),
        Err(LedgerError::Amount(AmountError::Overflow))
    );
}
