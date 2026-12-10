//! Owner unit: md-p58-sim
//! The properties of PLAN 4.4 as named checks over a household and its model. `check_cheap` reads only what the devices hold (after every
//! operation); `check_full` first brings every online device to a quiet state, then asks the server (isolation, money, convergence).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use md_client::ClientError;
use md_records::envelope::Envelope;
use md_types::ids::HouseholdId;
use serde_json::Value;

use super::book::PropBook;
use super::world::{Call, Env, Hh, call, is_auth};
use crate::checks::{ProbeOutcome, ProbeResult};
use crate::loadsim::probe_foreign;
use crate::sim::{SimError, envelopes_of, hex32_runs, hex_of, household_path, pay_rows};

/// Decodes a device's own chain and says what is wrong with it, if anything: a gap, a fork, a second device's record, a field going down.
/// Returns (what is wrong with the chain's shape for SP5, what is wrong with its monotonic order for SP8).
pub fn chain_fault(records: &[Vec<u8>], device: md_types::ids::DeviceId, restart_marks: &[u64]) -> (Option<String>, Option<String>) {
    let mut last_elapsed: Option<u64> = None;
    let mut last_lamport = 0u64;
    for (i, bytes) in records.iter().enumerate() {
        let Ok(env) = Envelope::decode(bytes) else { return (Some(format!("record {} does not decode", i + 1)), None) };
        if env.id.device() != device {
            return (Some(format!("record {} is from another device", i + 1)), None);
        }
        if env.id.seq().get() != i as u64 + 1 {
            return (Some(format!("record {} has sequence {} (a gap or a fork)", i + 1, env.id.seq().get())), None);
        }
        if env.lamport < last_lamport {
            return (Some(format!("record {}: the logical clock went back ({} after {last_lamport})", i + 1, env.lamport)), None);
        }
        last_lamport = env.lamport;
        // The monotonic field is checked inside each stretch between restarts: a restart opens a new boot of the simulated device.
        if restart_marks.contains(&(i as u64)) {
            last_elapsed = None;
        }
        let e = env.times.elapsed_realtime_ms;
        if let Some(prev) = last_elapsed
            && e < prev
        {
            return (None, Some(format!("record {}: the monotonic field went back ({e} ms after {prev} ms)", i + 1)));
        }
        last_elapsed = Some(e);
    }
    (None, None)
}

impl Hh {
    /// After every operation: the chains the devices hold are whole, each driver holds what the model says it wrote, and nothing the
    /// operation did to one driver shows on another (SP5, SP6, SP8).
    pub fn check_cheap(&mut self, book: &mut PropBook) {
        let index = self.index;
        if let Some(owner) = &self.owner
            && let Ok(me) = owner.sim.device_id()
            && let Ok(records) = owner.sim.device().records_of(me)
        {
            let (fault, order) = chain_fault(&records, me, &[]);
            book.check("SP5", fault.is_none(), || format!("h{index} owner chain: {}", fault.clone().unwrap_or_default()));
            book.check("SP8", order.is_none(), || format!("h{index} owner chain: {}", order.clone().unwrap_or_default()));
        }
        for slot in &self.drivers {
            match slot.sim.device().records_of(slot.device) {
                Ok(records) => {
                    let (fault, order) = chain_fault(&records, slot.device, &slot.restart_marks);
                    book.check("SP5", fault.is_none(), || format!("{} chain: {}", slot.who, fault.clone().unwrap_or_default()));
                    book.check("SP8", order.is_none(), || format!("{} chain: {}", slot.who, order.clone().unwrap_or_default()));
                    book.check("SP6", records.len() as u64 == slot.written, || {
                        format!("{} holds {} records, the model says it wrote {} (an operation on another device changed this one, or a write was lost)", slot.who, records.len(), slot.written)
                    });
                    // SP8: the monotonic field orders the device's own records whatever its wall clock says (checked in `chain_fault`);
                    // the wall time of a record may disagree with the server's by the device's offset, and that is only counted.
                    if slot.offset_ms.abs() >= 120_000 {
                        book.observe("SP8", || format!("{}: wall clock {} s away from the server's; records carry its time, the monotonic field orders them", slot.who, slot.offset_ms / 1000));
                    }
                }
                Err(e) => book.fail("SP5", format!("{} chain unreadable: {e}", slot.who)),
            }
        }
        let on_duty = self.drivers.iter().filter(|d| d.on_duty).count();
        if on_duty >= 2 && on_duty > self.max_on_duty {
            self.max_on_duty = on_duty;
            book.observe("SP10", || format!("h{index}: {on_duty} drivers on duty at once (no DEFINITION row says what should happen)"));
        }
    }

