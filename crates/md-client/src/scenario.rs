//! Owner unit: md-x-int-client
//! K5: the scenario file a simulated driver plays (INTEGRATION-PLAN section 3.1):
//! `{"steps":[{"write":"<writer>","args":{...},"at":"+5m"} | {"upload":true} | {"wait_ms":n}]}`.
//! The writers are the driver writers of md-core named as in md-ffi; `args` carry the parameters of that writer by their md-ffi
//! names and are read by the player (md-driver-sim in md-owner-host), not here. This module only parses and checks the shape,
//! so a typo in a writer name or a time fails before anything is written. A top-level key other than `steps` is allowed (a
//! scenario may carry a header such as `flag_kind`, K7).

use serde::Deserialize;
use serde_json::Value;

use crate::error::ClientError;

/// The driver writers a scenario may call (K5).
pub const WRITERS: &[&str] = &[
    "terms_accept",
    "contract_sign",
    "consent_decide",
    "duty_start_check",
    "write_duty_started",
    "write_duty_event",
    "write_parked_fix",
    "record_fill",
    "write_instance_answer",
    "write_instance_finished",
    "write_errand_transition",
];

/// A scenario is a script: more steps than this is a mistake or an attack.
pub const MAX_STEPS: usize = 10_000;
/// The longest single wait: one day.
pub const MAX_WAIT_MS: u64 = 86_400_000;
const MAX_OFFSET_DIGITS: usize = 6;

/// A time relative to the start of the run, in milliseconds (`"+5m"` is 300000).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offset(pub u64);

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Write { writer: String, args: Value, at: Option<Offset> },
    Upload,
    Wait { ms: u64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scenario {
    pub steps: Vec<Step>,
}

#[derive(Deserialize)]
struct RawScenario {
    steps: Vec<RawStep>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStep {
    write: Option<String>,
    args: Option<Value>,
    at: Option<String>,
    upload: Option<bool>,
    wait_ms: Option<u64>,
}

fn bad(step: usize, why: &str) -> ClientError {
    ClientError::Malformed(format!("scenario step {step}: {why}"))
}

/// Parses `+<digits><s|m|h>` (at most six digits) into milliseconds.
pub fn parse_offset(text: &str) -> Option<Offset> {
    let rest = text.strip_prefix('+')?;
    let unit = rest.chars().last()?;
    let digits = rest.get(..rest.len().checked_sub(unit.len_utf8())?)?;
    if digits.is_empty() || digits.len() > MAX_OFFSET_DIGITS || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u64 = digits.parse().ok()?;
    let per_unit: u64 = match unit {
        's' => 1_000,
        'm' => 60_000,
        'h' => 3_600_000,
        _ => return None,
    };
    n.checked_mul(per_unit).map(Offset)
}

impl Scenario {
    /// Parses and checks a scenario. Any unknown writer, malformed time, step of no kind or of two kinds, or unknown key
    /// is `ClientError::Malformed` (the player turns it into exit status 2).
    pub fn parse(text: &str) -> Result<Self, ClientError> {
        let raw: RawScenario = serde_json::from_str(text).map_err(|e| ClientError::Malformed(format!("scenario is not valid: {e}")))?;
        if raw.steps.len() > MAX_STEPS {
            return Err(ClientError::Malformed(format!("scenario has more than {MAX_STEPS} steps")));
        }
        let mut steps = Vec::with_capacity(raw.steps.len());
        for (i, s) in raw.steps.into_iter().enumerate() {
            let n = i.saturating_add(1);
            let kinds = usize::from(s.write.is_some()) + usize::from(s.upload.is_some()) + usize::from(s.wait_ms.is_some());
            if kinds != 1 {
                return Err(bad(n, "must hold exactly one of write, upload, wait_ms"));
            }
            let step = if let Some(writer) = s.write {
                if !WRITERS.contains(&writer.as_str()) {
                    return Err(bad(n, &format!("unknown writer {writer:?}")));
                }
                let args = s.args.unwrap_or_else(|| Value::Object(serde_json::Map::new()));
                if !args.is_object() {
                    return Err(bad(n, "args must be an object"));
                }
                let at = match s.at {
                    None => None,
                    Some(t) => Some(parse_offset(&t).ok_or_else(|| bad(n, &format!("malformed time {t:?} (want +5s, +5m or +5h)")))?),
                };
                Step::Write { writer, args, at }
            } else if let Some(up) = s.upload {
                if !up || s.args.is_some() || s.at.is_some() {
                    return Err(bad(n, "upload must be exactly {\"upload\":true}"));
                }
                Step::Upload
            } else {
                let ms = s.wait_ms.unwrap_or(0);
                if ms > MAX_WAIT_MS || s.args.is_some() || s.at.is_some() {
                    return Err(bad(n, "wait_ms must be at most one day and stand alone"));
                }
                Step::Wait { ms }
            };
            steps.push(step);
        }
        Ok(Self { steps })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_parse_and_odd_ones_are_refused() {
        assert_eq!(parse_offset("+5m"), Some(Offset(300_000)));
        assert_eq!(parse_offset("+90s"), Some(Offset(90_000)));
        assert_eq!(parse_offset("+2h"), Some(Offset(7_200_000)));
        for odd in ["5m", "+m", "+5", "+5x", "-5m", "+5 m", "+１m", "+9999999h", "+", "", "+5mm"] {
            assert_eq!(parse_offset(odd), None, "{odd}");
        }
    }

    #[test]
    fn a_small_scenario_parses() -> Result<(), ClientError> {
        let s = Scenario::parse(r#"{"steps":[{"write":"terms_accept","at":"+1m"},{"upload":true},{"wait_ms":10}],"flag_kind":"x"}"#)?;
        assert_eq!(s.steps.len(), 3);
        assert_eq!(s.steps[1], Step::Upload);
        Ok(())
    }
}
