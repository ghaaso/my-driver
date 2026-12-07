//! Owner unit: md-fuel
//! Odometer readings: the monotonic history (FUEL-003), employer spot checks as independent readings (FUEL-015)
//! and the odometer-versus-GPS band check (FUEL-006).

use md_types::time::Timestamp;

use crate::events::{FuelError, PhotoHash};

/// An odometer display, whole kilometres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OdometerKm(u32);

impl OdometerKm {
    pub const fn new(km: u32) -> Self {
        Self(km)
    }

    pub const fn get(self) -> u32 {
        self.0
    }

    /// Kilometres driven since `earlier`, or `None` when this reading is lower.
    pub fn since(self, earlier: OdometerKm) -> Option<u32> {
        self.0.checked_sub(earlier.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReadingKind {
    ShiftStart,
    ShiftEnd,
    FuelEvent,
    /// Taken by the employer at any time; independent of the driver's own readings.
    EmployerSpotCheck,
}

impl ReadingKind {
    /// A stable byte for the canonical encoding.
    pub const fn code(self) -> u8 {
        match self {
            ReadingKind::ShiftStart => 1,
            ReadingKind::ShiftEnd => 2,
            ReadingKind::FuelEvent => 3,
            ReadingKind::EmployerSpotCheck => 4,
        }
    }
}

/// One photographed reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OdometerReading {
    pub km: OdometerKm,
    pub kind: ReadingKind,
    pub at: Timestamp,
    pub photo: PhotoHash,
}

/// A vehicle's readings in the order recorded; a reading lower than the last is refused.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OdometerHistory(Vec<OdometerReading>);

impl OdometerHistory {
    pub fn record(&mut self, reading: OdometerReading) -> Result<(), FuelError> {
        if let Some(last) = self.0.last()
            && reading.km < last.km
        {
            return Err(FuelError::OdometerBackwards {
                previous: last.km,
                got: reading.km,
            });
        }
        self.0.push(reading);
        Ok(())
    }

    pub fn last(&self) -> Option<&OdometerReading> {
        self.0.last()
    }

    pub fn readings(&self) -> &[OdometerReading] {
        &self.0
    }
}

/// The phone's trip distance over an interval, with its uncertainty band and coverage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpsDistance {
    pub metres: u32,
    /// The distance is `metres` plus or minus this.
    pub band_metres: u32,
    /// Share of the interval with valid fixes, in thousandths.
    pub coverage_permille: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OdometerGpsFlag {
    /// The odometer advanced well past what the phone saw: the phone was not in the car.
    PhoneNotWithCar,
    /// The odometer advanced well short of what the phone saw.
    OdometerLow,
}

/// Compares the odometer distance with the GPS distance. A display shows whole kilometres, so the odometer
/// distance is `delta` plus or minus 1 km; a flag is raised only when its range and the GPS band do not overlap.
pub fn compare_with_gps(odometer_delta_km: u32, gps: &GpsDistance) -> Option<OdometerGpsFlag> {
    let odo_lo = u64::from(odometer_delta_km.saturating_sub(1)) * 1000;
    let odo_hi = (u64::from(odometer_delta_km) + 1) * 1000;
    let gps_lo = u64::from(gps.metres.saturating_sub(gps.band_metres));
    let gps_hi = u64::from(gps.metres) + u64::from(gps.band_metres);
    if odo_hi < gps_lo {
        Some(OdometerGpsFlag::OdometerLow)
    } else if odo_lo > gps_hi {
        Some(OdometerGpsFlag::PhoneNotWithCar)
    } else {
        None
    }
}
