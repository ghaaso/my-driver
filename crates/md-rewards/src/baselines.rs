//! Owner unit: md-rewards
//! Own-past baseline (RWD-02): the mean of the best 8 of the last 20 weekly scores.

use crate::progress::Score;

pub const WINDOW_WEEKS: usize = 20;
pub const BEST_WEEKS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Baseline {
    value: Score,
    provisional: bool,
}

impl Baseline {
    /// `weekly` is oldest first. Fewer than 20 weeks gives a provisional baseline; no weeks gives none.
    pub fn from_weeks(weekly: &[Score]) -> Option<Baseline> {
        if weekly.is_empty() {
            return None;
        }
        let recent = &weekly[weekly.len().saturating_sub(WINDOW_WEEKS)..];
        let mut sorted: Vec<u32> = recent.iter().map(|s| s.basis_points()).collect();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        sorted.truncate(BEST_WEEKS);
        let sum: u64 = sorted.iter().map(|v| u64::from(*v)).sum();
        let mean = sum / u64::try_from(sorted.len()).ok()?;
        Some(Baseline { value: Score::from_basis_points(u32::try_from(mean).ok()?), provisional: recent.len() < WINDOW_WEEKS })
    }

    pub const fn value(&self) -> Score {
        self.value
    }

    pub const fn provisional(&self) -> bool {
        self.provisional
    }
}
