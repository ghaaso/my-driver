//! Owner unit: md-sync
//! Module `retry` of md-sync: exponential backoff, a pure function of the attempt count (the shell owns the timer).

/// Delay before attempt `attempt` (0 = first retry): `base * 2^attempt`, capped.
/// shortcut: no jitter, add it in the shell if many devices retry together.
pub fn backoff_ms(base_ms: u64, cap_ms: u64, attempt: u32) -> u64 {
    base_ms.checked_shl(attempt).filter(|d| d >> attempt == base_ms).map_or(cap_ms, |d| d.min(cap_ms))
}
