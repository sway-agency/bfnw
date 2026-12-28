use thiserror::Error;

use crate::codec::{DecodeError, sha3};
use crate::{
    AttestationError, Block, BlockHash, Ledger, LedgerError, PostError, SignatureError,
    SignedAttestation, security_rewards,
};

pub const HEARTBEAT_MS: u64 = 8 * 60 * 1000;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChainState {
    ledger: Ledger,
    next_height: u64,
    tip: BlockHash,
    tip_ms: u64,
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
    #[error("a post carries an invalid signature: {0}")]
    Post(SignatureError),
    #[error(transparent)]
    PostContent(#[from] PostError),
    #[error(transparent)]
    Attestation(#[from] AttestationError),
    #[error("the first block cannot carry attestations")]
    GenesisAttestation,
    #[error("the chain has reached its last height")]
    HeightExhausted,
    #[error("a block without content waits for the eight minute heartbeat")]
    EmptyTooSoon,
    #[error("a block cannot be dated before its parent")]
    TimeWentBack,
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

    #[must_use]
    pub const fn block_due(&self, has_content: bool, now_ms: u64) -> bool {
        self.next_height == 0 || has_content || now_ms >= self.tip_ms.saturating_add(HEARTBEAT_MS)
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
        self.check_time(block)?;
        let hash = block.hash()?;
        for post in &block.posts {
            post.verify().map_err(ChainError::Post)?;
            post.post().check()?;
        }
        self.check_attestations(block)?;
        let mut ledger = self.ledger.clone();
        ledger.apply_block(block)?;
        for reward in security_rewards(&block.attestations) {
            ledger.mint(&reward.account, reward.amount)?;
        }
        self.next_height = self
            .next_height
            .checked_add(1)
            .ok_or(ChainError::HeightExhausted)?;
        self.ledger = ledger;
        self.tip = hash;
        self.tip_ms = block.timestamp_ms;
        Ok(hash)
    }

    fn check_time(&self, block: &Block) -> Result<(), ChainError> {
        if self.next_height == 0 {
            return Ok(());
        }
        if block.timestamp_ms < self.tip_ms {
            return Err(ChainError::TimeWentBack);
        }
        if !self.block_due(block.has_content(), block.timestamp_ms) {
            return Err(ChainError::EmptyTooSoon);
        }
        Ok(())
    }

    fn check_attestations(&self, block: &Block) -> Result<(), ChainError> {
        match block.height.checked_sub(1) {
            Some(previous) => {
                SignedAttestation::check_all(&block.attestations, previous, self.tip)?;
                Ok(())
            }
            None if block.attestations.is_empty() => Ok(()),
            None => Err(ChainError::GenesisAttestation),
        }
    }

    #[must_use]
    pub fn state_root(&self) -> [u8; 32] {
        let mut bytes = self.ledger.state_bytes();
        bytes.extend_from_slice(&self.next_height.to_be_bytes());
        bytes.extend_from_slice(self.tip.as_bytes());
        bytes.extend_from_slice(&self.tip_ms.to_be_bytes());
        sha3(&bytes)
    }
}

#[cfg(test)]
mod tests;
