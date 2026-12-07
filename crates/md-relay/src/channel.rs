//! Owner unit: md-relay
//! Module `channel` of md-relay: one latest-value channel per car, no history, no queue (ADR-004 D10, ADR-005 D8).

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use md_types::ids::HouseholdId;
use md_types::time::Timestamp;
use tokio::sync::watch;

use crate::duty::{Caller, DutyGate, FindError};

/// The driver's latest fix as relayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fix {
    pub lat_microdeg: i32,
    pub lon_microdeg: i32,
    pub accuracy_m: u32,
    pub at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RelayError {
    #[error("no duty and no open find session: the position is dropped")]
    Closed,
}

struct Car {
    gate: DutyGate,
    latest: watch::Sender<Option<Fix>>,
}

impl Car {
    fn new() -> Self {
        Car { gate: DutyGate::default(), latest: watch::channel(None).0 }
    }

    /// Forgets the held fix once nothing allows relaying it.
    fn sweep(&self, now: Timestamp) {
        if !self.gate.open(now) {
            self.latest.send_replace(None);
        }
    }
}

/// Latest-value relay of every car. The key is the household (one car and driver each).
#[derive(Default)]
pub struct Relay {
    cars: Mutex<HashMap<HouseholdId, Car>>,
}

impl Relay {
    pub fn new() -> Self {
        Self::default()
    }

    // Guards are never held across an await: every method is synchronous.
    fn with_car<T>(&self, car: HouseholdId, f: impl FnOnce(&mut Car) -> T) -> T {
        let mut cars: MutexGuard<'_, _> = self.cars.lock().unwrap_or_else(PoisonError::into_inner);
        f(cars.entry(car).or_insert_with(Car::new))
    }

    pub fn start_duty(&self, car: HouseholdId) {
        self.with_car(car, |c| c.gate.start_duty());
    }

    pub fn stop_duty(&self, car: HouseholdId, now: Timestamp) {
        self.with_car(car, |c| {
            c.gate.stop_duty();
            c.sweep(now);
        });
    }

    pub fn start_find(&self, car: HouseholdId, by: Caller, now: Timestamp) -> Result<(), FindError> {
        self.with_car(car, |c| c.gate.start_find(by, now))
    }

    pub fn close_find(&self, car: HouseholdId, now: Timestamp) {
        self.with_car(car, |c| {
            c.gate.close_find();
            c.sweep(now);
        });
    }

    /// Relays a fix; it replaces the previous one. Dropped, and nothing kept, when the gate is closed.
    pub fn publish(&self, car: HouseholdId, fix: Fix, now: Timestamp) -> Result<(), RelayError> {
        self.with_car(car, |c| {
            if !c.gate.open(now) {
                c.sweep(now);
                return Err(RelayError::Closed);
            }
            c.latest.send_replace(Some(fix));
            Ok(())
        })
    }

    /// The employer's end: the current value and every later one; `None` whenever the gate is closed.
    pub fn subscribe(&self, car: HouseholdId, now: Timestamp) -> watch::Receiver<Option<Fix>> {
        self.with_car(car, |c| {
            c.sweep(now);
            c.latest.subscribe()
        })
    }

    /// The held fix now, or `None` when the gate is closed.
    pub fn latest(&self, car: HouseholdId, now: Timestamp) -> Option<Fix> {
        self.with_car(car, |c| {
            c.sweep(now);
            *c.latest.borrow()
        })
    }

    /// Clears every car whose gate has closed by time alone (a find session reaching 15 minutes); call it on a timer tick.
    pub fn expire(&self, now: Timestamp) {
        let cars = self.cars.lock().unwrap_or_else(PoisonError::into_inner);
        cars.values().for_each(|c| c.sweep(now));
    }
}
