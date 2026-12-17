use libcrux_ml_dsa::ml_dsa_65::{self, MLDSA65KeyPair};

use crate::{CoreError, DemoLedger, demo_recipient};

fn device() -> MLDSA65KeyPair {
    ml_dsa_65::generate_key_pair([3; 32])
}

fn sign(device: &MLDSA65KeyPair, message: &[u8]) -> Vec<u8> {
    ml_dsa_65::sign(&device.signing_key, message, &[], [0; 32])
        .unwrap_or_else(|e| unreachable!("{e:?}"))
        .as_slice()
        .to_vec()
}

#[test]
fn applies_a_transfer_signed_by_the_device() {
    let device = device();
    let ledger = DemoLedger::new(device.verification_key.as_slice().to_vec(), 100)
        .unwrap_or_else(|e| unreachable!("{e}"));
    let message = ledger
        .transfer_signing_bytes(demo_recipient(), 30, 0)
        .unwrap_or_else(|e| unreachable!("{e}"));
    let signature = sign(&device, &message);
    assert_eq!(
        ledger.apply_transfer(demo_recipient(), 30, 0, signature),
        Ok(())
    );
    assert_eq!(ledger.balance(ledger.device_account()), Ok(70));
    assert_eq!(ledger.balance(demo_recipient()), Ok(30));
    assert_eq!(ledger.next_nonce(), Ok(1));
}

#[test]
fn refuses_a_transfer_whose_amount_was_changed_after_signing() {
    let device = device();
    let ledger = DemoLedger::new(device.verification_key.as_slice().to_vec(), 100)
        .unwrap_or_else(|e| unreachable!("{e}"));
    let message = ledger
        .transfer_signing_bytes(demo_recipient(), 30, 0)
        .unwrap_or_else(|e| unreachable!("{e}"));
    let signature = sign(&device, &message);
    assert_eq!(
        ledger.apply_transfer(demo_recipient(), 90, 0, signature),
        Err(CoreError::InvalidSignature)
    );
}

#[test]
fn refuses_a_device_key_of_the_wrong_length() {
    assert_eq!(
        DemoLedger::new(vec![0; 12], 100).err(),
        Some(CoreError::InvalidKey)
    );
}
