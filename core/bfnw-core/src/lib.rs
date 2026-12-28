#![forbid(unsafe_code)]

mod account;
mod amount;
mod attestation;
mod block;
mod chain_state;
mod codec;
mod ledger;
mod post;
mod profile;
mod seal;
mod signature;
mod social;
mod transaction;

#[cfg(test)]
mod test_support;

pub use account::{ACCOUNT_ID_LEN, AccountId};
pub use amount::{Amount, AmountError};
pub use attestation::{
    Attestation, AttestationError, SECURITY_REWARD_PER_BLOCK, SignedAttestation,
    attestation_message, security_rewards,
};
pub use block::{Block, BlockHash, Mint};
pub use chain_state::{ChainError, ChainState, HEARTBEAT_MS};
pub use codec::DecodeError;
pub use ledger::{AccountState, Ledger, LedgerError};
pub use post::{
    CAPTION_MAX_CHARS, COMMENT_MAX_CHARS, Envelope, Post, PostBody, PostError, PostId, PostOrigin,
    SEALED_HINTS_MAX, SWEET_MAX_CHARS, SealedKind, SignedPost, content_hash,
};
pub use profile::{
    BIO_MAX_CHARS, NAME_MAX_CHARS, ProfileCard, ProfileDetails, ProfileError, ProfileFace,
    SealedDetails, USERNAME_MAX_CHARS, USERNAME_MIN_CHARS, profile_message,
};
pub use seal::{
    CIRCLE_KEY_LEN, CircleKey, SEAL_PRIVATE_KEY_LEN, SEAL_PUBLIC_KEY_LEN, SealError, SealKeyPair,
    SealPurpose, open, seal, seal_context, unwrap_circle, wrap_circle,
};
pub use signature::{Signature, SignatureError, SignatureScheme, VerifyingKey};
pub use social::{follow_decision_message, follow_message, like_message};
pub use transaction::{SignedTransaction, Transaction};
