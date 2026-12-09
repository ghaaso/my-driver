//! Owner unit: md-skeleton
//! `Money`: integer PKR minor units with checked arithmetic, never a float (ARCH section 8 item 8).

/// An amount in PKR minor units (paisa). Negative amounts are allowed (deductions, owed-back figures).
/// There are no operator impls: every operation is checked and returns a `Result`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MoneyError {
    #[error("money arithmetic overflowed")]
    Overflow,
}

impl Money {
    pub const ZERO: Money = Money(0);

    pub const fn from_minor(minor: i64) -> Self {
        Self(minor)
    }

    pub const fn minor(self) -> i64 {
        self.0
    }

    pub fn checked_add(self, other: Money) -> Result<Money, MoneyError> {
        self.0.checked_add(other.0).map(Money).ok_or(MoneyError::Overflow)
    }

    pub fn checked_sub(self, other: Money) -> Result<Money, MoneyError> {
        self.0.checked_sub(other.0).map(Money).ok_or(MoneyError::Overflow)
    }

    /// Multiplies by a whole count (days, litres in whole units, instalments).
    pub fn checked_mul(self, factor: i64) -> Result<Money, MoneyError> {
        self.0.checked_mul(factor).map(Money).ok_or(MoneyError::Overflow)
    }

    pub fn checked_neg(self) -> Result<Money, MoneyError> {
        self.0.checked_neg().map(Money).ok_or(MoneyError::Overflow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_is_exact() {
        let a = Money::from_minor(10_050);
        let b = Money::from_minor(-50);
        assert_eq!(a.checked_add(b), Ok(Money::from_minor(10_000)));
        assert_eq!(a.checked_sub(b), Ok(Money::from_minor(10_100)));
        assert_eq!(b.checked_mul(3), Ok(Money::from_minor(-150)));
        assert_eq!(b.checked_neg(), Ok(Money::from_minor(50)));
    }

    #[test]
    fn overflow_is_an_error_not_a_wrap() {
        let max = Money::from_minor(i64::MAX);
        let min = Money::from_minor(i64::MIN);
        assert_eq!(max.checked_add(Money::from_minor(1)), Err(MoneyError::Overflow));
        assert_eq!(min.checked_sub(Money::from_minor(1)), Err(MoneyError::Overflow));
        assert_eq!(max.checked_mul(2), Err(MoneyError::Overflow));
        assert_eq!(min.checked_neg(), Err(MoneyError::Overflow));
    }
}
