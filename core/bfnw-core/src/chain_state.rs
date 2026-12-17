use thiserror::Error;

use crate::codec::{DecodeError, sha3};
use crate::{Block, BlockHash, Ledger, LedgerError};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChainState {
    ledger: Ledger,
    next_height: u64,
    tip: BlockHash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ChainError {
    #[error("expected block {expected}, got {actual}")]
    UnexpectedHeight { expected: u64, actual: u64 },
    #[error("the block does not follow the current tip")]
    WrongPrevious,
    #[error(transparent)]
    Ledger(#[from] LedgerError),
    #[error(transparent)]
    Decode(#[from] DecodeError),
    #[error("the chain has reached its last height")]
    HeightExhausted,
}

impl ChainState {
    #[must_use]
    pub const fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    #[must_use]
    pub const fn next_height(&self) -> u64 {
        self.next_height
    }

    #[must_use]
    pub const fn tip(&self) -> BlockHash {
        self.tip
    }

    pub fn apply(&mut self, block: &Block) -> Result<BlockHash, ChainError> {
        if block.height != self.next_height {
            return Err(ChainError::UnexpectedHeight {
                expected: self.next_height,
                actual: block.height,
            });
        }
        if block.previous != self.tip {
            return Err(ChainError::WrongPrevious);
        }
        let hash = block.hash()?;
        let mut ledger = self.ledger.clone();
        ledger.apply_block(block)?;
        self.next_height = self
            .next_height
            .checked_add(1)
            .ok_or(ChainError::HeightExhausted)?;
        self.ledger = ledger;
        self.tip = hash;
        Ok(hash)
    }

    #[must_use]
    pub fn state_root(&self) -> [u8; 32] {
        let mut bytes = self.ledger.state_bytes();
        bytes.extend_from_slice(&self.next_height.to_be_bytes());
        bytes.extend_from_slice(self.tip.as_bytes());
        sha3(&bytes)
    }
}

#[cfg(test)]
mod tests;
