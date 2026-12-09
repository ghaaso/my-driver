//! Owner unit: md-fuel
//! The per-vehicle consumption baseline (FUEL-007): median and MAD of full-to-full intervals, stratified by
//! urban share and season, with the rated figure and a wide band as the prior. Held as L/100 km, shown as km/L.
//! The statistics are `f64` on consumption figures only; litres and money stay integers.

use md_types::money::Money;
use md_types::time::Timestamp;

use crate::events::{FuelError, FuelEvent, Millilitres};
use crate::odometer::OdometerKm;

/// Scale from MAD to a standard-deviation estimate for normal data.
pub const MAD_TO_SIGMA: f64 = 1.4826;

/// Fuel consumption in litres per 100 km; always positive and finite.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct LitresPer100Km(f64);

impl LitresPer100Km {
    pub fn new(value: f64) -> Result<Self, FuelError> {
        if value.is_finite() && value > 0.0 {
            Ok(Self(value))
        } else {
            Err(FuelError::InvalidValue("litres per 100 km"))
        }
    }

    pub fn from_km_per_litre(km_per_litre: f64) -> Result<Self, FuelError> {
        if km_per_litre.is_finite() && km_per_litre > 0.0 {
            Self::new(100.0 / km_per_litre)
        } else {
            Err(FuelError::InvalidValue("km per litre"))
        }
    }

    pub const fn get(self) -> f64 {
        self.0
    }

    pub fn km_per_litre(self) -> f64 {
        100.0 / self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Season {
    Hot,
    Cold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UrbanBand {
    Urban,
    Highway,
}

impl UrbanBand {
    /// Urban when at least half of the interval was stop-and-go driving.
    pub const fn from_share_permille(urban_permille: u16) -> Self {
        if urban_permille >= 500 {
            UrbanBand::Urban
        } else {
            UrbanBand::Highway
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stratum {
    pub urban: UrbanBand,
    pub season: Season,
}

/// The distance and fuel between two full fills (partial fills in between are summed in).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FullInterval {
    pub stratum: Stratum,
    pub distance_km: u32,
    pub litres: Millilitres,
    /// What the litres cost, so a gap is priced at the litres' own purchase price.
    pub amount: Money,
    pub closed_at: Timestamp,
}

impl FullInterval {
    /// `None` for an interval of zero distance, which has no consumption figure.
    pub fn consumption(&self) -> Option<LitresPer100Km> {
        if self.distance_km == 0 {
            return None;
        }
        // ml / (10 * km) = L / 100 km
        LitresPer100Km::new(f64::from(self.litres.get()) / (10.0 * f64::from(self.distance_km)))
            .ok()
    }
}

/// Builds the intervals of one vehicle's events, oldest first. An interval closes only on a full fill, and
/// its litres are the fills after the previous full fill up to and including the closing one; fills after the
/// last full fill make no interval yet. `stratum_for` names the stratum of each closing fill.
pub fn intervals_from_events(
    events: &[FuelEvent],
    mut stratum_for: impl FnMut(&FuelEvent) -> Stratum,
) -> Result<Vec<FullInterval>, FuelError> {
    let mut out = Vec::new();
    let mut anchor: Option<OdometerKm> = None;
    let (mut litres, mut amount) = (Millilitres::default(), Money::ZERO);
    for event in events {
        if let Some(from) = anchor {
            litres = litres.checked_add(event.litres())?;
            amount = amount.checked_add(event.amount())?;
            if event.is_full()
                && let Some(distance_km) = event.odometer().km.since(from)
            {
                out.push(FullInterval {
                    stratum: stratum_for(event),
                    distance_km,
                    litres,
                    amount,
                    closed_at: event.capture().at,
                });
            }
        }
        if event.is_full() {
            anchor = Some(event.odometer().km);
            (litres, amount) = (Millilitres::default(), Money::ZERO);
        }
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BaselineParams {
    /// Intervals in a stratum before its statistical flags stop being provisional.
    pub min_intervals: usize,
    /// Half-width of the tolerance band, in sigma units (MAD scaled to sigma).
    pub band_sigmas: f64,
    /// Half-width of the wide band around the rated figure, as a fraction of it.
    pub prior_band_fraction: f64,
    /// A MAD below this fraction of the median is raised to it, so identical intervals do not give a zero-width band.
    pub mad_floor_fraction: f64,
}

impl Default for BaselineParams {
    fn default() -> Self {
        Self {
            min_intervals: 5,
            band_sigmas: 3.0,
            prior_band_fraction: 0.4,
            mad_floor_fraction: 0.02,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstimateSource {
    /// Learned from the vehicle's own intervals.
    Measured,
    /// No interval in the stratum yet: the rated figure with a wide band.
    RatedPrior,
}

/// What the baseline expects in one stratum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StratumEstimate {
    pub median: LitresPer100Km,
    /// The MAD in L/100 km, after the floor.
    pub mad: f64,
    pub n: usize,
    pub source: EstimateSource,
    /// The upper tolerance bound of consumption, L/100 km.
    pub upper: f64,
    /// The lower tolerance bound of consumption, L/100 km.
    pub lower: f64,
    /// Whether fewer intervals than `min_intervals` back the estimate.
    pub provisional: bool,
}

/// One vehicle's baseline: its rated figure and the intervals seen so far.
#[derive(Clone, Debug)]
pub struct Baseline {
    rated: LitresPer100Km,
    intervals: Vec<FullInterval>,
    params: BaselineParams,
}

impl Baseline {
    pub fn new(rated: LitresPer100Km) -> Self {
        Self {
            rated,
            intervals: Vec::new(),
            params: BaselineParams::default(),
        }
    }

    pub fn with_params(mut self, params: BaselineParams) -> Self {
        self.params = params;
        self
    }

    pub fn add_interval(&mut self, interval: FullInterval) {
        self.intervals.push(interval);
    }

    pub fn intervals(&self) -> &[FullInterval] {
        &self.intervals
    }

    pub fn params(&self) -> &BaselineParams {
        &self.params
    }

    pub fn estimate(&self, stratum: Stratum) -> StratumEstimate {
        let mut values: Vec<f64> = self
            .intervals
            .iter()
            .filter(|i| i.stratum == stratum)
            .filter_map(|i| i.consumption().map(LitresPer100Km::get))
            .collect();
        let p = &self.params;
        if values.is_empty() {
            let half = self.rated.get() * p.prior_band_fraction;
            return StratumEstimate {
                median: self.rated,
                mad: half / (p.band_sigmas * MAD_TO_SIGMA),
                n: 0,
                source: EstimateSource::RatedPrior,
                upper: self.rated.get() + half,
                lower: (self.rated.get() - half).max(0.0),
                provisional: true,
            };
        }
        let n = values.len();
        let median = median_of(&mut values);
        let mut deviations: Vec<f64> = values.iter().map(|v| (v - median).abs()).collect();
        let mad = median_of(&mut deviations).max(median * p.mad_floor_fraction);
        let half = p.band_sigmas * MAD_TO_SIGMA * mad;
        StratumEstimate {
            // the median of positive finite values is positive and finite
            median: LitresPer100Km(median),
            mad,
            n,
            source: EstimateSource::Measured,
            upper: median + half,
            lower: (median - half).max(0.0),
            provisional: n < p.min_intervals,
        }
    }
}

/// The median of a non-empty slice; sorts it.
fn median_of(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len() % 2 == 1 {
        values[mid]
    } else {
        (values[mid - 1] + values[mid]) / 2.0
    }
}
