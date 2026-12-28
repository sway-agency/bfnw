use bfnw_core::{AmountError, ChainError, DecodeError, LedgerError, SignatureError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error, uniffi::Error)]
pub enum CoreError {
    #[error("invalid key")]
    InvalidKey,
    #[error("invalid account")]
    InvalidAccount,
    #[error("invalid signature")]
    InvalidSignature,
    #[error("insufficient balance")]
    InsufficientBalance,
    #[error("amount overflow")]
    Overflow,
    #[error("unexpected nonce")]
    UnexpectedNonce,
    #[error("self transfer")]
    SelfTransfer,
    #[error("zero amount")]
    ZeroAmount,
    #[error("invalid block")]
    InvalidBlock,
    #[error("the post is malformed")]
    InvalidPost,
    #[error("the profile is malformed")]
    InvalidProfile,
    #[error("unexpected block height")]
    UnexpectedHeight,
    #[error("the block does not follow the local tip")]
    WrongPrevious,
    #[error("batch too large")]
    BatchTooLarge,
    #[error("this content cannot be opened with this key")]
    Unreadable,
    #[error("this content is too large to seal")]
    TooLarge,
    #[error("core unavailable")]
    Unavailable,
}

impl From<SignatureError> for CoreError {
    fn from(error: SignatureError) -> Self {
        match error {
            SignatureError::InvalidKeyLength { .. } => Self::InvalidKey,
            SignatureError::InvalidSignatureLength { .. } | SignatureError::Invalid => {
                Self::InvalidSignature
            }
        }
    }
}

impl From<AmountError> for CoreError {
    fn from(error: AmountError) -> Self {
        match error {
            AmountError::Overflow => Self::Overflow,
            AmountError::Insufficient => Self::InsufficientBalance,
        }
    }
}

impl From<LedgerError> for CoreError {
    fn from(error: LedgerError) -> Self {
        match error {
            LedgerError::Signature(error) => error.into(),
            LedgerError::Amount(error) => error.into(),
            LedgerError::UnexpectedNonce { .. } | LedgerError::NonceExhausted => {
                Self::UnexpectedNonce
            }
            LedgerError::SelfTransfer => Self::SelfTransfer,
            LedgerError::ZeroAmount => Self::ZeroAmount,
        }
    }
}

impl From<DecodeError> for CoreError {
    fn from(error: DecodeError) -> Self {
        match error {
            DecodeError::Signature(error) => error.into(),
            _ => Self::InvalidBlock,
        }
    }
}

impl From<ChainError> for CoreError {
    fn from(error: ChainError) -> Self {
        match error {
            ChainError::UnexpectedHeight { .. } | ChainError::HeightExhausted => {
                Self::UnexpectedHeight
            }
            ChainError::WrongPrevious => Self::WrongPrevious,
            ChainError::Ledger(error) => error.into(),
            ChainError::Decode(error) => error.into(),
            ChainError::Post(_) => Self::InvalidSignature,
            ChainError::PostContent(_) => Self::InvalidPost,
            ChainError::Attestation(_)
            | ChainError::GenesisAttestation
            | ChainError::EmptyTooSoon
            | ChainError::TimeWentBack => Self::InvalidBlock,
        }
    }
}
