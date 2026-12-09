//! Owner unit: md-fuel
//! Vehicles: the profile (FUEL-004), several vehicles per household with the driver assignment and parking
//! fences (FUEL-026), and each vehicle's own odometer history, service history and baseline (FUEL-027).

use std::collections::BTreeMap;

use md_types::geometry::{LatLon, Metres};
use md_types::time::Timestamp;

use crate::baseline::{Baseline, FullInterval, LitresPer100Km};
use crate::events::{FuelError, Millilitres, PhotoHash};
use crate::odometer::{OdometerHistory, OdometerKm, OdometerReading};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VehicleId(u128);

impl VehicleId {
    pub const fn from_u128(value: u128) -> Self {
        Self(value)
    }

    pub const fn as_u128(self) -> u128 {
        self.0
    }
}

/// A driver as the fuel domain knows one.
// shortcut: a local id; replace with the person id once md-identity defines one in md-types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DriverId(u128);

impl DriverId {
    pub const fn from_u128(value: u128) -> Self {
        Self(value)
    }

    pub const fn as_u128(self) -> u128 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FuelType {
    Petrol,
    HighOctane,
    Diesel,
    Cng,
}

impl FuelType {
    /// A stable byte for the canonical encoding.
    pub const fn code(self) -> u8 {
        match self {
            FuelType::Petrol => 1,
            FuelType::HighOctane => 2,
            FuelType::Diesel => 3,
            FuelType::Cng => 4,
        }
    }
}

/// A circle on the map: the parking spot of a vehicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fence {
    pub centre: LatLon,
    pub radius: Metres,
}

/// The plate and dashboard reference photos of a vehicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReferencePhotos {
    pub plate: PhotoHash,
    pub dashboard: PhotoHash,
}

/// A vehicle profile. Fields are private so a tank of zero litres cannot exist.
#[derive(Clone, Debug, PartialEq)]
pub struct Vehicle {
    id: VehicleId,
    tank_capacity: Millilitres,
    fuel_type: FuelType,
    rated: LitresPer100Km,
    photos: ReferencePhotos,
    parking: Option<Fence>,
}

impl Vehicle {
    pub fn new(
        id: VehicleId,
        tank_capacity: Millilitres,
        fuel_type: FuelType,
        rated: LitresPer100Km,
        photos: ReferencePhotos,
    ) -> Result<Self, FuelError> {
        if tank_capacity.get() == 0 {
            return Err(FuelError::InvalidValue("tank capacity"));
        }
        Ok(Self {
            id,
            tank_capacity,
            fuel_type,
            rated,
            photos,
            parking: None,
        })
    }

    pub fn id(&self) -> VehicleId {
        self.id
    }
    pub fn tank_capacity(&self) -> Millilitres {
        self.tank_capacity
    }
    pub fn fuel_type(&self) -> FuelType {
        self.fuel_type
    }
    pub fn rated_economy(&self) -> LitresPer100Km {
        self.rated
    }
    pub fn reference_photos(&self) -> ReferencePhotos {
        self.photos
    }
    pub fn parking(&self) -> Option<Fence> {
        self.parking
    }
}

/// One service visit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceEntry {
    pub at: Timestamp,
    pub odometer: OdometerKm,
    pub note: String,
}

#[derive(Clone, Debug)]
struct VehicleRecord {
    vehicle: Vehicle,
    driver: Option<DriverId>,
    odometer: OdometerHistory,
    service: Vec<ServiceEntry>,
    baseline: Baseline,
}

/// The vehicles of one household. Each keeps its own histories; nothing is shared between them.
#[derive(Clone, Debug, Default)]
pub struct Fleet(BTreeMap<VehicleId, VehicleRecord>);

impl Fleet {
    pub fn add(&mut self, vehicle: Vehicle) -> Result<(), FuelError> {
        let id = vehicle.id;
        if self.0.contains_key(&id) {
            return Err(FuelError::DuplicateVehicle(id));
        }
        let baseline = Baseline::new(vehicle.rated);
        self.0.insert(
            id,
            VehicleRecord {
                vehicle,
                driver: None,
                odometer: OdometerHistory::default(),
                service: Vec::new(),
                baseline,
            },
        );
        Ok(())
    }

    fn record_mut(&mut self, id: VehicleId) -> Result<&mut VehicleRecord, FuelError> {
        self.0.get_mut(&id).ok_or(FuelError::UnknownVehicle(id))
    }

    pub fn assign_driver(&mut self, id: VehicleId, driver: DriverId) -> Result<(), FuelError> {
        self.record_mut(id)?.driver = Some(driver);
        Ok(())
    }

    pub fn set_parking(&mut self, id: VehicleId, fence: Fence) -> Result<(), FuelError> {
        self.record_mut(id)?.vehicle.parking = Some(fence);
        Ok(())
    }

    pub fn record_odometer(
        &mut self,
        id: VehicleId,
        reading: OdometerReading,
    ) -> Result<(), FuelError> {
        self.record_mut(id)?.odometer.record(reading)
    }

    pub fn record_service(&mut self, id: VehicleId, entry: ServiceEntry) -> Result<(), FuelError> {
        self.record_mut(id)?.service.push(entry);
        Ok(())
    }

    pub fn record_interval(
        &mut self,
        id: VehicleId,
        interval: FullInterval,
    ) -> Result<(), FuelError> {
        self.record_mut(id)?.baseline.add_interval(interval);
        Ok(())
    }

    pub fn vehicle(&self, id: VehicleId) -> Option<&Vehicle> {
        self.0.get(&id).map(|r| &r.vehicle)
    }

    pub fn driver_of(&self, id: VehicleId) -> Option<DriverId> {
        self.0.get(&id).and_then(|r| r.driver)
    }

    /// The vehicles assigned to `driver`, in id order.
    pub fn vehicles_of(&self, driver: DriverId) -> Vec<VehicleId> {
        self.0
            .iter()
            .filter(|(_, r)| r.driver == Some(driver))
            .map(|(id, _)| *id)
            .collect()
    }

    pub fn odometer(&self, id: VehicleId) -> Option<&OdometerHistory> {
        self.0.get(&id).map(|r| &r.odometer)
    }

    pub fn service(&self, id: VehicleId) -> Option<&[ServiceEntry]> {
        self.0.get(&id).map(|r| r.service.as_slice())
    }

    pub fn baseline(&self, id: VehicleId) -> Option<&Baseline> {
        self.0.get(&id).map(|r| &r.baseline)
    }
}