    /// Brings every online device to rest: drivers upload, the owner syncs until a round moves nothing. Returns false when the server did not answer.
    pub fn quiesce(&mut self, env: &Env) -> bool {
        let mut ok = true;
        for slot in &mut self.drivers {
            if slot.link.is_offline() || slot.stale {
                continue;
            }
            let link = slot.link.clone();
            match call(env, &link, || slot.sim.upload()) {
                Call::Ok(_) => {}
                Call::Refused(e) if is_auth(&e) => slot.stale = true,
                Call::Refused(_) | Call::Offline | Call::Down(_) => ok = false,
            }
        }
        if self.owner_stale {
            return ok;
        }
        if let Some(owner) = self.owner.as_mut() {
            let link = owner.link.clone();
            for _ in 0..8 {
                match call(env, &link, || owner.sim.sync()) {
                    Call::Ok(r) if r.uploaded == 0 && r.pulled == 0 => break,
                    Call::Ok(_) => {}
                    Call::Refused(e) if is_auth(&e) => {
                        self.owner_stale = true;
                        break;
                    }
                    Call::Refused(_) | Call::Offline | Call::Down(_) => {
                        ok = false;
                        break;
                    }
                }
            }
        }
        ok
    }

    /// Every id of this household and its devices, for the leak search of other households.
    pub fn ids(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(h) = self.id {
            out.push(hex_of(h.as_u128()));
        }
        if let Some(o) = &self.owner
            && let Ok(d) = o.sim.device_id()
        {
            out.push(hex_of(d.as_u128()));
        }
        out.extend(self.drivers.iter().map(|s| hex_of(s.device.as_u128())));
        out
    }

    /// SP1 for this household: tokens of the owner and of each online driver on `foreign`'s paths, the answers searched for foreign ids,
    /// and what a driver reads of the household's records.
    pub fn check_isolation(&mut self, env: &Env, book: &mut PropBook, foreign: HouseholdId, others: &HashMap<String, usize>) {
        let index = self.index;
        let Some(household) = self.id else { return };
        let mut probes: Vec<ProbeResult> = Vec::new();
        let mut leaks: Vec<String> = Vec::new();
        let scan = |who: &str, answer: &Value, route: &str, leaks: &mut Vec<String>| {
            for run in hex32_runs(&answer.to_string()) {
                if others.get(&run).is_some_and(|h| *h != index) {
                    leaks.push(format!("{who} {route}: an id of household {} in the answer", others.get(&run).copied().unwrap_or(0)));
                }
            }
            if let Ok(envs) = envelopes_of(answer) {
                for e in envs.iter().filter(|e| e.household != household) {
                    leaks.push(format!("{who} {route}: a record of household {}", hex_of(e.household.as_u128())));
                }
            }
        };
        if let Some(o) = self.owner.as_mut()
            && !o.link.is_offline()
        {
            probes.extend(probe_foreign(o.sim.device_mut(), index, "owner", foreign));
            for route in ["pay-book", "workflow", "outbox"] {
                if let Ok(answer) = o.sim.device_mut().get_json(&household_path(household, route)) {
                    scan("owner", &answer, route, &mut leaks);
                }
            }
        }
        let own: BTreeSet<_> = self.drivers.iter().map(|d| d.device).collect();
        let owner_dev = self.owner.as_ref().and_then(|o| o.sim.device_id().ok());
        for slot in &mut self.drivers {
            if slot.link.is_offline() || slot.stale {
                continue;
            }
            probes.extend(probe_foreign(slot.sim.device_mut(), index, &slot.who, foreign));
            for route in ["pay-book", "workflow", "outbox"] {
                if let Ok(answer) = slot.sim.device_mut().get_json(&household_path(household, route)) {
                    scan(&slot.who, &answer, route, &mut leaks);
                }
            }
            // A driver reads only their own data: what the records route gives a driver is its own chain and the owner's, never another driver's.
            match slot.sim.device_mut().get_json(&household_path(household, "records")) {
                Ok(answer) => {
                    if let Ok(envs) = envelopes_of(&answer) {
                        let seen_other: Vec<String> = envs
                            .iter()
                            .map(|e| e.id.device())
                            .filter(|d| *d != slot.device && Some(*d) != owner_dev && own.contains(d))
                            .map(|d| hex_of(d.as_u128()))
                            .collect::<BTreeSet<_>>()
                            .into_iter()
                            .collect();
                        let who = slot.who.clone();
                        book.check("SP1", seen_other.is_empty(), || format!("{who} read the records of another driver ({})", seen_other.join(", ")));
                    }
                }
                Err(ClientError::Status(401 | 403 | 404)) => {}
                Err(_) => {}
            }
        }
        for p in &probes {
            let ok = matches!(p.outcome, ProbeOutcome::Denied(_));
            let inconclusive = matches!(p.outcome, ProbeOutcome::Inconclusive(_));
            if inconclusive {
                // A probe that got no answer proves nothing; it is counted, not failed (a fault or a restart may have eaten it).
                book.observe("SP1", || format!("h{index} {} {}: no verdict ({:?})", p.who, p.route, p.outcome));
            } else {
                book.check("SP1", ok, || format!("h{index} {} read {} of another household: {:?}", p.who, p.route, p.outcome));
            }
        }
        for l in &leaks {
            book.fail("SP1", format!("h{index}: {l}"));
        }
        if leaks.is_empty() {
            book.check("SP1", true, String::new);
        }
        let _ = env;
    }

