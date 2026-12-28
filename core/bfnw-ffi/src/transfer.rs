use bfnw_core::{
    AccountId, Amount, BlockHash, Signature, Transaction, VerifyingKey, attestation_message,
};

use crate::CoreError;

#[uniffi::export]
pub fn account_id(wallet_key: Vec<u8>) -> Result<Vec<u8>, CoreError> {
    let key = VerifyingKey::ml_dsa_65(&wallet_key)?;
    Ok(AccountId::from_key(&key).as_bytes().to_vec())
}

#[uniffi::export]
pub fn transfer_signing_bytes(
    sender_key: Vec<u8>,
    recipient: Vec<u8>,
    units: u64,
    nonce: u64,
) -> Result<Vec<u8>, CoreError> {
    Ok(transfer(&sender_key, &recipient, units, nonce)?.signing_bytes())
}

#[uniffi::export]
pub fn signed_transfer(
    sender_key: Vec<u8>,
    recipient: Vec<u8>,
    units: u64,
    nonce: u64,
    signature: Vec<u8>,
) -> Result<Vec<u8>, CoreError> {
    let signature = Signature::ml_dsa_65(&signature)?;
    let signed = transfer(&sender_key, &recipient, units, nonce)?.into_signed(signature);
    signed.verify()?;
    Ok(signed.to_bytes())
}

#[uniffi::export]
pub fn attestation_bytes(
    height: u64,
    block_hash: Vec<u8>,
    reward_to: Vec<u8>,
) -> Result<Vec<u8>, CoreError> {
    let hash = BlockHash::from_slice(&block_hash).ok_or(CoreError::InvalidBlock)?;
    let account = AccountId::from_slice(&reward_to).ok_or(CoreError::InvalidAccount)?;
    Ok(attestation_message(height, &hash, &account))
}

fn transfer(
    sender_key: &[u8],
    recipient: &[u8],
    units: u64,
    nonce: u64,
) -> Result<Transaction, CoreError> {
    Ok(Transaction {
        sender: VerifyingKey::ml_dsa_65(sender_key)?,
        recipient: AccountId::from_slice(recipient).ok_or(CoreError::InvalidAccount)?,
        amount: Amount::new(units),
        nonce,
    })
}

#[cfg(test)]
mod tests;
