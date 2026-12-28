use crate::{AccountId, PostId, follow_message, like_message};

#[test]
fn signs_a_different_message_to_follow_and_to_unfollow() {
    let me = AccountId::from_bytes([1; 32]);
    let them = AccountId::from_bytes([2; 32]);
    assert_ne!(
        follow_message(&me, &them, true, 5),
        follow_message(&me, &them, false, 5)
    );
}

#[test]
fn binds_the_message_to_both_accounts_and_the_time() {
    let me = AccountId::from_bytes([1; 32]);
    let them = AccountId::from_bytes([2; 32]);
    assert_ne!(
        follow_message(&me, &them, true, 5),
        follow_message(&them, &me, true, 5)
    );
    assert_ne!(
        follow_message(&me, &them, true, 5),
        follow_message(&me, &them, true, 6)
    );
}

#[test]
fn separates_a_follow_from_a_decision_on_the_same_pair() {
    let me = AccountId::from_bytes([1; 32]);
    let them = AccountId::from_bytes([2; 32]);
    assert_ne!(
        follow_message(&me, &them, true, 5),
        crate::follow_decision_message(&me, &them, true, 5)
    );
}

#[test]
fn binds_a_like_to_the_account_the_post_the_choice_and_the_time() {
    let me = AccountId::from_bytes([1; 32]);
    let them = AccountId::from_bytes([2; 32]);
    let post = PostId::from_slice(&[3; 32]).unwrap_or_else(|| unreachable!());
    let other = PostId::from_slice(&[4; 32]).unwrap_or_else(|| unreachable!());
    let like = like_message(&me, &post, true, 5);
    assert_ne!(like, like_message(&me, &post, false, 5));
    assert_ne!(like, like_message(&them, &post, true, 5));
    assert_ne!(like, like_message(&me, &other, true, 5));
    assert_ne!(like, like_message(&me, &post, true, 6));
}
