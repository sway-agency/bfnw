mod bench;
mod error;
mod follow;
mod profile;
mod publish;
mod replica;
mod seal;
mod transfer;

pub use bench::SignatureBatch;
pub use error::CoreError;
pub use follow::{follow_bytes, follow_decision_bytes, like_bytes};
pub use profile::{
    FaceDraft, ProfileDraft, ProfileIssue, SealedProfile, open_profile, profile_bytes,
    profile_issue, seal_profile, verified_seal_key,
};
pub use publish::{
    ChainPost, DraftBody, PostDraft, PublishedPost, hash_content, post_signing_bytes, signed_post,
};
pub use replica::{AppliedBlock, Credit, Replica, Transfer};
pub use seal::{
    SealKeys, SealUse, SealedPost, open_media, open_post, reseal, seal_keys, seal_media, seal_post,
    unwrap_circle_key, wrap_circle_key,
};
pub use transfer::{account_id, attestation_bytes, signed_transfer, transfer_signing_bytes};

uniffi::setup_scaffolding!();
