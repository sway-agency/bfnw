use libcrux_ml_dsa::ml_dsa_65;

use crate::{CoreError, account_id, attestation_bytes, signed_transfer, transfer_signing_bytes};

fn wallet() -> ml_dsa_65::MLDSA65KeyPair {
    ml_dsa_65::generate_key_pair([3; 32])
}

fn sign(keys: &ml_dsa_65::MLDSA65KeyPair, message: &[u8]) -> Vec<u8> {
    ml_dsa_65::sign(&keys.signing_key, message, &[], [0; 32])
        .unwrap_or_else(|e| unreachable!("{e:?}"))
        .as_slice()
        .to_vec()
}

#[test]
fn builds_a_transfer_that_carries_its_signature() {
    let keys = wallet();
    let key = keys.verification_key.as_slice().to_vec();
    let message = transfer_signing_bytes(key.clone(), vec![9; 32], 30, 0)
        .unwrap_or_else(|e| unreachable!("{e}"));
    let signed = signed_transfer(key, vec![9; 32], 30, 0, sign(&keys, &message));
    assert!(signed.is_ok_and(|bytes| bytes.len() > message.len()));
}

#[test]
fn refuses_to_build_a_transfer_with_a_wrong_signature() {
    let keys = wallet();
    let key = keys.verification_key.as_slice().to_vec();
    let signature = sign(&keys, b"something else");
    assert_eq!(
        signed_transfer(key, vec![9; 32], 30, 0, signature),
        Err(CoreError::InvalidSignature)
    );
}

#[test]
fn derives_a_32_byte_account_from_a_wallet_key() {
    let key = wallet().verification_key.as_slice().to_vec();
    assert_eq!(account_id(key).map(|account| account.len()), Ok(32));
}

#[test]
fn refuses_to_attest_a_malformed_block_hash() {
    assert_eq!(
        attestation_bytes(1, vec![0; 3], vec![0; 32]),
        Err(CoreError::InvalidBlock)
    );
}

#[test]
fn refuses_to_attest_for_a_malformed_reward_account() {
    assert_eq!(
        attestation_bytes(1, vec![0; 32], vec![0; 3]),
        Err(CoreError::InvalidAccount)
    );
}
