//! Owner unit: md-skeleton
//! Time newtypes: a UTC `Timestamp` in Unix milliseconds and whole `Minutes` (hours carry minutes, no rounding: WF-12).

/// A moment, in milliseconds since the Unix epoch (UTC). On a device it is a claim, not proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(i64);

/// A span of whole minutes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Minutes(u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TimeError {
    #[error("time arithmetic overflowed")]
    Overflow,
}

impl Timestamp {
    pub const fn from_unix_millis(millis: i64) -> Self {
        Self(millis)
    }

    pub const fn unix_millis(self) -> i64 {
        self.0
    }

    pub fn checked_add(self, span: Minutes) -> Result<Timestamp, TimeError> {
        i64::from(span.0)
            .checked_mul(60_000)
            .and_then(|millis| self.0.checked_add(millis))
            .map(Timestamp)
            .ok_or(TimeError::Overflow)
    }
}

impl Minutes {
    pub const fn new(minutes: u32) -> Self {
        Self(minutes)
    }

    pub const fn get(self) -> u32 {
        self.0
    }

    pub fn checked_add(self, other: Minutes) -> Result<Minutes, TimeError> {
        self.0.checked_add(other.0).map(Minutes).ok_or(TimeError::Overflow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adding_minutes_moves_the_timestamp() {
        let t = Timestamp::from_unix_millis(1_000);
        assert_eq!(t.checked_add(Minutes::new(2)), Ok(Timestamp::from_unix_millis(121_000)));
    }

    #[test]
    fn overflow_is_an_error() {
        assert_eq!(Timestamp::from_unix_millis(i64::MAX).checked_add(Minutes::new(1)), Err(TimeError::Overflow));
        assert_eq!(Minutes::new(u32::MAX).checked_add(Minutes::new(1)), Err(TimeError::Overflow));
    }
}
