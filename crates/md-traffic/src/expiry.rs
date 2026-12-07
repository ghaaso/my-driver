//! Owner unit: md-traffic
//! Traffic item types and expiry (TRAF-001, TRAF-004). Default path only (P37-1 at risk): the item shape is ours, the source is the fleet.

use md_types::geometry::{LatLon, Metres};
use md_types::time::{Minutes, TimeError, Timestamp};

/// A road edge of the road pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EdgeId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrafficKind {
    Closure,
    Jam,
    Accident,
    Protest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemLocation {
    Point(LatLon),
    Area(LatLon, Metres),
    Edge(EdgeId),
    CityOnly,
}

/// One stored traffic item. It holds no household, driver or car id (TRAF-005).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrafficItem {
    pub kind: TrafficKind,
    pub location: ItemLocation,
    pub city: String,
    pub at: Timestamp,
    pub expires_at: Option<Timestamp>,
    pub source: String,
}

/// Expiry when the source gives none: 3 hours after the item's time.
pub const DEFAULT_LIFETIME: Minutes = Minutes::new(180);

impl TrafficItem {
    pub fn effective_expiry(&self) -> Result<Timestamp, TimeError> {
        match self.expires_at {
            Some(t) => Ok(t),
            None => self.at.checked_add(DEFAULT_LIFETIME),
        }
    }

    /// Expired at `now` (read from the Clock port); an expiry that overflows counts as expired.
    pub fn is_expired(&self, now: Timestamp) -> bool {
        self.effective_expiry().map_or(true, |e| now >= e)
    }
}

/// Items still deliverable at `now`.
pub fn live_items(items: &[TrafficItem], now: Timestamp) -> Vec<&TrafficItem> {
    items.iter().filter(|i| !i.is_expired(now)).collect()
}
