//! Owner unit: md-p58-sim
//! The executor: one `Op` applied to a household. Every operation checks its precondition against the household as it is (an op whose
//! precondition does not hold is skipped and counted), arms its fault on the device that sends first, does the work through the real
//! `OwnerSim` / `DriverSim` calls, updates the reference model by independent arithmetic, and records what happened. An operation whose
//! route or writer does not exist is NOT-IMPLEMENTED, never faked.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use md_types::ids::{EventId, HouseholdId};
use serde_json::{Value, json};

use super::book::{OpStat, PropBook, not_implemented_reason};
use super::faults::{Fault, Link};
use super::ops::{Op, OpKind};
use super::rng::SplitMix64;
use super::world::{Call, DEDUCTION_RUPEES, Env, Hh, PAISA, call, fix_json, is_auth};
use crate::file_key_store::FileKeyStore;
use crate::sim::{hex_of, household_path, now_ms};

/// How an operation ended.
#[derive(Debug)]
pub enum Out {
    Done,
    /// The product refused, as the rules say it must.
    Refused,
    Skipped(&'static str),
    Deferred,
    NotImplemented,
    NotRun,
    /// The product did what the rules say it must not (the property that names it, and the evidence).
    Broke(&'static str, String),
}

/// What the runner shares with the executor besides the household.
pub struct Run<'a> {
    pub env: &'a Env,
    pub book: &'a mut PropBook,
    pub stats: &'a mut BTreeMap<&'static str, OpStat>,
    /// The other households (foreign id to probe, and every id that must not leak into this household's answers).
    pub foreign: Option<HouseholdId>,
    pub others: &'a HashMap<String, usize>,
    pub op_index: usize,
}

const NO_MORE_DRIVERS: usize = 3;

impl Hh {
    fn pick_driver(&self, d: u8) -> Option<usize> {
        let live: Vec<usize> = (0..self.drivers.len()).filter(|i| self.drivers.get(*i).is_some_and(|s| !s.stale)).collect();
        live.get(usize::from(d) % live.len().max(1)).copied()
    }

    /// The link whose first request carries the operation's fault.
    fn actor_link(&self, kind: OpKind) -> Option<Arc<Link>> {
        let driver = |d: u8| self.pick_driver(d).and_then(|i| self.drivers.get(i)).map(|s| s.link.clone());
        match kind {
            OpKind::DutyStart { driver: d, .. }
            | OpKind::DutyFixes { driver: d, .. }
            | OpKind::Stop { driver: d, .. }
            | OpKind::TripTwice { driver: d }
            | OpKind::ChecklistAnswer { driver: d, .. }
            | OpKind::ChecklistFinish { driver: d }
            | OpKind::ErrandMove { driver: d, .. }
            | OpKind::DriverUpload { driver: d }
            | OpKind::LateSync { driver: d } => driver(d),
            _ => self.owner.as_ref().map(|o| o.link.clone()),
        }
    }

    /// Applies `op`; counts it; checks the cheap properties. Returns false when nothing was done (skipped, not implemented, not run), so the
    /// caller need not ask the server again.
    pub fn apply(&mut self, run: &mut Run<'_>, op: &Op, rng: &mut SplitMix64) -> bool {
        run.book.at_op = run.op_index;
        let name = op.kind.name();
        let link = self.actor_link(op.kind);
        if let (Some(link), Some(fault)) = (&link, op.fault) {
            link.arm(fault);
        }
        let out = if self.setup_error.is_some() { Out::Skipped("setup failed") } else { self.run_kind(run, op.kind, rng) };
        if let Some(link) = &link {
            link.disarm();
        }
        let touched = !matches!(out, Out::Skipped(_) | Out::NotImplemented | Out::NotRun);
        let stat = run.stats.entry(name).or_default();
        match out {
            Out::Done => stat.run += 1,
            Out::Refused => stat.refused_as_expected += 1,
            Out::Skipped(why) => {
                stat.skipped += 1;
                if why != "no such device" && why != "setup failed" && why != "needs a driver" {
                    run.book.observe("OPX", || format!("{name} skipped: {why}"));
                }
            }
            Out::Deferred => stat.deferred += 1,
            Out::NotImplemented => stat.not_implemented += 1,
            Out::NotRun => stat.not_run += 1,
            Out::Broke(prop, text) => {
                stat.broke_rule += 1;
                let index = self.index;
                run.book.fail(prop, format!("h{index} {name}: {text}"));
            }
        }
        // A device that was sent offline for N operations comes back after them.
        for slot in &mut self.drivers {
            if slot.offline_left > 0 && !matches!(op.kind, OpKind::GoOffline { .. }) {
                slot.offline_left -= 1;
                if slot.offline_left == 0 {
                    slot.link.set_offline(false);
                }
            }
        }
        self.check_cheap(run.book);
        touched
    }

