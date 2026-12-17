use crate::codec::{DecodeError, Reader, count_bytes, sha3};
use crate::{AccountId, Amount, SignedTransaction};

const BLOCK_DOMAIN: &[u8] = b"bfnw/block/v0";
const VOTE_DOMAIN: &[u8] = b"bfnw/vote/v0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct BlockHash([u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mint {
    pub account: AccountId,
    pub amount: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub height: u64,
    pub previous: BlockHash,
    pub timestamp_ms: u64,
    pub mints: Vec<Mint>,
    pub transactions: Vec<SignedTransaction>,
}

impl BlockHash {
    pub const ZERO: Self = Self([0; 32]);

    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub fn from_slice(bytes: &[u8]) -> Option<Self> {
        bytes.try_into().ok().map(Self)
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl Block {
    pub fn to_bytes(&self) -> Result<Vec<u8>, DecodeError> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(BLOCK_DOMAIN);
        bytes.extend_from_slice(&self.height.to_be_bytes());
        bytes.extend_from_slice(self.previous.as_bytes());
        bytes.extend_from_slice(&self.timestamp_ms.to_be_bytes());
        bytes.extend_from_slice(&count_bytes(self.mints.len())?);
        for mint in &self.mints {
            bytes.extend_from_slice(mint.account.as_bytes());
            bytes.extend_from_slice(&mint.amount.to_be_bytes());
        }
        bytes.extend_from_slice(&count_bytes(self.transactions.len())?);
        for transaction in &self.transactions {
            bytes.extend_from_slice(&transaction.to_bytes());
        }
        Ok(bytes)
    }

    pub fn hash(&self) -> Result<BlockHash, DecodeError> {
        Ok(BlockHash(sha3(&self.to_bytes()?)))
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(bytes);
        reader.expect(BLOCK_DOMAIN)?;
        let height = reader.u64()?;
        let previous = BlockHash(reader.array()?);
        let timestamp_ms = reader.u64()?;
        let mints = (0..reader.u32()?)
            .map(|_| decode_mint(&mut reader))
            .collect::<Result<_, _>>()?;
        let transactions = (0..reader.u32()?)
            .map(|_| SignedTransaction::decode(&mut reader))
            .collect::<Result<_, _>>()?;
        reader.finish()?;
        Ok(Self {
            height,
            previous,
            timestamp_ms,
            mints,
            transactions,
        })
    }
}

#[must_use]
pub fn vote_message(height: u64, hash: &BlockHash) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(VOTE_DOMAIN);
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(hash.as_bytes());
    bytes
}

fn decode_mint(reader: &mut Reader<'_>) -> Result<Mint, DecodeError> {
    Ok(Mint {
        account: AccountId::from_bytes(reader.array()?),
        amount: Amount::new(reader.u64()?),
    })
}

#[cfg(test)]
mod tests;
