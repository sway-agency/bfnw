use crate::{CoreError, like_bytes};

#[test]
fn signs_a_like_only_for_a_real_post_id() {
    assert!(like_bytes(vec![1; 32], vec![2; 32], true, 9).is_ok());
    assert_eq!(
        like_bytes(vec![1; 32], vec![2; 5], true, 9).err(),
        Some(CoreError::InvalidPost)
    );
}