    fn run_kind(&mut self, run: &mut Run<'_>, kind: OpKind, rng: &mut SplitMix64) -> Out {
        let env = run.env;
        if not_implemented_reason(kind.name()).is_some() {
            return Out::NotImplemented;
        }
        if self.owner.is_none() {
            return Out::Skipped("no such device");
        }
        if self.owner_stale && !matches!(kind, OpKind::DutyStart { .. } | OpKind::DutyFixes { .. } | OpKind::Stop { .. } | OpKind::Advance { .. } | OpKind::ClockOffset { .. } | OpKind::ClockJump { .. } | OpKind::GoOffline { .. } | OpKind::DeviceRestart { .. }) {
            return Out::Skipped("the owner session ended");
        }
        match kind {
            // ---- pairing
            OpKind::MakeInvite => match self.make_invite(env) {
                Ok(_) => Out::Done,
                Err(_) => Out::Deferred,
            },
            OpKind::JoinExtra => {
                if self.drivers.len() >= NO_MORE_DRIVERS {
                    return Out::Skipped("the household has three drivers");
                }
                let name = format!("driver{}", self.drivers.len());
                match self.join_new(env, run.book, &name) {
                    Ok(_) => Out::Done,
                    Err(e) if e.contains("did not answer") => Out::Deferred,
                    Err(e) if env.server.can_travel() && (e.contains("status 401") || e.contains("status 403")) => {
                        self.owner_stale = true;
                        Out::Skipped("the owner session ended")
                    }
                    Err(e) => Out::Broke("SP7", format!("a valid invite did not enrol a driver: {e}")),
                }
            }
            OpKind::JoinUsed => {
                let Some(code) = self.model.used_code.clone() else { return Out::Skipped("no invite has been used yet") };
                self.stray_join(run, &code, "a used invite code enrolled a second device (single use)")
            }
            OpKind::JoinExpired => {
                if !env.server.can_travel() {
                    return Out::NotRun;
                }
                let Ok(code) = self.make_invite(env) else { return Out::Deferred };
                env.server.advance(11 * 60_000);
                self.stray_join(run, &code, "an invite older than 10 minutes enrolled a device")
            }
            OpKind::JoinWrong { tries } => self.join_wrong(run, tries),
            OpKind::ApproveProfiles => {
                if self.drivers.iter().all(|d| d.accepted) {
                    return Out::Skipped("every joined driver is accepted");
                }
                match self.accept_pending(env, run.book) {
                    Ok(()) => Out::Done,
                    Err(e) if e.contains("did not answer") => Out::Deferred,
                    Err(e) if env.server.can_travel() && (e.contains("status 401") || e.contains("status 403")) => {
                        self.owner_stale = true;
                        Out::Skipped("the owner session ended")
                    }
                    Err(e) => Out::Broke("SP7", format!("the owner could not accept a pending profile: {e}")),
                }
            }
            // ---- duty and location
            OpKind::DutyStart { driver, mock, accuracy } => self.duty_start(run, driver, mock, accuracy),
            OpKind::DutyFixes { driver, count, accuracy, mock } => {
                let Some(i) = self.pick_driver(driver) else { return Out::Skipped("needs a driver") };
                let Some(slot) = self.drivers.get_mut(i) else { return Out::Skipped("needs a driver") };
                if !slot.on_duty {
                    return Out::Skipped("the driver is not on duty");
                }
                let mut refused = 0u32;
                for n in 0..count {
                    let fix = fix_json(247_000_000 + i32::from(n) * 900, 673_000_000 + i32::from(n) * 900, accuracy, mock);
                    match slot.driver_write(env, "write_duty_event", &json!({ "fix": fix })) {
                        Ok(()) => {}
                        Err(_) => refused += 1,
                    }
                }
                self.finish_write(run, i, refused == u32::from(count))
            }
            OpKind::Stop { driver, minutes } => {
                let Some(i) = self.pick_driver(driver) else { return Out::Skipped("needs a driver") };
                let Some(slot) = self.drivers.get_mut(i) else { return Out::Skipped("needs a driver") };
                if !slot.on_duty {
                    return Out::Skipped("the driver is not on duty");
                }
                slot.errand_next += 1;
                let at = slot.last_at.max(env.server.now_ms() + slot.offset_ms);
                let stop_start = u64::try_from(at - slot.started_ms - i64::from(minutes) * 60_000).unwrap_or(0);
                let trail = json!([fix_json(247_250_000, 673_250_000, 9, false), fix_json(247_250_900, 673_250_900, 10, false)]);
                let before = slot.written;
                let args = json!({ "trip": format!("trip-{}", slot.errand_next), "trail": trail, "stop_start_elapsed_ms": stop_start });
                let refused = slot.driver_write(env, "write_parked_fix", &args).is_err();
                let wrote = slot.written > before;
                run.book.observe("SP10", || format!("stop of {minutes} min: the writer {}", if refused { "refused it" } else if wrote { "recorded a parked fix" } else { "recorded nothing" }));
                self.finish_write(run, i, refused)
            }
            OpKind::TripTwice { driver } => {
                let Some(i) = self.pick_driver(driver) else { return Out::Skipped("needs a driver") };
                let Some(slot) = self.drivers.get_mut(i) else { return Out::Skipped("needs a driver") };
                if !slot.on_duty {
                    return Out::Skipped("the driver is not on duty");
                }
                let args = json!({ "position": { "lat_e7": 247_000_000, "lon_e7": 673_000_000 }, "accuracy_m": 8, "is_mock": false });
                let first = slot.written;
                let r = slot.driver_write(env, "write_duty_started", &args);
                let wrote = slot.written > first;
                run.book.observe("SP4", || format!("a second duty start while on duty: {}", if r.is_err() { "the writer refused it" } else if wrote { "a second record was written" } else { "nothing was written" }));
                self.finish_write(run, i, r.is_err())
            }
            // ---- work
            OpKind::ChecklistAnswer { driver, step, replay } => {
                let Some(i) = self.pick_driver(driver) else { return Out::Skipped("needs a driver") };
                let Some(slot) = self.drivers.get_mut(i) else { return Out::Skipped("needs a driver") };
                if !slot.accepted {
                    return Out::Skipped("the driver is not accepted");
                }
                let args = json!({ "instance": format!("chk-{}", slot.instance), "step": step, "kind": 1, "value": 1 });
                let first = slot.driver_write(env, "write_instance_answer", &args);
                if first.is_ok() && replay {
                    let again = slot.driver_write(env, "write_instance_answer", &args);
                    run.book.observe("SP4", || format!("the same checklist answer written twice: the second {}", if again.is_ok() { "was recorded" } else { "was refused" }));
                }
                match first {
                    Ok(()) => self.finish_write(run, i, false),
                    Err(_) => Out::Skipped("the checklist instance is not available to this driver"),
                }
            }
            OpKind::ChecklistFinish { driver } => {
                let Some(i) = self.pick_driver(driver) else { return Out::Skipped("needs a driver") };
                let Some(slot) = self.drivers.get_mut(i) else { return Out::Skipped("needs a driver") };
                if !slot.accepted {
                    return Out::Skipped("the driver is not accepted");
                }
                let args = json!({ "instance": format!("chk-{}", slot.instance) });
                match slot.driver_write(env, "write_instance_finished", &args) {
                    Ok(()) => {
                        slot.instance += 1;
                        self.finish_write(run, i, false)
                    }
                    Err(_) => Out::Skipped("the checklist instance is not available to this driver"),
                }
            }
            OpKind::ErrandRequest => match self.owner_cmd(run, json!({ "cmd": "request_errand", "placeId": format!("place-{}", rng.below(4)) }), false) {
                Ok(_) => {
                    self.model.errand_seen += 1;
                    Out::Done
                }
                Err(out) => out,
            },
            OpKind::ErrandMove { driver, forbidden } => {
                let Some(i) = self.pick_driver(driver) else { return Out::Skipped("needs a driver") };
                let Some(slot) = self.drivers.get_mut(i) else { return Out::Skipped("needs a driver") };
                if !slot.accepted {
                    return Out::Skipped("the driver is not accepted");
                }
                let errand = slot.errand_next;
                let from = slot.errand.get(&errand).copied().unwrap_or(0);
                // The model's own table (WF-22): the moves the product allows, by the rules as written, not by calling them.
                let allowed: &[(u8, u8)] = &[(0, 1), (0, 7), (1, 2), (1, 7), (1, 6), (2, 3), (2, 7), (2, 6), (3, 4), (3, 5), (3, 6), (4, 3), (4, 5), (4, 6)];
                let is_allowed = |a: u8, b: u8| allowed.contains(&(a, b));
                let to = if forbidden {
                    (0..8u8).find(|t| !is_allowed(from, *t) && *t != from).unwrap_or(5)
                } else {
                    allowed.iter().find(|(a, _)| *a == from).map_or(1, |(_, b)| *b)
                };
                let args = json!({ "errand": format!("errand-{errand}"), "state": to });
                let r = slot.driver_write(env, "write_errand_transition", &args);
                match (r.is_ok(), is_allowed(from, to)) {
                    (true, true) => {
                        slot.errand.insert(errand, to);
                        if to >= 5 {
                            slot.errand_next += 1;
                        }
                        self.finish_write(run, i, false)
                    }
                    (false, false) => Out::Refused,
                    (true, false) => Out::Broke("OPX", format!("the forbidden errand move {from} -> {to} was written (WF-22)")),
                    (false, true) => Out::Skipped("the errand is unknown to the driver's workflow book"),
                }
            }
            // ---- money
            OpKind::PostWages { driver, rupees } => {
                let Some(i) = self.pick_driver(driver) else { return Out::Skipped("needs a driver") };
                let device = self.drivers.get(i).map(|s| s.device);
                let Some(device) = device else { return Out::Skipped("needs a driver") };
                let minor = i64::from(rupees) * PAISA;
                let id = crate::sim::id_of_name(&format!("wages-{}-{}-op{}", run.env.seed, self.index, run.op_index)).as_u128();
                let Some(owner) = self.owner.as_mut() else { return Out::Skipped("no such device") };
                let link = owner.link.clone();
                match call(env, &link, || owner.sim.post_wages(device, id, minor, "wages")) {
                    Call::Ok(()) => {
                        self.model.wages_payable += minor;
                        self.model.pay_rows += 1;
                        Out::Done
                    }
                    Call::Refused(e) if is_auth(&e) => {
                        self.owner_stale = true;
                        Out::Skipped("the owner session ended")
                    }
                    Call::Refused(e) => Out::Broke("SP2", format!("wages were refused: {e}")),
                    Call::Offline | Call::Down(_) => {
                        self.model.uncertain_money += 1;
                        Out::Deferred
                    }
                }
            }
            OpKind::Payout { rupees, cash, .. } => {
                let minor = i64::from(rupees) * PAISA;
                let owes = self.model.wages_payable;
                let method = if cash { "cash" } else { "bank" };
                match self.owner_cmd(run, json!({ "cmd": "record_payment", "kind": "payRunPayout", "method": method, "amount": f64::from(rupees), "ref": format!("ref-{}", run.op_index) }), true) {
                    Ok(answer) => {
                        let ok = answer.get("ok") == Some(&Value::Bool(true));
                        let error = answer.get("error").and_then(Value::as_str).unwrap_or("").to_owned();
                        match (ok, owes >= minor, error.as_str()) {
                            (true, true, _) => {
                                self.model.wages_payable -= minor;
                                self.model.pay_rows += 1;
                                Out::Done
                            }
                            (true, false, _) => Out::Broke("SP2", format!("a payout of {rupees} was posted with {} owed (no overdraft, G-13)", owes / PAISA)),
                            (false, false, "insufficient_balance") => Out::Refused,
                            (false, true, "insufficient_balance") => Out::Broke("SP2", format!("a payout of {rupees} was refused as above the balance, the model says {} is owed", owes / PAISA)),
                            (false, _, other) => {
                                run.book.observe("OPX", || format!("record_payment refused with {other:?}"));
                                Out::Skipped("the payment command refused for another reason")
                            }
                        }
                    }
                    Err(out) => out,
                }
            }
            OpKind::ConfirmDeduction { twice, owner } => self.confirm_deduction(run, twice, owner),
            OpKind::WithdrawDeduction => {
                let pick = self.model.deductions.iter().find(|(flag, _)| !self.model.withdrawn.contains(*flag)).map(|(f, d)| (*f, *d));
                let Some((flag, deduction)) = pick else { return Out::Skipped("no confirmed deduction to withdraw") };
                match self.owner_cmd(run, json!({ "cmd": "withdraw_deduction", "entryId": format!("{deduction:032x}"), "reason": "withdrawn" }), true) {
                    Ok(answer) if answer.get("ok") == Some(&Value::Bool(true)) => {
                        self.model.withdrawn.insert(flag);
                        self.model.wages_payable += DEDUCTION_RUPEES * PAISA;
                        self.model.pay_rows += 1;
                        Out::Done
                    }
                    Ok(answer) => {
                        run.book.observe("OPX", || format!("withdraw_deduction refused: {answer}"));
                        Out::Skipped("the withdrawal was refused")
                    }
                    Err(out) => out,
                }
            }
            OpKind::Loan { rupees, instalments, .. } => {
                match self.owner_cmd(run, json!({ "cmd": "record_payment", "kind": "loan", "method": "cash", "amount": f64::from(rupees), "instalments": instalments }), true) {
                    Ok(answer) if answer.get("ok") == Some(&Value::Bool(true)) => {
                        self.model.pay_rows += 1;
                        Out::Done
                    }
                    Ok(answer) => {
                        run.book.observe("OPX", || format!("loan refused: {answer}"));
                        Out::Skipped("the loan was refused")
                    }
                    Err(out) => out,
                }
            }
            OpKind::Repay { rupees, .. } => match self.owner_cmd(run, json!({ "cmd": "record_payment", "kind": "driverRepayment", "method": "cash", "amount": f64::from(rupees) }), true) {
                Ok(answer) if answer.get("ok") == Some(&Value::Bool(true)) => {
                    self.model.pay_rows += 1;
                    Out::Done
                }
                Ok(answer) => {
                    run.book.observe("OPX", || format!("repayment refused: {answer}"));
                    Out::Skipped("the repayment was refused")
                }
                Err(out) => out,
            },
            OpKind::RunPay { twice } => {
                let first = match self.owner_cmd(run, json!({ "cmd": "run_pay" }), false) {
                    Ok(a) => a,
                    Err(out) => return out,
                };
                if first.get("ok") != Some(&Value::Bool(true)) {
                    return Out::Skipped("there is nothing to run");
                }
                if twice {
                    match self.owner_cmd(run, json!({ "cmd": "run_pay" }), false) {
                        Ok(a) if a.get("ok") == Some(&Value::Bool(true)) => return Out::Broke("OPX", "the pay run was made twice for the same period (PAY-0xx)".to_owned()),
                        Ok(_) => return Out::Refused,
                        Err(out) => return out,
                    }
                }
                Out::Done
            }
            // ---- sync
            OpKind::OwnerSync { owner } => {
                if owner > 0 && self.spec.owners > 1 {
                    run.stats.entry("owner_sync").or_default().not_implemented += 0;
                    if !self.two_owner_noted {
                        self.two_owner_noted = true;
                        let (index, why) = (self.index, not_implemented_reason("second_owner_device").unwrap_or(""));
                        run.book.observe("SP10", || format!("h{index} has two owners in its shape; the second owner device is not built: {why}"));
                    }
                    return Out::NotImplemented;
                }
                let Some(o) = self.owner.as_mut() else { return Out::Skipped("no such device") };
                let link = o.link.clone();
                match call(env, &link, || o.sim.sync()) {
                    Call::Ok(_) => Out::Done,
                    Call::Refused(e) if is_auth(&e) => {
                        self.owner_stale = true;
                        Out::Skipped("the owner session ended")
                    }
                    Call::Refused(e) => Out::Broke("SP3", format!("the owner's sync was refused: {e}")),
                    Call::Offline | Call::Down(_) => Out::Deferred,
                }
            }
            OpKind::DriverUpload { driver } => {
                let Some(i) = self.pick_driver(driver) else { return Out::Skipped("needs a driver") };
                let Some(slot) = self.drivers.get_mut(i) else { return Out::Skipped("needs a driver") };
                let link = slot.link.clone();
                match call(env, &link, || slot.sim.upload()) {
                    Call::Ok(_) => Out::Done,
                    Call::Refused(e) if is_auth(&e) => {
                        slot.stale = true;
                        Out::Skipped("the driver session ended")
                    }
                    Call::Refused(e) => Out::Broke("SP3", format!("{} upload was refused: {e}", slot.who)),
                    Call::Offline | Call::Down(_) => Out::Deferred,
                }
            }
            OpKind::GoOffline { driver, ops } => {
                let Some(i) = self.pick_driver(driver) else { return Out::Skipped("needs a driver") };
                let Some(slot) = self.drivers.get_mut(i) else { return Out::Skipped("needs a driver") };
                slot.link.set_offline(true);
                slot.offline_left = u32::from(ops);
                Out::Done
            }
            OpKind::LateSync { driver } => {
                if !env.server.can_travel() {
                    return Out::NotRun;
                }
                let Some(i) = self.pick_driver(driver) else { return Out::Skipped("needs a driver") };
                env.server.advance(25 * 3_600_000);
                let Some(slot) = self.drivers.get_mut(i) else { return Out::Skipped("needs a driver") };
                let link = slot.link.clone();
                let r = call(env, &link, || slot.sim.upload());
                let who = slot.who.clone();
                if let Some(o) = self.owner.as_mut()
                    && let Some(id) = self.id
                    && let Ok(status) = o.sim.device_mut().get_json(&household_path(id, "sync-status"))
                {
                    run.book.observe("SP8", || format!("{who} synced 25 h late; sync-status says {}", short(&status.to_string())));
                }
                match r {
                    Call::Ok(_) => Out::Done,
                    Call::Refused(e) if is_auth(&e) => {
                        if let Some(slot) = self.drivers.get_mut(i) {
                            slot.stale = true;
                        }
                        run.book.observe("SP8", || format!("{who}: the session no longer holds after 25 h ({e})"));
                        Out::Done
                    }
                    Call::Refused(e) => Out::Broke("SP3", format!("a late upload was refused: {e}")),
                    Call::Offline | Call::Down(_) => Out::Deferred,
                }
            }
            // ---- watchdog and find
            OpKind::SyncStatus => {
                let Some(id) = self.id else { return Out::Skipped("no such device") };
                let Some(o) = self.owner.as_mut() else { return Out::Skipped("no such device") };
                match o.sim.device_mut().get_json(&household_path(id, "sync-status")) {
                    Ok(status) => {
                        let text = status.to_string();
                        let named = self.drivers.iter().filter(|d| text.contains(&hex_of(d.device.as_u128()))).count();
                        let (n, total) = (named, self.drivers.len());
                        run.book.observe("SP6", || format!("sync-status names {n} of {total} driver devices: {}", short(&text)));
                        Out::Done
                    }
                    Err(md_client::ClientError::Transport(_) | md_client::ClientError::Status(500..=599)) => Out::Deferred,
                    Err(_) => Out::Skipped("sync-status was refused"),
                }
            }
            OpKind::FindOpen => {
                let now = env.server.now_ms();
                let live = self.model.find_started.is_some_and(|t| now - t < 15 * 60_000);
                match self.owner_cmd(run, json!({ "cmd": "start_find" }), false) {
                    Ok(answer) => {
                        let ok = answer.get("ok") == Some(&Value::Bool(true));
                        match (ok, live) {
                            (true, false) => {
                                self.model.find_started = Some(now);
                                Out::Done
                            }
                            (false, true) => Out::Refused,
                            // The owner's rule reads the system clock, the simulation the fake one: a disagreement is told, not failed.
                            (true, true) => {
                                run.book.observe("OPX", || "start_find opened a second find session within 15 minutes of the first (the rule reads the machine clock, not the server's)".to_owned());
                                self.model.find_started = Some(now);
                                Out::Done
                            }
                            (false, false) => {
                                run.book.observe("OPX", || format!("start_find refused: {answer}"));
                                Out::Skipped("the find session was refused")
                            }
                        }
                    }
                    Err(out) => out,
                }
            }
            // ---- isolation
            OpKind::Isolation => {
                let foreign = run.foreign.unwrap_or_else(|| HouseholdId::from_u128(self.id.map_or(1, |h| h.as_u128()) ^ 0x5eed_0000_0000_0000_0000_0000_0000_0001));
                self.check_isolation(env, run.book, foreign, run.others);
                Out::Done
            }
            // ---- time travel and restarts
            OpKind::Advance { ms } => {
                if env.server.advance(i64::try_from(ms).unwrap_or(i64::MAX)) {
                    run.book.observe("SP8", || format!("the server clock moved {} h", ms / 3_600_000));
                    Out::Done
                } else {
                    Out::NotRun
                }
            }
            OpKind::DeviceRestart { target } => self.device_restart(run, target),
            OpKind::ServerRestart => {
                let Some(hook) = env.server.restart.clone() else { return Out::NotRun };
                env.shared.windows.open();
                let r = hook();
                env.shared.windows.close();
                match r {
                    Ok(()) => Out::Done,
                    Err(e) => Out::Broke("SP9", format!("the server did not come back after a restart: {e}")),
                }
            }
            OpKind::ClockOffset { target, ms } => {
                let Some(i) = self.pick_driver(target) else { return Out::Skipped("needs a driver") };
                if let Some(slot) = self.drivers.get_mut(i) {
                    slot.offset_ms = i64::from(ms);
                }
                Out::Done
            }
            OpKind::ClockJump { target, ms } => {
                let Some(i) = self.pick_driver(target) else { return Out::Skipped("needs a driver") };
                if let Some(slot) = self.drivers.get_mut(i) {
                    slot.offset_ms += i64::from(ms);
                }
                Out::Done
            }
            // The rest have no route or writer: `not_implemented_reason` answered them above.
            _ => Out::NotImplemented,
        }
    }

