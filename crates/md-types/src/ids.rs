//! Owner unit: md-skeleton
//! Id newtypes (AD-6): 128-bit household, device and event ids, the per-device sequence number and the record id.

macro_rules! id128 {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u128);

        impl $name {
            pub const fn from_u128(value: u128) -> Self {
                Self(value)
            }

            pub const fn as_u128(self) -> u128 {
                self.0
            }
        }
    };
}

id128!(
    /// A household, the tenant of every record.
    HouseholdId
);
id128!(
    /// One enrolled device; a new phone gets a new id.
    DeviceId
);
id128!(
    /// The 128-bit id of one event, made on the device.
    EventId
);

/// The position of a record in its device's own chain, starting at 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Seq(u64);

impl Seq {
    pub const FIRST: Seq = Seq(1);

    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0
    }

    /// The next sequence number, or `None` past `u64::MAX`.
    pub fn next(self) -> Option<Seq> {
        self.0.checked_add(1).map(Seq)
    }
}

/// `(device_id, seq)`: the identity of a record and the key of idempotent apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RecordId(DeviceId, Seq);

impl RecordId {
    pub const fn new(device: DeviceId, seq: Seq) -> Self {
        Self(device, seq)
    }

    pub const fn device(self) -> DeviceId {
        self.0
    }

    pub const fn seq(self) -> Seq {
        self.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seq_next_stops_at_the_end() {
        assert_eq!(Seq::FIRST.next(), Some(Seq::new(2)));
        assert_eq!(Seq::new(u64::MAX).next(), None);
    }

    #[test]
    fn record_ids_order_by_device_then_seq() {
        let a = RecordId::new(DeviceId::from_u128(1), Seq::new(9));
        let b = RecordId::new(DeviceId::from_u128(2), Seq::new(1));
        assert!(a < b);
        assert_eq!((a.device().as_u128(), a.seq().get()), (1, 9));
    }
}
