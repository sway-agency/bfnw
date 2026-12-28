use bfnw_core::{Attestation, Signature};

use crate::chain::Chain;
use crate::round::{AttestationOutcome, AttestationStatus, record_attestation};

impl Chain {
    pub fn attest(
        &mut self,
        height: u64,
        validator_id: &str,
        signature: &Signature,
        now_ms: u64,
    ) -> AttestationOutcome {
        let tip_height = self.state.next_height().checked_sub(1);
        let Some(round) = self.rounds.get_mut(&height) else {
            return AttestationOutcome::rejected("unknown_round");
        };
        let Some(validator) = self.validators.get(validator_id) else {
            return AttestationOutcome::rejected("unknown_validator");
        };
        let attestation = Attestation {
            validator: validator.key.clone(),
            height,
            block: round.hash,
            reward_to: validator.account,
        };
        let status = if validator
            .key
            .verify(&attestation.signing_bytes(), signature)
            .is_err()
        {
            AttestationStatus::Rejected("invalid_signature")
        } else if !round.committee.iter().any(|member| member == validator_id) {
            AttestationStatus::Rejected("not_in_committee")
        } else if round.attesters.contains(validator_id) {
            AttestationStatus::Rejected("duplicate")
        } else {
            let was_final = round.finalized_at_ms.is_some();
            record_attestation(round, validator_id, now_ms);
            if tip_height == Some(height) {
                self.attestations
                    .push(attestation.into_signed(signature.clone()));
            }
            AttestationStatus::Counted {
                finalized_now: !was_final && round.finalized_at_ms.is_some(),
            }
        };
        AttestationOutcome {
            status,
            block_finalized: round.finalized_at_ms.is_some(),
            latency_ms: Some(now_ms.saturating_sub(round.proposed_at_ms)),
        }
    }
}