    /// After a driver's write: it goes up at once (the app syncs after each write); `refused_all` says no write took.
    fn finish_write(&mut self, run: &Run<'_>, i: usize, refused_all: bool) -> Out {
        let env = run.env;
        let Some(slot) = self.drivers.get_mut(i) else { return Out::Skipped("no such device") };
        if refused_all {
            return Out::Refused;
        }
        let link = slot.link.clone();
        match call(env, &link, || slot.sim.upload()) {
            Call::Ok(_) | Call::Offline | Call::Down(_) => Out::Done,
            Call::Refused(e) if is_auth(&e) => {
                slot.stale = true;
                Out::Skipped("the driver session ended")
            }
            Call::Refused(e) => Out::Broke("SP3", format!("{} upload was refused: {e}", slot.who)),
        }
    }

    /// A device that is not a member tries to enrol with `code`; the product must refuse.
    fn stray_join(&mut self, run: &mut Run<'_>, code: &str, broken: &str) -> Out {
        let env = run.env;
        self.strays += 1;
        let name = format!("stray{}", self.strays);
        let Ok((mut sim, link, _, _)) = self.open_driver(env, &name, None) else { return Out::Skipped("no such device") };
        match call(env, &link, || sim.enrol(code)) {
            Call::Ok(()) => Out::Broke("SP7", broken.to_owned()),
            Call::Refused(_) => {
                run.book.check("SP7", true, String::new);
                Out::Refused
            }
            Call::Offline | Call::Down(_) => Out::Deferred,
        }
    }

