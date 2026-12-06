//! Owner unit: md-c-records
//! The projection trait: a read model rebuilt by replaying records. Replay has no side effects and
//! `apply` is idempotent on the record id `(device_id, seq)`.

use crate::envelope::Envelope;

/// What `apply` did with a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applied {
    New,
    /// The record id was already applied; nothing changed.
    Duplicate,
}

pub trait Projection {
    type Error;

    /// Applies one record; a second call with the same record id returns `Applied::Duplicate` and changes nothing.
    fn apply(&mut self, record: &Envelope) -> Result<Applied, Self::Error>;
}

/// Replays `records` into `projection`, counting the new ones.
pub fn replay<'a, P: Projection>(
    projection: &mut P,
    records: impl IntoIterator<Item = &'a Envelope>,
) -> Result<usize, P::Error> {
    let mut new = 0;
    for record in records {
        if projection.apply(record)? == Applied::New {
            new += 1;
        }
    }
    Ok(new)
}
