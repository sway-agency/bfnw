use crate::{CoreError, SignatureBatch};

#[test]
fn verifies_every_signature_of_a_batch() {
    let batch = SignatureBatch::generate(3).unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(batch.len(), 3);
    assert_eq!(batch.verify_all(), 3);
}

#[test]
fn refuses_a_batch_too_large() {
    assert_eq!(
        SignatureBatch::generate(10_001).err(),
        Some(CoreError::BatchTooLarge)
    );
}