    /// Wrong tries on the owner's live invite (named by its QR text, so the count is the invite's own, PROF-009), then the right code.
    fn join_wrong(&mut self, run: &mut Run<'_>, tries: u8) -> Out {
        let env = run.env;
        let room = self.drivers.len() < NO_MORE_DRIVERS;
        let Ok(code) = self.make_invite(env) else { return Out::Deferred };
        self.strays += 1;
        let name = if room && tries < 5 { format!("driver{}", self.drivers.len()) } else { format!("stray{}", self.strays) };
        let Ok((mut sim, link, folder, key)) = self.open_driver(env, &name, None) else { return Out::Skipped("no such device") };
        let wrong = match code.rsplit_once('.') {
            Some((head, tail)) => format!("{head}.{}", if tail.starts_with('1') { "22222222" } else { "11111111" }),
            None => "mdinv1.0.11111111".to_owned(),
        };
        for n in 0..tries {
            match call(env, &link, || sim.enrol(&wrong)) {
                Call::Ok(()) => return Out::Broke("SP7", format!("a wrong invite code enrolled a device on try {}", n + 1)),
                Call::Refused(_) => {}
                Call::Offline | Call::Down(_) => return Out::Deferred,
            }
        }
        let after = call(env, &link, || sim.enrol(&code));
        match (tries >= 5, after) {
            (true, Call::Ok(())) => Out::Broke("SP7", format!("the invite still enrolled a device after {tries} wrong tries (D-48: refused after 5)")),
            (true, Call::Refused(_)) => {
                run.book.check("SP7", true, String::new);
                Out::Refused
            }
            (false, Call::Ok(())) if room => match self.finish_join(env, run.book, &name, sim, link, folder, key, code) {
                Ok(_) => {
                    run.book.check("SP7", true, String::new);
                    Out::Done
                }
                Err(e) => Out::Broke("SP7", format!("the device enrolled but its join failed: {e}")),
            },
            (false, Call::Ok(())) => Out::Done,
            (false, Call::Refused(e)) => Out::Broke("SP7", format!("the right code was refused after only {tries} wrong tries: {e}")),
            (_, Call::Offline | Call::Down(_)) => Out::Deferred,
        }
    }

