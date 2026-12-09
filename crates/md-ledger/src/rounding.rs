//! Owner unit: md-ledger-pay
//! The one integer rounding rule of the ledger (G-25): divide, rounding half away from zero. Every pro-rating and every rate times quantity goes through `round_div`.

use md_types::money::Money;

use crate::pay::PayError;

/// `numer / denom` in paisa, rounded half away from zero. The only rounding function of the ledger.
pub fn round_div(numer: i128, denom: i128) -> Result<Money, PayError> {
    if denom == 0 {
        return Err(PayError::ZeroDivisor);
    }
    let negative = (numer < 0) != (denom < 0);
    let (n, d) = (numer.unsigned_abs(), denom.unsigned_abs());
    let (q, r) = (n / d, n % d);
    // r < d, so `d - r` cannot overflow; r >= d - r is r * 2 >= d.
    let q = if r >= d - r { q + 1 } else { q };
    let q = i64::try_from(q).map_err(|_| PayError::Overflow)?;
    Ok(Money::from_minor(if negative { -q } else { q }))
}

/// `amount * num / den`, rounded once by `round_div`.
pub fn ratio(amount: Money, num: i64, den: i64) -> Result<Money, PayError> {
    round_div(i128::from(amount.minor()) * i128::from(num), i128::from(den))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halves_go_away_from_zero() {
        let m = |n, d| round_div(n, d).map(Money::minor);
        assert_eq!(m(5, 2), Ok(3));
        assert_eq!(m(-5, 2), Ok(-3));
        assert_eq!(m(5, -2), Ok(-3));
        assert_eq!(m(7, 3), Ok(2));
        assert_eq!(m(-7, 3), Ok(-2));
        assert_eq!(m(1, 0), Err(PayError::ZeroDivisor));
        assert_eq!(m(i128::MAX, 1), Err(PayError::Overflow));
    }
}
