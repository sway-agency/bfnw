use super::{Amount, AmountError};

#[test]
fn adds_amounts() {
    assert_eq!(
        Amount::new(40).checked_add(Amount::new(2)),
        Ok(Amount::new(42))
    );
}

#[test]
fn refuses_an_addition_that_overflows() {
    assert_eq!(
        Amount::new(u64::MAX).checked_add(Amount::new(1)),
        Err(AmountError::Overflow)
    );
}

#[test]
fn subtracts_amounts() {
    assert_eq!(
        Amount::new(42).checked_sub(Amount::new(2)),
        Ok(Amount::new(40))
    );
}

#[test]
fn refuses_to_go_below_zero() {
    assert_eq!(
        Amount::new(1).checked_sub(Amount::new(2)),
        Err(AmountError::Insufficient)
    );
}
