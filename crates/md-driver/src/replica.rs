//! Owner unit: md-x-int-drv-skel
//! `DriverReplica`: the driver's read models, built from the driver's own records and the feeds the server serves a driver. This file
//! fixes every field the two area units read: the identity fields below, `duty` (md-x-int-drv-duty's `DutyState`) and `money`
//! (md-x-int-drv-money's `MoneyState`); the area units add their own fields inside their state structs, never here.
//!
//! The records given to the builder were checked (signature, chain, household) by the log or the server that served them; the builder
//! decodes them, refuses a record of another household and trusts the signatures. `DriverReplica::default()` is a replica that was
//! never built (`built == false`).

use md_records::envelope::{Envelope, EnvelopeError};
use md_types::ids::{DeviceId, HouseholdId};
use md_types::time::Timestamp;
use serde_json::Value;

use crate::fold_duty::{self, DutyState};
use crate::fold_money::{self, MoneyState};

/// What the driver's device reads from the server in one sync: the five driver projections of the log plus the K-D5 driver feed
/// (`GET /v1/households/{h}/driver-feed?cursor=`). Record lists hold encoded envelopes (what the server's base64 decodes to).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Feeds {
    /// `pay-book`: the pay-book transactions of the household's owner devices.
    pub pay_book: Vec<Vec<u8>>,
    /// `workflow`: the template and errand records to merge on the phone.
    pub workflow: Vec<Vec<u8>>,
    /// `outbox`: the notices waiting for the driver, each as the notice object `{id, kind, body}`.
    pub outbox: Vec<Value>,
    /// `consent-flags`: the monitoring-withdrawal flags the server holds, as served.
    pub consent_flags: Vec<Value>,
    /// `exports/driver`: the export of the driver's own records, as served; `None` until fetched.
    pub export_driver: Option<Value>,
    /// K-D5 `driver-feed`: the owner-written records addressed to the driver that no other projection serves (profile accepted,
    /// leave decided, goal proposed, reward approved, statement sent, thank-you).
    pub driver_feed: Vec<Vec<u8>>,
}

/// The decoded records a fold reads: the driver's own, and the three record feeds, each sorted by wall time, device, sequence.
#[derive(Debug)]
pub struct Records<'a> {
    pub own: &'a [Envelope],
    pub pay_book: &'a [Envelope],
    pub workflow: &'a [Envelope],
    pub driver_feed: &'a [Envelope],
    /// The feeds as given, for the values that are not records (`outbox`, `consent_flags`, `export_driver`).
    pub feeds: &'a Feeds,
}

/// What a command may use besides the replica: the time and the record writes it asks the host to apply.
#[derive(Clone, Debug, Default)]
pub struct CommandCtx {
    pub now_ms: i64,
    /// Record writes the command requests, as JSON, in order.
    pub writes: Vec<Value>,
}

/// Why the replica could not be built from the records given.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReplicaError {
    #[error("record {index} of {source_name} is not a valid envelope: {error}")]
    Envelope { source_name: &'static str, index: usize, error: EnvelopeError },
    #[error("record {index} of {source_name} belongs to another household")]
    WrongHousehold { source_name: &'static str, index: usize },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DriverReplica {
    /// True once `from_feeds` built it.
    pub built: bool,
    /// The clock the views read, Unix milliseconds.
    pub now_ms: i64,
    pub household: Option<HouseholdId>,
    /// This phone's own device.
    pub device: Option<DeviceId>,
    /// The first other device that wrote a record the driver reads (the owner's, as far as the feeds show).
    pub owner: Option<DeviceId>,
    /// The duty half (md-x-int-drv-duty).
    pub duty: DutyState,
    /// The money half (md-x-int-drv-money).
    pub money: MoneyState,
}

fn decode_all(source_name: &'static str, household: HouseholdId, records: &[Vec<u8>]) -> Result<Vec<Envelope>, ReplicaError> {
    let mut out = Vec::with_capacity(records.len());
    for (index, bytes) in records.iter().enumerate() {
        let env = Envelope::decode(bytes).map_err(|error| ReplicaError::Envelope { source_name, index, error })?;
        if env.household != household {
            return Err(ReplicaError::WrongHousehold { source_name, index });
        }
        out.push(env);
    }
    out.sort_by_key(|e| (e.times.wall.unix_millis(), e.id.device().as_u128(), e.id.seq().get()));
    Ok(out)
}

impl DriverReplica {
    /// Builds the replica of `household` as the driver device `device` holds it. `own` are the driver's own encoded records (any
    /// order); `feeds` is what the last sync read; `now` is the clock the views read.
    pub fn from_feeds(device: DeviceId, household: HouseholdId, own: &[Vec<u8>], feeds: &Feeds, now: Timestamp) -> Result<Self, ReplicaError> {
        let own = decode_all("own records", household, own)?;
        let pay_book = decode_all("pay-book", household, &feeds.pay_book)?;
        let workflow = decode_all("workflow", household, &feeds.workflow)?;
        let driver_feed = decode_all("driver-feed", household, &feeds.driver_feed)?;
        let owner = [&pay_book, &driver_feed, &workflow].into_iter().flatten().map(|e| e.id.device()).find(|d| *d != device);
        let mut replica = Self { built: true, now_ms: now.unix_millis(), household: Some(household), device: Some(device), owner, ..Self::default() };
        let records = Records { own: &own, pay_book: &pay_book, workflow: &workflow, driver_feed: &driver_feed, feeds };
        fold_duty::fold(&mut replica, &records);
        fold_money::fold(&mut replica, &records);
        Ok(replica)
    }
}
