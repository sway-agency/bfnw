use crate::freshness::check;

#[test]
fn accepts_a_fresh_first_follow() {
    assert_eq!(check(1_000_000, 999_000, None), Ok(()));
}

#[test]
fn refuses_a_signature_older_than_five_minutes() {
    assert_eq!(check(1_000_000, 600_000, None), Err("stale_signature"));
}

#[test]
fn refuses_a_signature_from_the_future() {
    assert_eq!(check(1_000_000, 1_400_000, None), Err("stale_signature"));
}

#[test]
fn refuses_to_replay_an_older_signature() {
    assert_eq!(
        check(1_000_000, 999_000, Some(999_000)),
        Err("replayed_signature")
    );
    assert_eq!(check(1_000_000, 999_001, Some(999_000)), Ok(()));
}