    fn duty_start(&mut self, run: &mut Run<'_>, driver: u8, mock: bool, accuracy: u16) -> Out {
        let env = run.env;
        let Some(i) = self.pick_driver(driver) else { return Out::Skipped("needs a driver") };
        let Some(slot) = self.drivers.get_mut(i) else { return Out::Skipped("needs a driver") };
        if slot.on_duty {
            return Out::Skipped("the driver is already on duty");
        }
        if slot.driver_write(env, "duty_start_check", &json!({})).is_err() {
            return Out::Refused;
        }
        let args = json!({ "position": { "lat_e7": 247_000_000, "lon_e7": 673_000_000 }, "accuracy_m": accuracy, "is_mock": mock });
        if slot.driver_write(env, "write_duty_started", &args).is_err() {
            return Out::Refused;
        }
        slot.on_duty = true;
        let accepted = slot.accepted;
        let who = slot.who.clone();
        let out = self.finish_write(run, i, false);
        let on_duty = self.drivers.iter().filter(|d| d.on_duty).count();
        self.max_on_duty = self.max_on_duty.max(on_duty);
        if !accepted {
            // PROF-002: before the owner accepts, the driver cannot start duty for that household. The writer let it through and the
            // server took the record (an upload that was refused would be a Broke of SP3 above, and would not get here).
            return match out {
                Out::Done => Out::Broke("SP7", format!("{who} started duty before the owner accepted its profile (PROF-002): the driver's check passed and the server took the record")),
                other => other,
            };
        }
        out
    }

