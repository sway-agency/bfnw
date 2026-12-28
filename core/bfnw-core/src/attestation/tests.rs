use crate::test_support::TestSigner;
use crate::{
    AccountId, Amount, Attestation, AttestationError, BlockHash, SECURITY_REWARD_PER_BLOCK,
    SignedAttestation, security_rewards,
};

fn attest(seed: u8, height: u64, block: BlockHash, reward_to: AccountId) -> SignedAttestation {
    let signer = TestSigner::from_seed(seed);
    let attestation = Attestation {
        validator: signer.verifying_key(),
        height,
        block,
        reward_to,
    };
    let signature = signer.sign(&attestation.signing_bytes());
    attestation.into_signed(signature)
}

#[test]
fn reads_back_an_attestation_from_its_bytes() {
    let signed = attest(
        1,
        4,
        BlockHash::from_bytes([3; 32]),
        AccountId::from_bytes([7; 32]),
    );
    assert_eq!(
        SignedAttestation::from_bytes(&signed.to_bytes()),
        Ok(signed)
    );
}

#[test]
fn accepts_its_own_signature() {
    let signed = attest(
        1,
        4,
        BlockHash::from_bytes([3; 32]),
        AccountId::from_bytes([7; 32]),
    );
    assert_eq!(signed.verify(), Ok(()));
}

#[test]
fn refuses_a_redirected_reward() {
    let signed = attest(
        1,
        4,
        BlockHash::from_bytes([3; 32]),
        AccountId::from_bytes([7; 32]),
    );
    let mut attestation = signed.attestation().clone();
    attestation.reward_to = AccountId::from_bytes([8; 32]);
    let forged = attestation.into_signed(signed.signature().clone());
    assert!(forged.verify().is_err());
}

#[test]
fn splits_the_block_budget_between_attesters() {
    let block = BlockHash::from_bytes([3; 32]);
    let first = AccountId::from_bytes([1; 32]);
    let second = AccountId::from_bytes([2; 32]);
    let attestations = [attest(1, 4, block, first), attest(2, 4, block, second)];
    let rewards = security_rewards(&attestations);
    let half = Amount::new(SECURITY_REWARD_PER_BLOCK.units() / 2);
    assert_eq!(rewards.len(), 2);
    assert_eq!((rewards[0].account, rewards[0].amount), (first, half));
    assert_eq!((rewards[1].account, rewards[1].amount), (second, half));
}

#[test]
fn creates_no_more_than_the_budget() {
    let block = BlockHash::from_bytes([3; 32]);
    let attestations: Vec<_> = (1..=7)
        .map(|seed| attest(seed, 4, block, AccountId::from_bytes([seed; 32])))
        .collect();
    let total: u64 = security_rewards(&attestations)
        .iter()
        .map(|mint| mint.amount.units())
        .sum();
    assert!(total <= SECURITY_REWARD_PER_BLOCK.units());
    assert_eq!(total, SECURITY_REWARD_PER_BLOCK.units() / 7 * 7);
}

#[test]
fn creates_nothing_without_attesters() {
    assert_eq!(security_rewards(&[]), Vec::new());
}

#[test]
fn checks_that_each_attestation_targets_the_previous_block() {
    let tip = BlockHash::from_bytes([3; 32]);
    let other = BlockHash::from_bytes([4; 32]);
    let account = AccountId::from_bytes([1; 32]);
    assert_eq!(
        SignedAttestation::check_all(&[attest(1, 4, tip, account)], 4, tip),
        Ok(())
    );
    assert_eq!(
        SignedAttestation::check_all(&[attest(1, 4, other, account)], 4, tip),
        Err(AttestationError::WrongBlock)
    );
    assert_eq!(
        SignedAttestation::check_all(&[attest(1, 3, tip, account)], 4, tip),
        Err(AttestationError::WrongBlock)
    );
}

#[test]
fn refuses_two_attestations_from_one_validator() {
    let tip = BlockHash::from_bytes([3; 32]);
    let twice = [
        attest(1, 4, tip, AccountId::from_bytes([1; 32])),
        attest(1, 4, tip, AccountId::from_bytes([2; 32])),
    ];
    assert_eq!(
        SignedAttestation::check_all(&twice, 4, tip),
        Err(AttestationError::Duplicate)
    );
}
