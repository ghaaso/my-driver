//! Owner unit: md-skeleton
//! The one shared constants table of distance and accuracy thresholds (WF-27). The device (arrival gate)
//! and the record logic (is a stamped fix accurate enough) both read it; nothing else holds these numbers.

use crate::geometry::Metres;

/// Distance and accuracy thresholds. Public fields so a test can build a changed table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thresholds {
    /// A fix is accurate enough when its accuracy radius is at most this.
    pub arrival_accuracy_max: Metres,
    /// The arrival gate only warns when the fix is farther than this from the pin.
    pub arrival_distance_min: Metres,
}

/// The table in force. EMS kept 100 m and 250 m in sync "only by a comment" (WORKFLOW.md section 1.8); here there is one copy.
pub const THRESHOLDS: Thresholds = Thresholds {
    arrival_accuracy_max: Metres::new(100),
    arrival_distance_min: Metres::new(250),
};

impl Thresholds {
    /// True when a fix with this accuracy radius meets the accept threshold (inclusive).
    pub const fn accuracy_acceptable(&self, accuracy: Metres) -> bool {
        accuracy.get() <= self.arrival_accuracy_max.get()
    }

    /// True when "I have arrived" should warn (never block): the fix is accurate enough to judge
    /// and farther from the pin than the minimum distance (exclusive).
    pub const fn arrival_gate_warns(&self, accuracy: Metres, distance_from_pin: Metres) -> bool {
        self.accuracy_acceptable(accuracy) && distance_from_pin.get() > self.arrival_distance_min.get()
    }
}