    /// The owner's command through the owner cycle; the answer, or how the operation ended instead.
    fn owner_cmd(&mut self, run: &mut Run<'_>, command: Value, money: bool) -> Result<Value, Out> {
        let env = run.env;
        if self.owner_stale {
            return Err(Out::Skipped("the owner session ended"));
        }
        let Some(owner) = self.owner.as_mut() else { return Err(Out::Skipped("no such device")) };
        let link = owner.link.clone();
        match call(env, &link, || owner.sim.handle(&command)) {
            Call::Ok(answer) => Ok(answer),
            Call::Refused(e) if is_auth(&e) => {
                self.owner_stale = true;
                Err(Out::Skipped("the owner session ended"))
            }
            Call::Refused(e) => {
                run.book.observe("OPX", || format!("{} failed: {e}", command.get("cmd").and_then(Value::as_str).unwrap_or("command")));
                Err(Out::Skipped("the owner command failed"))
            }
            Call::Offline | Call::Down(_) => {
                if money {
                    self.model.uncertain_money += 1;
                }
                Err(Out::Deferred)
            }
        }
    }

    fn confirm_deduction(&mut self, run: &mut Run<'_>, twice: bool, owner_no: u8) -> Out {
        if owner_no > 0 {
            return Out::NotImplemented;
        }
        let Some(owner) = self.owner.as_ref() else { return Out::Skipped("no such device") };
        let replica = owner.sim.replica();
        let Some(flag) = replica.flags.iter().find(|f| f.status.is_open()) else { return Out::Skipped("no open flag") };
        let (flag_id, flag_driver) = (flag.id, flag.records.first().map(|r| r.device()));
        let payable_ok = self.model.wages_payable >= DEDUCTION_RUPEES * PAISA;
        let known_driver = replica.driver;
        let command = json!({ "cmd": "confirm_deduction", "flagId": md_owner::replica::flag_page_id(flag_id), "amount": DEDUCTION_RUPEES });
        let answer = match self.owner_cmd(run, command.clone(), true) {
            Ok(a) => a,
            Err(out) => return out,
        };
        let ok = answer.get("ok") == Some(&Value::Bool(true));
        let error = answer.get("error").and_then(Value::as_str).unwrap_or("").to_owned();
        match (ok, payable_ok) {
            (true, true) => {
                self.model.wages_payable -= DEDUCTION_RUPEES * PAISA;
                self.model.pay_rows += 1;
                self.model.deductions.insert(flag_id.as_u128(), md_ledger::book::deduction_id(flag_id).as_u128());
                // SP6: the deduction is posted for the driver the owner's replica names, whoever raised the flag.
                if let (Some(fd), Some(kd)) = (flag_driver, known_driver) {
                    let multi = self.drivers.len() > 1;
                    let (index, who_flag, who_book) = (self.index, hex_of(fd.as_u128()), hex_of(kd.as_u128()));
                    run.book.check("SP6", fd == kd, || {
                        format!("h{index}: the flag of driver {who_flag} was confirmed as a deduction against driver {who_book} (the owner's replica holds one driver, replica.driver; md-owner commands/home.rs confirm_deduction)")
                    });
                    if multi {
                        run.book.observe("SP10", || format!("h{index}: a deduction in a household of several drivers is posted to replica.driver"));
                    }
                }
            }
            (true, false) => return Out::Broke("SP2", format!("a deduction of {DEDUCTION_RUPEES} was posted with {} owed (no overdraft)", self.model.wages_payable / PAISA)),
            (false, false) if error == "insufficient_wages" => return Out::Refused,
            (false, true) if error == "insufficient_wages" => return Out::Broke("SP2", format!("a deduction was refused as above the wages, the model says {} is owed", self.model.wages_payable / PAISA)),
            (false, _) => {
                run.book.observe("OPX", || format!("confirm_deduction refused: {answer}"));
                return Out::Skipped("the deduction was refused");
            }
        }
        if twice {
            let second = self.owner_cmd(run, command, true);
            match second {
                Ok(a) if a.get("ok") == Some(&Value::Bool(true)) => return Out::Broke("SP2", "a second confirmation of the same flag was accepted".to_owned()),
                Ok(_) => {}
                Err(out) => return out,
            }
        }
        Out::Done
    }

