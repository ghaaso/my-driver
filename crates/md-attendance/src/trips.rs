//! Owner unit: md-attendance-duty
//! Module `trips` of md-attendance: one trip-state authority (MOV-014), the trip record (MOV-010), the arrival anchor (MOV-015) and away reconciliation (MOV-032).

use std::collections::HashSet;

use md_types::geometry::LatLon;
use md_types::time::{Minutes, Timestamp};

use crate::duty::{Coverage, Interval};
use crate::places::PlaceId;
use crate::presence::{PresenceEvent, PresenceKind};
use crate::stops::Stop;
use crate::geofence::Verdict;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TripId(u64);

impl TripId {
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// The id of one start command; a replay of it (online and offline copies) must not start a second trip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CommandId(u128);

impl CommandId {
    pub const fn new(id: u128) -> Self {
        Self(id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TripPoint {
    pub at: Timestamp,
    pub pos: LatLon,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Purpose {
    Unassigned,
    /// The employer's errand (the errand model is the workflow crate's).
    Errand(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    Place(PlaceId),
    Unnamed,
}

/// A finished trip: start, stop, waypoints, purpose, passengers and waiting time (MOV-010).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trip {
    pub id: TripId,
    pub start: TripPoint,
    pub stop: TripPoint,
    pub waypoints: Vec<LatLon>,
    pub purpose: Purpose,
    pub passengers: u8,
    pub waiting: Minutes,
}

#[derive(Clone, Debug)]
pub struct OpenTrip {
    id: TripId,
    start: TripPoint,
    destination: Destination,
    waypoints: Vec<LatLon>,
    purpose: Purpose,
    passengers: u8,
    waiting: Minutes,
    arrival: Option<TripPoint>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TripError {
    #[error("no trip is open")]
    NoOpenTrip,
    #[error("the trip has no arrival yet")]
    NoArrival,
    #[error("waiting time overflowed")]
    WaitingOverflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Started {
    New(TripId),
    /// A trip was already open: the command changes nothing.
    AlreadyOpen(TripId),
    /// This command id was handled before.
    Replayed,
}

#[derive(Debug, Default)]
pub struct TripAuthority {
    next_id: u64,
    open: Option<OpenTrip>,
    done: Vec<Trip>,
    seen: HashSet<CommandId>,
}

impl OpenTrip {
    pub fn add_waypoint(&mut self, pos: LatLon) {
        self.waypoints.push(pos);
    }

    pub fn add_waiting(&mut self, span: Minutes) -> Result<(), TripError> {
        self.waiting = self.waiting.checked_add(span).map_err(|_| TripError::WaitingOverflow)?;
        Ok(())
    }

    pub fn set_passengers(&mut self, passengers: u8) {
        self.passengers = passengers;
    }

    pub fn set_purpose(&mut self, purpose: Purpose) {
        self.purpose = purpose;
    }

    pub fn arrival(&self) -> Option<TripPoint> {
        self.arrival
    }
}

impl TripAuthority {
    /// Two start commands in a row, online or offline, make one trip.
    pub fn start(&mut self, command: CommandId, at: Timestamp, pos: LatLon, destination: Destination) -> Started {
        if !self.seen.insert(command) {
            return Started::Replayed;
        }
        if let Some(open) = &self.open {
            return Started::AlreadyOpen(open.id);
        }
        self.next_id += 1;
        let id = TripId(self.next_id);
        self.open = Some(OpenTrip {
            id,
            start: TripPoint { at, pos },
            destination,
            waypoints: Vec::new(),
            purpose: Purpose::Unassigned,
            passengers: 0,
            waiting: Minutes::default(),
            arrival: None,
        });
        Started::New(id)
    }

    pub fn open_mut(&mut self) -> Option<&mut OpenTrip> {
        self.open.as_mut()
    }

    /// The first confirmed inside arrival at the destination place sets the arrival; nothing later moves it.
    pub fn on_presence(&mut self, ev: &PresenceEvent) {
        let Some(open) = self.open.as_mut() else { return };
        let at_destination = open.destination == Destination::Place(ev.place);
        if at_destination && open.arrival.is_none() && ev.kind == PresenceKind::Arrive && ev.confirmed && ev.verdict == Verdict::Inside {
            open.arrival = Some(TripPoint { at: ev.fix_time, pos: ev.confirming_fix.pos });
        }
    }

    /// For an unnamed destination the arrival is the start of the stop that ends the trip.
    pub fn on_stop(&mut self, stop: &Stop) {
        let Some(open) = self.open.as_mut() else { return };
        if open.destination == Destination::Unnamed && open.arrival.is_none() {
            open.arrival = Some(TripPoint { at: stop.started_at, pos: stop.fix.pos });
        }
    }

    /// Closes the open trip; it needs an arrival, and stays open without one.
    pub fn finish(&mut self) -> Result<Trip, TripError> {
        let open = self.open.as_ref().ok_or(TripError::NoOpenTrip)?;
        let stop = open.arrival.ok_or(TripError::NoArrival)?;
        let trip = Trip {
            id: open.id,
            start: open.start,
            stop,
            waypoints: open.waypoints.clone(),
            purpose: open.purpose.clone(),
            passengers: open.passengers,
            waiting: open.waiting,
        };
        self.open = None;
        self.done.push(trip.clone());
        Ok(trip)
    }

    pub fn finished(&self) -> &[Trip] {
        &self.done
    }
}

/// Outside-home spans not covered by any finished trip: only these are flagged as away (MOV-032).
pub fn unaccounted_away(coverage: &[Interval], trips: &[Trip]) -> Vec<(Timestamp, Timestamp)> {
    let mut out = Vec::new();
    for iv in coverage.iter().filter(|i| i.state == Coverage::Outside) {
        let mut cursor = iv.from.unix_millis();
        let mut spans: Vec<(i64, i64)> = trips.iter().map(|t| (t.start.at.unix_millis(), t.stop.at.unix_millis())).collect();
        spans.sort_unstable();
        for (from, to) in spans {
            if to <= cursor || from >= iv.to.unix_millis() {
                continue;
            }
            if from > cursor {
                out.push((Timestamp::from_unix_millis(cursor), Timestamp::from_unix_millis(from)));
            }
            cursor = cursor.max(to);
        }
        if cursor < iv.to.unix_millis() {
            out.push((Timestamp::from_unix_millis(cursor), iv.to));
        }
    }
    out
}
