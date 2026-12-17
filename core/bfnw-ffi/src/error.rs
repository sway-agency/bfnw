use bfnw_core::{AmountError, LedgerError, SignatureError};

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
    #[error("batch too large")]
    BatchTooLarge,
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
