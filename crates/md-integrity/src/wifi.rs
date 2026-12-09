//! Owner unit: md-integrity
//! Wi-Fi BSSID corroboration (MOV-021, INT-22): promotes `Unknown` to `Inside` on punches and crossings only.

use crate::geofence::Verdict;

/// A normalised BSSID: six bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Bssid([u8; 6]);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum BssidError {
    #[error("a BSSID is six hex pairs")]
    Malformed,
}

impl Bssid {
    /// Accepts `aa:bb:cc:dd:ee:ff`, `AA-BB-...` or twelve bare hex digits, in either case. Anything else is refused.
    pub fn parse(text: &str) -> Result<Self, BssidError> {
        let mut digits = [0u8; 12];
        let mut n = 0usize;
        let mut pairs_sep = 0usize;
        let mut sep: Option<char> = None;
        for c in text.chars() {
            if c == ':' || c == '-' {
                if *sep.get_or_insert(c) != c {
                    return Err(BssidError::Malformed);
                }
                pairs_sep += 1;
                continue;
            }
            let v = c.to_digit(16).ok_or(BssidError::Malformed)?;
            *digits.get_mut(n).ok_or(BssidError::Malformed)? = u8::try_from(v).map_err(|_| BssidError::Malformed)?;
            n += 1;
        }
        // Separators are all-or-nothing: none, or exactly five of one kind.
        if n != 12 || (pairs_sep != 0 && pairs_sep != 5) {
            return Err(BssidError::Malformed);
        }
        let mut out = [0u8; 6];
        let (pairs, _) = digits.as_chunks::<2>();
        for (byte, [hi, lo]) in out.iter_mut().zip(pairs) {
            *byte = hi << 4 | lo;
        }
        Ok(Self(out))
    }
}

/// Where the fix was taken. Only a punch or a crossing may be corroborated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    Punch,
    Crossing,
    OrdinaryFix,
}

/// Promotes `Unknown` to `Inside` when a seen BSSID is on the place's list, on a punch or crossing, for a
/// non-mock fix. Never demotes: `Inside` and `Outside` come back unchanged.
pub fn corroborate(verdict: Verdict, moment: Moment, mock: bool, seen: &[Bssid], listed: &[Bssid]) -> Verdict {
    let promotable = verdict == Verdict::Unknown
        && !mock
        && matches!(moment, Moment::Punch | Moment::Crossing)
        && seen.iter().any(|s| listed.contains(s));
    if promotable { Verdict::Inside } else { verdict }
}
