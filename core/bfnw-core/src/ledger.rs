use std::collections::BTreeMap;

use thiserror::Error;

use crate::{AccountId, Amount, AmountError, Block, SignatureError, SignedTransaction};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AccountState {
    pub balance: Amount,
    pub next_nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ledger {
    accounts: BTreeMap<AccountId, AccountState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum LedgerError {
    #[error(transparent)]
    Signature(#[from] SignatureError),
    #[error(transparent)]
    Amount(#[from] AmountError),
    #[error("expected nonce {expected}, got {actual}")]
    UnexpectedNonce { expected: u64, actual: u64 },
    #[error("an account cannot pay itself")]
    SelfTransfer,
    #[error("a transfer must move a positive amount")]
    ZeroAmount,
    #[error("the account has used every nonce")]
    NonceExhausted,
}

impl Ledger {
    pub fn with_genesis(allocations: &[(AccountId, Amount)]) -> Result<Self, LedgerError> {
        let mut ledger = Self::default();
        for (account, amount) in allocations {
            ledger.mint(account, *amount)?;
        }
        Ok(ledger)
    }

    pub fn apply_block(&mut self, block: &Block) -> Result<(), LedgerError> {
        for mint in &block.mints {
            self.mint(&mint.account, mint.amount)?;
        }
        for transaction in &block.transactions {
            self.apply(transaction)?;
        }
        Ok(())
    }

    pub fn mint(&mut self, account: &AccountId, amount: Amount) -> Result<(), LedgerError> {
        let mut state = self.account(account);
        state.balance = state.balance.checked_add(amount)?;
        self.accounts.insert(*account, state);
        Ok(())
    }

    #[must_use]
    pub fn state_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for (account, state) in &self.accounts {
            bytes.extend_from_slice(account.as_bytes());
            bytes.extend_from_slice(&state.balance.to_be_bytes());
            bytes.extend_from_slice(&state.next_nonce.to_be_bytes());
        }
        bytes
    }

    #[must_use]
    pub fn account(&self, account: &AccountId) -> AccountState {
        self.accounts.get(account).copied().unwrap_or_default()
    }

    pub fn apply(&mut self, signed: &SignedTransaction) -> Result<(), LedgerError> {
        let transaction = signed.transaction();
        if transaction.amount == Amount::ZERO {
            return Err(LedgerError::ZeroAmount);
        }
        let sender_id = AccountId::from_key(&transaction.sender);
        if sender_id == transaction.recipient {
            return Err(LedgerError::SelfTransfer);
        }
        let sender = self.account(&sender_id);
        if transaction.nonce != sender.next_nonce {
            return Err(LedgerError::UnexpectedNonce {
                expected: sender.next_nonce,
                actual: transaction.nonce,
            });
        }
        signed.verify()?;
        let recipient = self.account(&transaction.recipient);
        let new_sender = AccountState {
            balance: sender.balance.checked_sub(transaction.amount)?,
            next_nonce: sender
                .next_nonce
                .checked_add(1)
                .ok_or(LedgerError::NonceExhausted)?,
        };
        let new_recipient = AccountState {
            balance: recipient.balance.checked_add(transaction.amount)?,
            ..recipient
        };
        self.accounts.insert(sender_id, new_sender);
        self.accounts.insert(transaction.recipient, new_recipient);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
