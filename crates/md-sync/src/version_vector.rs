//! Owner unit: md-sync
//! Module `version_vector` of md-sync: per-device highest contiguous sequence a replica holds, and what one side lacks of the other.

use std::collections::BTreeMap;

use md_types::ids::{DeviceId, RecordId, Seq};

/// A gap one replica can fill for another: `device` records `from..=to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub device: DeviceId,
    pub from: Seq,
    pub to: Seq,
}

/// Highest contiguous seq per device (a chain has no holes, so this names the whole set of ids held).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VersionVector(BTreeMap<DeviceId, Seq>);

impl VersionVector {
    pub fn get(&self, device: DeviceId) -> Option<Seq> {
        self.0.get(&device).copied()
    }

    /// Records `id` only when it directly extends the chain (or starts it); returns whether it did.
    pub fn observe(&mut self, id: RecordId) -> bool {
        let expected = match self.get(id.device()) {
            None => Some(Seq::FIRST),
            Some(s) => s.next(),
        };
        let ok = expected == Some(id.seq());
        if ok {
            self.0.insert(id.device(), id.seq());
        }
        ok
    }

    /// Pointwise maximum (the union of two replicas' ids).
    pub fn merge(&mut self, other: &VersionVector) {
        for (d, s) in &other.0 {
            let e = self.0.entry(*d).or_insert(*s);
            if *s > *e {
                *e = *s;
            }
        }
    }

    /// What `other` holds beyond this vector, per device.
    pub fn missing_of(&self, other: &VersionVector) -> Vec<Range> {
        other
            .0
            .iter()
            .filter_map(|(d, to)| {
                let from = match self.get(*d) {
                    None => Seq::FIRST,
                    Some(s) => s.next()?,
                };
                (from <= *to).then_some(Range { device: *d, from, to: *to })
            })
            .collect()
    }
}
