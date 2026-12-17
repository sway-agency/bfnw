use std::collections::BTreeSet;

use bfnw_core::BlockHash;

#[derive(Debug)]
pub struct Round {
    pub hash: BlockHash,
    pub committee: Vec<String>,
    pub quorum: usize,
    pub votes: BTreeSet<String>,
    pub proposed_at_ms: u64,
    pub finalized_at_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoteStatus {
    Counted { finalized_now: bool },
    Rejected(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoteOutcome {
    pub status: VoteStatus,
    pub block_finalized: bool,
    pub latency_ms: Option<u64>,
}

impl VoteOutcome {
    pub(crate) const fn rejected(reason: &'static str) -> Self {
        Self {
            status: VoteStatus::Rejected(reason),
            block_finalized: false,
            latency_ms: None,
        }
    }

    pub const fn label(&self) -> &'static str {
        match self.status {
            VoteStatus::Counted { .. } => "counted",
            VoteStatus::Rejected(reason) => reason,
        }
    }

    pub const fn finalized_now(&self) -> bool {
        matches!(
            self.status,
            VoteStatus::Counted {
                finalized_now: true
            }
        )
    }

    pub const fn counted(&self) -> bool {
        matches!(self.status, VoteStatus::Counted { .. })
    }
}

pub(crate) fn record_vote(round: &mut Round, validator: &str, now_ms: u64) {
    round.votes.insert(validator.to_owned());
    if round.finalized_at_ms.is_none() && round.votes.len() >= round.quorum {
        round.finalized_at_ms = Some(now_ms);
    }
}
