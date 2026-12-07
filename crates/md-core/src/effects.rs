//! Owner unit: md-core-session
//! Module `effects` of md-core: what the core asks the shell to do, as plain values. The core performs none of them itself.

use md_types::ids::RecordId;
use md_types::time::Timestamp;

/// One thing for the shell to carry out (through its own ports) after a core call returns.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Effect {
    /// A new local record to send to the server; `queued_at` is read from the `Clock` port.
    Upload {
        id: RecordId,
        bytes: Vec<u8>,
        queued_at: Timestamp,
    },
}