    /// SP2, SP3 and the server side of SP5 and SP6, after `quiesce`.
    pub fn check_server(&mut self, env: &Env, book: &mut PropBook) {
        let index = self.index;
        let Some(household) = self.id else { return };
        if self.owner_stale {
            return;
        }
        let Some(owner) = self.owner.as_mut() else { return };
        if owner.link.is_offline() {
            return;
        }
        // SP2: the pay book as the server lists it.
        let rows = match owner.sim.device_mut().get_json(&household_path(household, "pay-book")).map_err(SimError::client).and_then(|a| envelopes_of(&a)) {
            Ok(envs) => Some(pay_rows(&envs)),
            Err(e) if e.is_unavailable() => None,
            Err(e) if env.server.can_travel() && is_auth(&e) => {
                // The clock moved past the refresh token's life (30 days, routes.rs:1452): the session is over and the app would ask for a new sign-in.
                self.owner_stale = true;
                book.observe("SP8", || format!("h{index} the owner's session ended after the server clock moved on (the refresh token lives 30 days); the household takes no more owner operations"));
                return;
            }
            Err(e) => {
                book.fail("SP2", format!("h{index} the pay book does not read: {e}"));
                None
            }
        };
        if let Some(rows) = rows {
            let unbalanced: Vec<String> = rows.iter().filter(|r| r.imbalance() != 0).map(|r| format!("{:032x} is out by {}", r.id.as_u128(), r.imbalance())).collect();
            book.check("SP2", unbalanced.is_empty(), || format!("h{index} the ledger does not sum to zero: {}", unbalanced.join("; ")));
            if self.model.uncertain_money == 0 {
                let mut net: BTreeMap<u8, i64> = BTreeMap::new();
                for r in &rows {
                    for (account, side, minor) in &r.entries {
                        *net.entry(*account).or_default() += if *side == 1 { *minor } else { -*minor };
                    }
                }
                let payable = net.get(&md_owner::replica::ACCT_WAGES_PAYABLE).copied().unwrap_or(0);
                let want = self.model.wages_payable;
                book.check("SP2", payable == want, || format!("h{index} the drivers' wages payable is {payable} on the server and {want} in the model (paisa)"));
                let (have_rows, want_rows) = (rows.len() as u64, self.model.pay_rows);
                book.check("SP2", have_rows == want_rows, || format!("h{index} the pay book lists {have_rows} transactions, the model expects {want_rows}"));
                // Every confirmed deduction is one row on the deductions-recovered account, and every withdrawal of one is its reversal: one more.
                let deduction_rows = rows.iter().filter(|r| r.entries.iter().any(|(account, _, _)| *account == md_owner::replica::ACCT_DEDUCTIONS_RECOVERED)).count();
                let expected = self.model.deductions.len() + self.model.withdrawn.len();
                book.check("SP2", deduction_rows == expected, || format!("h{index} {deduction_rows} deduction rows on the server, the model expects {expected} ({} confirmed, {} withdrawn)", self.model.deductions.len(), self.model.withdrawn.len()));
            } else {
                book.observe("SP2", || format!("h{index}: {} owner commands ended with the network down; the exact money comparison waits", self.model.uncertain_money));
            }
            // The owner's own chain lists the same transactions the server does (the owner replica and the server agree).
            if let Ok(me) = owner.sim.device_id()
                && let Ok(records) = owner.sim.device().records_of(me)
            {
                let own: BTreeSet<u128> = records.iter().filter_map(|b| Envelope::decode(b).ok()).flat_map(|e| pay_rows(&[e])).map(|r| r.id.as_u128()).collect();
                let server: BTreeSet<u128> = rows.iter().map(|r| r.id.as_u128()).collect();
                book.check("SP2", own == server, || format!("h{index} the owner holds {} pay transactions, the server's pay book lists {}", own.len(), server.len()));
            }
            // Net pay as each driver sees it: the same list of transactions, read with the driver's token.
            let server_ids: BTreeSet<u128> = rows.iter().map(|r| r.id.as_u128()).collect();
            for slot in &mut self.drivers {
                if slot.link.is_offline() || slot.stale {
                    continue;
                }
                if let Ok(answer) = slot.sim.device_mut().get_json(&household_path(household, "pay-book"))
                    && let Ok(envs) = envelopes_of(&answer)
                {
                    let theirs: BTreeSet<u128> = pay_rows(&envs).iter().map(|r| r.id.as_u128()).collect();
                    let who = slot.who.clone();
                    book.check("SP2", theirs == server_ids, || format!("{who} reads {} pay transactions, the owner {}", theirs.len(), server_ids.len()));
                }
            }
        }
        // SP3: what the owner holds against the server's tree size, and each driver's own chain against what the owner holds of it.
        let mut held: u64 = 0;
        let mut per_device: BTreeMap<md_types::ids::DeviceId, u64> = BTreeMap::new();
        if let Ok(devices) = owner.sim.device().known_devices() {
            for d in devices {
                let n = owner.sim.device().records_of(d).map(|r| r.len() as u64).unwrap_or(0);
                held += n;
                per_device.insert(d, n);
            }
        }
        match owner.sim.device_mut().get_json(&household_path(household, "tree-head")) {
            Ok(head) => match head.get("size").and_then(Value::as_u64) {
                Some(size) => book.check("SP3", size == held, || format!("h{index} the owner holds {held} records, the server {size}")),
                None => book.fail("SP3", format!("h{index} the tree head has no size")),
            },
            Err(ClientError::Transport(_) | ClientError::Status(500..=599)) => {}
            Err(ClientError::Status(401 | 403)) if env.server.can_travel() => {
                self.owner_stale = true;
                return;
            }
            Err(e) => book.fail("SP3", format!("h{index} the tree head: {e}")),
        }
        for slot in &self.drivers {
            if slot.link.is_offline() || slot.stale {
                continue;
            }
            let at_owner = per_device.get(&slot.device).copied().unwrap_or(0);
            let accepted = slot.sim.device().uploaded_seq();
            let (written, who) = (slot.written, slot.who.clone());
            book.check("SP3", at_owner == written && accepted == written, || format!("{who}: wrote {written}, the server accepted {accepted}, the owner holds {at_owner}"));
            book.check("SP6", at_owner == written, || format!("{who}: the owner holds {at_owner} records attributed to it, it wrote {written}"));
        }
        let broken: Vec<String> = owner.sim.replica().chain_ok.iter().filter(|(_, ok)| !**ok).map(|(d, _)| hex_of(d.as_u128())).collect();
        book.check("SP5", broken.is_empty(), || format!("h{index} the owner's replica sees a broken chain on {}", broken.join(", ")));
        let _ = env;
    }
}
