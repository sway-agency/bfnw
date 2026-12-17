use crate::test_support::TestSigner;
use crate::{Signature, SignatureError, VerifyingKey};

#[test]
fn accepts_a_valid_signature() {
    let signer = TestSigner::from_seed(1);
    let signature = signer.sign(b"hello");
    assert_eq!(signer.verifying_key().verify(b"hello", &signature), Ok(()));
}

#[test]
fn rejects_a_signature_of_another_message() {
    let signer = TestSigner::from_seed(1);
    let signature = signer.sign(b"hello");
    assert_eq!(
        signer.verifying_key().verify(b"hullo", &signature),
        Err(SignatureError::Invalid)
    );
}

#[test]
fn rejects_a_signature_from_another_key() {
    let signature = TestSigner::from_seed(1).sign(b"hello");
    let other = TestSigner::from_seed(2).verifying_key();
    assert_eq!(
        other.verify(b"hello", &signature),
        Err(SignatureError::Invalid)
    );
}

#[test]
fn refuses_a_key_of_the_wrong_length() {
    assert_eq!(
        VerifyingKey::ml_dsa_65(&[0; 10]),
        Err(SignatureError::InvalidKeyLength {
            expected: 1952,
            actual: 10
        })
    );
}

#[test]
fn refuses_a_signature_of_the_wrong_length() {
    assert_eq!(
        Signature::ml_dsa_65(&[0; 10]),
        Err(SignatureError::InvalidSignatureLength {
            expected: 3309,
            actual: 10
        })
    );
}
