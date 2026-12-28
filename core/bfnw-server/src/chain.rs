use std::collections::{BTreeMap, BTreeSet};
use std::mem::take;
use std::time::Instant;

use bfnw_core::{
    AccountId, Amount, Attestation, Block, BlockHash, ChainState, Ledger, LedgerError, Mint,
    PostId, Signature, SignatureError, SignedAttestation, SignedPost, SignedTransaction,
    VerifyingKey,
};

use crate::clock::micros_since;
use crate::committee;
use crate::error::ServerError;
use crate::round::{Round, record_attestation};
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

#[derive(Debug, Clone)]
pub struct Validator {
    pub key: VerifyingKey,
    pub account: AccountId,
}

#[derive(Debug)]
pub struct Chain {
    state: ChainState,
    pending: Ledger,
    mempool: Vec<SignedTransaction>,
    posts: Vec<SignedPost>,
    pending_posts: BTreeSet<PostId>,
    mints: Vec<Mint>,
    validators: BTreeMap<String, Validator>,
    attestations: Vec<SignedAttestation>,
    rounds: BTreeMap<u64, Round>,
    signer: ServerSigner,
}

impl Chain {
    pub fn new(state: ChainState, signer: ServerSigner) -> Self {
        Self {
            pending: state.ledger().clone(),
            state,
            mempool: Vec::new(),
            posts: Vec::new(),
            pending_posts: BTreeSet::new(),
            mints: Vec::new(),
            validators: BTreeMap::new(),
            attestations: Vec::new(),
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

    pub fn post_pool_len(&self) -> usize {
        self.posts.len()
    }

    pub fn publish(&mut self, post: SignedPost) -> Result<bool, SignatureError> {
        post.verify()?;
        if !self.pending_posts.insert(post.id()) {
            return Ok(false);
        }
        self.posts.push(post);
        Ok(true)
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

    pub fn add_validator(&mut self, id: String, validator: Validator) -> bool {
        self.validators.insert(id, validator).is_none()
    }

    pub fn block_due(&self, now_ms: u64) -> bool {
        let has_content =
            !(self.mints.is_empty() && self.mempool.is_empty() && self.posts.is_empty());
        self.state.block_due(has_content, now_ms)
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
            posts: take(&mut self.posts),
            attestations: take(&mut self.attestations),
        };
        self.pending_posts.clear();
        let applied = self.state.apply(&block);
        self.pending = self.state.ledger().clone();
        let hash = applied?;
        let mut candidates: Vec<String> = self.validators.keys().cloned().collect();
        candidates.push(SERVER_ID.to_owned());
        let committee = committee::sample(candidates, size)?;
        let quorum = committee::quorum(committee.len());
        let start = Instant::now();
        let server_attestation = self.server_attestation(block.height, hash)?;
        let server_sign_us = micros_since(start);
        let mut round = Round {
            hash,
            committee: committee.clone(),
            quorum,
            attesters: BTreeSet::new(),
            proposed_at_ms: now_ms,
            finalized_at_ms: None,
        };
        if committee.iter().any(|member| member == SERVER_ID) {
            record_attestation(&mut round, SERVER_ID, now_ms);
            self.attestations.push(server_attestation);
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

    fn server_attestation(
        &self,
        height: u64,
        block: BlockHash,
    ) -> Result<SignedAttestation, ServerError> {
        let validator =
            VerifyingKey::ml_dsa_65(self.signer.public_key()).map_err(|_| ServerError::Signing)?;
        let attestation = Attestation {
            reward_to: AccountId::from_key(&validator),
            validator,
            height,
            block,
        };
        let signature = self.signer.sign(&attestation.signing_bytes())?;
        let signature = Signature::ml_dsa_65(&signature).map_err(|_| ServerError::Signing)?;
        Ok(attestation.into_signed(signature))
    }

    fn prune(&mut self, height: u64) {
        let oldest = height.saturating_sub(KEPT_ROUNDS);
        self.rounds = self.rounds.split_off(&oldest);
    }
}

mod attest;

#[cfg(test)]
mod tests;
