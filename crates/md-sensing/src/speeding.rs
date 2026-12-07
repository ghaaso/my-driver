//! Owner unit: md-sensing-detect
//! Module `speeding` of md-sensing: speeding episodes against the posted, inferred or employer-maximum limit (DRIVE-002) and the
//! flag margin (DRIVE-004). No network and no cloud limit source: the limit comes in as data the product already holds.

use md_types::time::Timestamp;

/// Speed or limit in whole km/h.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Kmh(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitSource {
    Posted,
    Inferred,
    EmployerMax,
}

/// A limit the product holds for the road (never the employer maximum; that is the fallback in the config).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoadLimit {
    pub kmh: Kmh,
    pub source: LimitSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeedingConfig {
    pub tolerance: Kmh,
    pub min_duration_ms: u32,
    pub flag_margin: Kmh,
    pub employer_max: Kmh,
}

impl Default for SpeedingConfig {
    fn default() -> Self {
        Self { tolerance: Kmh(10), min_duration_ms: 10_000, flag_margin: Kmh(20), employer_max: Kmh(100) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeedingEpisode {
    pub start: Timestamp,
    pub duration_ms: u32,
    pub peak: Kmh,
    pub limit: Kmh,
    pub source: LimitSource,
}

impl SpeedingEpisode {
    /// DRIVE-004: more than the flag margin over the limit raises a flag; at or under it, the episode is a metric only.
    pub fn raises_flag(&self, cfg: &SpeedingConfig) -> bool {
        self.peak.0.saturating_sub(self.limit.0) > cfg.flag_margin.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SpeedingError {
    #[error("fix is not later than the previous one")]
    OutOfOrder,
}

#[derive(Clone, Copy, Debug)]
struct Open {
    start: Timestamp,
    last_over: Timestamp,
    peak: Kmh,
    // shortcut: the limit and label are taken at the episode's first over-limit fix; upgrade if a limit change mid-episode must split it.
    limit: Kmh,
    source: LimitSource,
}

#[derive(Debug)]
pub struct SpeedingDetector {
    cfg: SpeedingConfig,
    last: Option<Timestamp>,
    open: Option<Open>,
}

impl SpeedingDetector {
    pub fn new(cfg: SpeedingConfig) -> Self {
        Self { cfg, last: None, open: None }
    }

    fn close(&mut self, end: Timestamp) -> Option<SpeedingEpisode> {
        let o = self.open.take()?;
        let ms = u32::try_from(end.unix_millis().saturating_sub(o.start.unix_millis())).unwrap_or(u32::MAX);
        (ms >= self.cfg.min_duration_ms).then_some(SpeedingEpisode {
            start: o.start,
            duration_ms: ms,
            peak: o.peak,
            limit: o.limit,
            source: o.source,
        })
    }

    /// Feed one fix's speed with the road's held limit (`None`: no limit held, the employer maximum applies).
    /// Returns the episode that ended with this fix (it ends at the first fix not over limit plus tolerance).
    pub fn feed(&mut self, at: Timestamp, speed: Kmh, limit: Option<RoadLimit>) -> Result<Option<SpeedingEpisode>, SpeedingError> {
        if self.last.is_some_and(|l| at <= l) {
            return Err(SpeedingError::OutOfOrder);
        }
        self.last = Some(at);
        let applicable = limit.unwrap_or(RoadLimit { kmh: self.cfg.employer_max, source: LimitSource::EmployerMax });
        if speed.0 > applicable.kmh.0.saturating_add(self.cfg.tolerance.0) {
            let o = self.open.get_or_insert(Open { start: at, last_over: at, peak: speed, limit: applicable.kmh, source: applicable.source });
            o.last_over = at;
            o.peak = o.peak.max(speed);
            Ok(None)
        } else {
            Ok(self.close(at))
        }
    }

    /// End of the trip: an open episode ends at its last over-limit fix.
    pub fn finish(&mut self) -> Option<SpeedingEpisode> {
        let end = self.open.map(|o| o.last_over)?;
        self.close(end)
    }
}
