use std::collections::BTreeSet;

use super::{quorum, sample};

fn names(count: usize) -> Vec<String> {
    (0..count).map(|index| format!("device-{index}")).collect()
}

#[test]
fn draws_the_requested_number_of_distinct_members() {
    let drawn = sample(names(10), 4).unwrap_or_default();
    let distinct: BTreeSet<_> = drawn.iter().collect();
    assert_eq!(drawn.len(), 4);
    assert_eq!(distinct.len(), 4);
    assert!(drawn.iter().all(|member| names(10).contains(member)));
}

#[test]
fn takes_everyone_when_there_are_fewer_candidates_than_seats() {
    assert_eq!(sample(names(2), 5).unwrap_or_default().len(), 2);
}

#[test]
fn needs_two_thirds_of_the_committee() {
    assert_eq!(quorum(1), 1);
    assert_eq!(quorum(3), 2);
    assert_eq!(quorum(4), 3);
    assert_eq!(quorum(500), 334);
}
