use std::sync::{Arc, Mutex, MutexGuard};

use bfnw_core::{AccountId, Amount, Ledger, Signature, Transaction, VerifyingKey};

use crate::CoreError;

const DEMO_RECIPIENT: AccountId = AccountId::from_bytes([7; 32]);

#[derive(Debug, uniffi::Object)]
pub struct DemoLedger {
    device_key: VerifyingKey,
    ledger: Mutex<Ledger>,
}

#[uniffi::export]
#[must_use]
pub fn demo_recipient() -> Vec<u8> {
    DEMO_RECIPIENT.as_bytes().to_vec()
}

#[uniffi::export]
impl DemoLedger {
    #[uniffi::constructor]
    pub fn new(device_key: Vec<u8>, initial_units: u64) -> Result<Arc<Self>, CoreError> {
        let device_key = VerifyingKey::ml_dsa_65(&device_key)?;
        let device_account = AccountId::from_key(&device_key);
        let ledger = Ledger::with_genesis(&[(device_account, Amount::new(initial_units))])?;
        Ok(Arc::new(Self {
            device_key,
            ledger: Mutex::new(ledger),
        }))
    }

    #[must_use]
    pub fn device_account(&self) -> Vec<u8> {
        AccountId::from_key(&self.device_key).as_bytes().to_vec()
    }

    pub fn balance(&self, account: Vec<u8>) -> Result<u64, CoreError> {
        let account = AccountId::from_slice(&account).ok_or(CoreError::InvalidAccount)?;
        Ok(self.lock()?.account(&account).balance.units())
    }

    pub fn next_nonce(&self) -> Result<u64, CoreError> {
        let device_account = AccountId::from_key(&self.device_key);
        Ok(self.lock()?.account(&device_account).next_nonce)
    }

    pub fn transfer_signing_bytes(
        &self,
        recipient: Vec<u8>,
        units: u64,
        nonce: u64,
    ) -> Result<Vec<u8>, CoreError> {
        Ok(self.transfer(&recipient, units, nonce)?.signing_bytes())
    }

    pub fn apply_transfer(
        &self,
        recipient: Vec<u8>,
        units: u64,
        nonce: u64,
        signature: Vec<u8>,
    ) -> Result<(), CoreError> {
        let signature = Signature::ml_dsa_65(&signature)?;
        let signed = self
            .transfer(&recipient, units, nonce)?
            .into_signed(signature);
        Ok(self.lock()?.apply(&signed)?)
    }
}

impl DemoLedger {
    fn transfer(&self, recipient: &[u8], units: u64, nonce: u64) -> Result<Transaction, CoreError> {
        Ok(Transaction {
            sender: self.device_key.clone(),
            recipient: AccountId::from_slice(recipient).ok_or(CoreError::InvalidAccount)?,
            amount: Amount::new(units),
            nonce,
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Ledger>, CoreError> {
        self.ledger.lock().map_err(|_| CoreError::Unavailable)
    }
}

#[cfg(test)]
mod tests;
