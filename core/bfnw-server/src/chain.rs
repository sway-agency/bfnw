use std::collections::{BTreeMap, BTreeSet};
use std::mem::take;
use std::time::Instant;

use bfnw_core::{
    AccountId, Amount, Block, BlockHash, ChainState, Ledger, LedgerError, Mint, Signature,
    SignedTransaction, VerifyingKey, vote_message,
};

use crate::clock::micros_since;
use crate::committee;
use crate::error::ServerError;
use crate::round::{Round, VoteOutcome, VoteStatus, record_vote};
use crate::server_key::ServerSigner;

pub const SERVER_ID: &str = "server";
const KEPT_ROUNDS: u64 = 5_000;

#[derive(Debug)]
pub struct Produced {
    pub block: Block,
    pub bytes: Vec<u8>,
    pub hash: BlockHash,
    pub committee: Vec<String>,
    pub quorum: usize,
    pub state_root: [u8; 32],
    pub server_sign_us: u64,
    pub finalized: bool,
}

#[derive(Debug)]
pub struct Chain {
    state: ChainState,
    pending: Ledger,
    mempool: Vec<SignedTransaction>,
    mints: Vec<Mint>,
    validators: BTreeMap<String, VerifyingKey>,
    rounds: BTreeMap<u64, Round>,
    signer: ServerSigner,
}

impl Chain {
    pub fn new(state: ChainState, signer: ServerSigner) -> Self {
        Self {
            pending: state.ledger().clone(),
            state,
            mempool: Vec::new(),
            mints: Vec::new(),
            validators: BTreeMap::new(),
            rounds: BTreeMap::new(),
            signer,
        }
    }

    pub const fn state(&self) -> &ChainState {
        &self.state
    }

    pub fn server_key(&self) -> &[u8] {
        self.signer.public_key()
    }

    pub fn mempool_len(&self) -> usize {
        self.mempool.len()
    }

    pub fn validator_count(&self) -> usize {
        self.validators.len()
    }

    pub fn unfinalized_rounds(&self) -> usize {
        self.rounds
            .values()
            .filter(|round| round.finalized_at_ms.is_none())
            .count()
    }

    pub fn add_validator(&mut self, id: String, key: VerifyingKey) -> bool {
        self.validators.insert(id, key).is_none()
    }

    pub fn queue_mint(&mut self, account: AccountId, amount: Amount) {
        self.mints.push(Mint { account, amount });
    }

    pub fn submit(&mut self, transaction: SignedTransaction) -> Result<(), LedgerError> {
        self.pending.apply(&transaction)?;
        self.mempool.push(transaction);
        Ok(())
    }

    pub fn produce(&mut self, now_ms: u64, size: usize) -> Result<Produced, ServerError> {
        let block = Block {
            height: self.state.next_height(),
            previous: self.state.tip(),
            timestamp_ms: now_ms,
            mints: take(&mut self.mints),
            transactions: take(&mut self.mempool),
        };
        let applied = self.state.apply(&block);
        self.pending = self.state.ledger().clone();
        let hash = applied?;
        let mut candidates: Vec<String> = self.validators.keys().cloned().collect();
        candidates.push(SERVER_ID.to_owned());
        let committee = committee::sample(candidates, size)?;
        let quorum = committee::quorum(committee.len());
        let start = Instant::now();
        self.signer.sign(&vote_message(block.height, &hash))?;
        let server_sign_us = micros_since(start);
        let mut round = Round {
            hash,
            committee: committee.clone(),
            quorum,
            votes: BTreeSet::new(),
            proposed_at_ms: now_ms,
            finalized_at_ms: None,
        };
        if committee.iter().any(|member| member == SERVER_ID) {
            record_vote(&mut round, SERVER_ID, now_ms);
        }
        let finalized = round.finalized_at_ms.is_some();
        self.rounds.insert(block.height, round);
        self.prune(block.height);
        Ok(Produced {
            bytes: block.to_bytes()?,
            block,
            hash,
            committee,
            quorum,
            state_root: self.state.state_root(),
            server_sign_us,
            finalized,
        })
    }

    pub fn vote(
        &mut self,
        height: u64,
        validator: &str,
        signature: &Signature,
        now_ms: u64,
    ) -> VoteOutcome {
        let Some(round) = self.rounds.get_mut(&height) else {
            return VoteOutcome::rejected("unknown_round");
        };
        let Some(key) = self.validators.get(validator) else {
            return VoteOutcome::rejected("unknown_validator");
        };
        let status = if key
            .verify(&vote_message(height, &round.hash), signature)
            .is_err()
        {
            VoteStatus::Rejected("invalid_signature")
        } else if !round.committee.iter().any(|member| member == validator) {
            VoteStatus::Rejected("not_in_committee")
        } else if round.votes.contains(validator) {
            VoteStatus::Rejected("duplicate")
        } else {
            let was_final = round.finalized_at_ms.is_some();
            record_vote(round, validator, now_ms);
            VoteStatus::Counted {
                finalized_now: !was_final && round.finalized_at_ms.is_some(),
            }
        };
        VoteOutcome {
            status,
            block_finalized: round.finalized_at_ms.is_some(),
            latency_ms: Some(now_ms.saturating_sub(round.proposed_at_ms)),
        }
    }

    fn prune(&mut self, height: u64) {
        let oldest = height.saturating_sub(KEPT_ROUNDS);
        self.rounds = self.rounds.split_off(&oldest);
    }
}

#[cfg(test)]
mod tests;
