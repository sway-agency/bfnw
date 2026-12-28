use std::sync::{Arc, Mutex, MutexGuard};

use bfnw_core::{AccountId, Block, ChainState, Mint, SignedTransaction, security_rewards};

use crate::{ChainPost, CoreError};

#[derive(Debug, uniffi::Record)]
pub struct AppliedBlock {
    pub height: u64,
    pub hash: Vec<u8>,
    pub timestamp_ms: u64,
    pub transactions: u32,
    pub mints: u32,
    pub size_bytes: u32,
    pub state_root: Vec<u8>,
    pub credits: Vec<Credit>,
    pub rewards: Vec<Credit>,
    pub attestations: u32,
    pub transfers: Vec<Transfer>,
    pub posts: Vec<ChainPost>,
}

#[derive(Debug, uniffi::Record)]
pub struct Credit {
    pub account: Vec<u8>,
    pub units: u64,
}

#[derive(Debug, uniffi::Record)]
pub struct Transfer {
    pub hash: Vec<u8>,
    pub sender: Vec<u8>,
    pub recipient: Vec<u8>,
    pub units: u64,
    pub nonce: u64,
}

impl From<&Mint> for Credit {
    fn from(mint: &Mint) -> Self {
        Self {
            account: mint.account.as_bytes().to_vec(),
            units: mint.amount.units(),
        }
    }
}

impl From<&SignedTransaction> for Transfer {
    fn from(signed: &SignedTransaction) -> Self {
        let transaction = signed.transaction();
        Self {
            hash: signed.hash().to_vec(),
            sender: AccountId::from_key(&transaction.sender).as_bytes().to_vec(),
            recipient: transaction.recipient.as_bytes().to_vec(),
            units: transaction.amount.units(),
            nonce: transaction.nonce,
        }
    }
}

#[derive(Debug, Default, uniffi::Object)]
pub struct Replica {
    chain: Mutex<ChainState>,
}

#[uniffi::export]
impl Replica {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn apply_block(&self, bytes: Vec<u8>) -> Result<AppliedBlock, CoreError> {
        let block = Block::from_bytes(&bytes)?;
        let mut chain = self.lock()?;
        let hash = chain.apply(&block)?;
        Ok(AppliedBlock {
            height: block.height,
            hash: hash.as_bytes().to_vec(),
            timestamp_ms: block.timestamp_ms,
            transactions: count(block.transactions.len()),
            mints: count(block.mints.len()),
            size_bytes: count(bytes.len()),
            state_root: chain.state_root().to_vec(),
            credits: block.mints.iter().map(Credit::from).collect(),
            rewards: security_rewards(&block.attestations)
                .iter()
                .map(Credit::from)
                .collect(),
            attestations: count(block.attestations.len()),
            transfers: block.transactions.iter().map(Transfer::from).collect(),
            posts: block.posts.iter().map(ChainPost::from).collect(),
        })
    }

    pub fn next_height(&self) -> Result<u64, CoreError> {
        Ok(self.lock()?.next_height())
    }

    pub fn balance(&self, account: Vec<u8>) -> Result<u64, CoreError> {
        let account = AccountId::from_slice(&account).ok_or(CoreError::InvalidAccount)?;
        Ok(self.lock()?.ledger().account(&account).balance.units())
    }

    pub fn next_nonce(&self, account: Vec<u8>) -> Result<u64, CoreError> {
        let account = AccountId::from_slice(&account).ok_or(CoreError::InvalidAccount)?;
        Ok(self.lock()?.ledger().account(&account).next_nonce)
    }

    pub fn state_root(&self) -> Result<Vec<u8>, CoreError> {
        Ok(self.lock()?.state_root().to_vec())
    }
}

impl Replica {
    fn lock(&self) -> Result<MutexGuard<'_, ChainState>, CoreError> {
        self.chain.lock().map_err(|_| CoreError::Unavailable)
    }
}

fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests;