    fn device_restart(&mut self, run: &mut Run<'_>, target: u8) -> Out {
        let env = run.env;
        let count = 1 + self.drivers.len();
        let which = usize::from(target) % count;
        if which == 0 {
            let Some(o) = self.owner.as_mut() else { return Out::Skipped("no such device") };
            let net = super::faults::FaultTransport::new(&env.server.url, o.link.clone(), env.shared.clone());
            return match super::world::Owner::open(&o.folder, net, FileKeyStore::new(&o.key)) {
                Ok(sim) => {
                    o.sim = sim;
                    Out::Done
                }
                Err(e) => Out::Broke("SP5", format!("the owner's folder did not open again after a restart: {e}")),
            };
        }
        let Some(slot) = self.drivers.get_mut(which - 1) else { return Out::Skipped("no such device") };
        let net = super::faults::FaultTransport::new(&env.server.url, slot.link.clone(), env.shared.clone());
        match super::world::Driver::open(&slot.folder, net, FileKeyStore::new(&slot.key)) {
            Ok(sim) => {
                slot.sim = sim;
                slot.restart_marks.push(slot.written);
                slot.started_ms = now_ms();
                Out::Done
            }
            Err(e) => Out::Broke("SP5", format!("{}: the folder did not open again after a restart: {e}", slot.who)),
        }
    }
}

fn short(text: &str) -> String {
    let mut s: String = text.chars().take(160).collect();
    if text.chars().count() > 160 {
        s.push_str("...");
    }
    s
}

/// Ids as the others of a world see them: every id of every household, to the household's index.
pub fn id_index(households: &[Hh]) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for h in households {
        for id in h.ids() {
            map.insert(id, h.index);
        }
    }
    map
}

/// A fault is only worth drawing for what sends; the others disarm it unused. Re-exported for the runner's report.
pub fn fault_name(f: Option<Fault>) -> &'static str {
    f.map_or("none", Fault::name)
}

/// The id an event has in the model's maps.
pub fn event_u128(e: EventId) -> u128 {
    e.as_u128()
}
