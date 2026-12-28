use std::collections::BTreeSet;

use bfnw_core::BlockHash;

#[derive(Debug)]
pub struct Round {
    pub hash: BlockHash,
    pub committee: Vec<String>,
    pub quorum: usize,
    pub attesters: BTreeSet<String>,
    pub proposed_at_ms: u64,
    pub finalized_at_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttestationStatus {
    Counted { finalized_now: bool },
    Rejected(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttestationOutcome {
    pub status: AttestationStatus,
    pub block_finalized: bool,
    pub latency_ms: Option<u64>,
}

impl AttestationOutcome {
    pub(crate) const fn rejected(reason: &'static str) -> Self {
        Self {
            status: AttestationStatus::Rejected(reason),
            block_finalized: false,
            latency_ms: None,
        }
    }

    pub const fn label(&self) -> &'static str {
        match self.status {
            AttestationStatus::Counted { .. } => "counted",
            AttestationStatus::Rejected(reason) => reason,
        }
    }

    pub const fn finalized_now(&self) -> bool {
        matches!(
            self.status,
            AttestationStatus::Counted {
                finalized_now: true
            }
        )
    }

    pub const fn counted(&self) -> bool {
        matches!(self.status, AttestationStatus::Counted { .. })
    }
}

pub(crate) fn record_attestation(round: &mut Round, validator: &str, now_ms: u64) {
    round.attesters.insert(validator.to_owned());
    if round.finalized_at_ms.is_none() && round.attesters.len() >= round.quorum {
        round.finalized_at_ms = Some(now_ms);
    }
}
