//! Owner unit: md-x-core-pay
//! Module `x_pay` of md-ffi: the export of md-core's pay-book write (PAY-006). The owner device posts one ledger transaction
//! as a signed pay-book record through the session (an upload is queued). Inputs are untrusted: ids are 16 bytes, entry
//! codes and amounts are range-checked by md-core, a bad value is `FfiError`, never a panic. The other pay actions take
//! domain structs (`Statement`, `PayInput`) that have no flat form here yet; they stay md-core calls.

// An export takes the session, key store, actor, times and the transaction's own parts, as the shell passes them.
#![allow(clippy::too_many_arguments)]

use std::sync::Arc;

use md_core::x_pay as xp;
use md_records::envelope::TimeFields;
use md_types::ids::{DeviceId, EventId};
use md_types::time::Timestamp;

use crate::bindings::{FfiActor, FfiTimes, Session, actor, core_err, id128, lock};
use crate::bridge::{SecureKeyStoreBridge, SecureKeyStoreFfi};
use crate::errors::{FfiError, guard};

/// One entry of a posted transaction: the account code (see md-ledger `x_record_kinds_2`), the side (0 debit, 1 credit) and the amount in minor units.
#[derive(uniffi::Record)]
pub struct FfiPayEntry {
    pub account: u8,
    pub side: u8,
    pub minor: i64,
}

#[uniffi::export]
impl Session {
    /// Owner: posts one ledger transaction for `driver` (a device id) as the next pay-book record; `true` when it was new.
    pub fn write_pay_transaction(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, driver: Vec<u8>, id: Vec<u8>, occurred_unix_ms: i64, entries: Vec<FfiPayEntry>, note: String) -> Result<bool, FfiError> {
        guard(|| {
            let a = actor(&actor_of)?;
            let times = TimeFields { elapsed_realtime_ms: times.elapsed_realtime_ms, boot_id: id128(&times.boot_id)?, wall: Timestamp::from_unix_millis(times.wall_unix_ms), gnss: None, last_anchor: None };
            let driver = xp::driver_ref(DeviceId::from_u128(id128(&driver)?));
            let parts: Vec<(u8, u8, i64)> = entries.iter().map(|e| (e.account, e.side, e.minor)).collect();
            let tx = xp::plain_transaction(&a, driver, EventId::from_u128(id128(&id)?), Timestamp::from_unix_millis(occurred_unix_ms), &parts, &note).map_err(core_err)?;
            let bytes = {
                let core = lock(&self.core.0);
                xp::build_post_transaction(&a, core.store(), &SecureKeyStoreBridge::new(keys), times, driver, &tx).map_err(core_err)?
            };
            self.apply(bytes)
        })
    }
}
