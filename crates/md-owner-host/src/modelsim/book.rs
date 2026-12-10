//! Owner unit: md-p58-sim
//! What a run writes down: the checks of every property (how many were made, how many failed, the evidence), what each operation
//! did, and the status of every DEFINITION id the plan names (PLAN D10: PASS, FAIL, OBSERVED, NOT-IMPLEMENTED, NOT-RUN).

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// The most evidence lines a property keeps.
const EVIDENCE: usize = 8;

/// The ten properties of PLAN 4.4.
pub const PROPERTIES: [(&str, &str); 10] = [
    ("SP1", "isolation: no read crosses households; a driver reads only their own data; the owner reads every driver of their household"),
    ("SP2", "money: the ledger sums to zero; the pay book equals the model; no deduction without confirmation; a second confirmation posts nothing; no overdraft"),
    ("SP3", "convergence: after quiet plus sync every replica holds exactly the server's records it may see"),
    ("SP4", "idempotency: a replay with the same key gives the same answer; a key never means two requests; the key counter survives a restart"),
    ("SP5", "chains: each device's sequence is contiguous with no fork, also after a restart"),
    ("SP6", "attribution: every record is attributed to its own driver; an operation on driver A never changes driver B"),
    ("SP7", "pairing rules: an invite is single use, refused after 10 minutes and after 5 wrong tries"),
    ("SP8", "time: the monotonic field orders a device's records; the windows fire on the right side of their edge"),
    ("SP9", "liveness: no 5xx outside a restart window, no request over 15 s, no thread stuck past the deadline plus 90 s"),
    ("SP10", "observed, multi-driver: counted and listed, never asserted"),
];

#[derive(Clone, Debug, Default)]
pub struct PropStat {
    pub checked: u64,
    pub failed: u64,
    pub evidence: Vec<String>,
    pub observed: u64,
    pub observations: Vec<String>,
    /// Of `failed`, how many match a finding the run was told is known (the product is wrong in a way already reported).
    pub known: u64,
}

/// The first failed check of a run: where a shrink starts.
#[derive(Clone, Debug)]
pub struct FirstFailure {
    pub op_index: usize,
    pub property: &'static str,
    pub detail: String,
}

#[derive(Clone, Debug, Default)]
pub struct PropBook {
    pub props: BTreeMap<&'static str, PropStat>,
    /// Findings already reported: `(property, text in the evidence)`. A failure that matches is counted in `PropStat::known` too.
    pub known: Vec<(&'static str, &'static str)>,
    /// The index of the operation being run, so evidence names it.
    pub at_op: usize,
    pub first_failure: Option<FirstFailure>,
}

impl PropBook {
    /// One check of property `id`; `evidence` is built only when it fails.
    pub fn check(&mut self, id: &'static str, ok: bool, evidence: impl FnOnce() -> String) {
        let at = self.at_op;
        let known = &self.known;
        let stat = self.props.entry(id).or_default();
        stat.checked += 1;
        if !ok {
            stat.failed += 1;
            let text = evidence();
            if known.iter().any(|(p, marker)| *p == id && text.contains(marker)) {
                stat.known += 1;
            }
            if stat.evidence.len() < EVIDENCE {
                stat.evidence.push(format!("op {at}: {text}"));
            }
            if self.first_failure.is_none() {
                self.first_failure = Some(FirstFailure { op_index: at, property: id, detail: text });
            }
        }
    }

    /// A failure that is not one check among many (a count of violations a transport kept).
    pub fn fail(&mut self, id: &'static str, text: String) {
        self.check(id, false, || text);
    }

    /// A fact that is counted and listed, never asserted.
    pub fn observe(&mut self, id: &'static str, text: impl FnOnce() -> String) {
        let stat = self.props.entry(id).or_default();
        stat.observed += 1;
        if stat.observations.len() < EVIDENCE {
            stat.observations.push(text());
        }
    }

    pub fn failed(&self) -> bool {
        self.props.values().any(|s| s.failed > 0)
    }

    pub fn merge(&mut self, other: &Self) {
        for (id, o) in &other.props {
            let s = self.props.entry(id).or_default();
            s.checked += o.checked;
            s.failed += o.failed;
            s.known += o.known;
            s.observed += o.observed;
            for e in &o.evidence {
                if s.evidence.len() < EVIDENCE {
                    s.evidence.push(e.clone());
                }
            }
            for e in &o.observations {
                if s.observations.len() < EVIDENCE {
                    s.observations.push(e.clone());
                }
            }
        }
        if self.first_failure.is_none() {
            self.first_failure.clone_from(&other.first_failure);
        }
    }

    /// PASS, FAIL, OBSERVED or NOT-RUN.
    pub fn status(&self, id: &str) -> &'static str {
        match self.props.get(id) {
            Some(s) if s.failed > 0 => "FAIL",
            Some(s) if s.checked > 0 => "PASS",
            Some(s) if s.observed > 0 => "OBSERVED",
            _ => "NOT-RUN",
        }
    }
}

/// How an operation went, counted per operation name.
#[derive(Clone, Debug, Default)]
pub struct OpStat {
    pub run: u64,
    /// Refused by the product as the rules say it must be.
    pub refused_as_expected: u64,
    /// Not run: its precondition did not hold in that state.
    pub skipped: u64,
    /// Done, but the device was offline or the network failed: it waits.
    pub deferred: u64,
    pub not_implemented: u64,
    /// Not run because this mode cannot (the fake clock is needed).
    pub not_run: u64,
    /// The product did what the rules say it must not.
    pub broke_rule: u64,
}

pub fn op_json(stats: &BTreeMap<&'static str, OpStat>) -> Value {
    let mut out = serde_json::Map::new();
    for (name, s) in stats {
        out.insert(
            (*name).to_owned(),
            json!({ "run": s.run, "refused_as_expected": s.refused_as_expected, "skipped": s.skipped, "deferred": s.deferred,
                    "not_implemented": s.not_implemented, "not_run": s.not_run, "broke_rule": s.broke_rule }),
        );
    }
    Value::Object(out)
}

/// Why an operation cannot be run, by name: the engine reports it NOT-IMPLEMENTED, never fakes it.
pub fn not_implemented_reason(op: &str) -> Option<&'static str> {
    Some(match op {
        "decline_profile" => "the profile decline is a separate owner write; this engine runs accept only",
        "new_phone" => "Device has no re-enrolment call for a second phone of an enrolled driver (md-client device.rs: only enrol_driver on an empty folder)",
        "revoke_old_key" => "Device has no DELETE call (device.rs offers get_json and post_json only); the route DELETE /v1/devices/{id} exists (routes.rs:1121)",
        "duty_stop" => "no driver writer for the end of duty is in the K5 writers (md-client scenario.rs WRITERS); the driver_sim plays none",
        "forgotten_end" => "needs a duty-end writer (see duty_stop)",
        "place_crossing" => "needs an owner place and a geofence event writer; neither is in the K5 writers",
        "leave_request" => "no leave-request writer in the K5 writers",
        "set_floor" => "no owner command sets a pay floor (md-owner commands: money.rs, home.rs, household.rs name none)",
        "receipt_hash" => "no receipt-hash field in record_payment's arguments that a duplicate could be tested against",
        "payout_answer" => "no driver writer for Received / Not received in the K5 writers",
        "employer_posts_72h" => "needs the payout answer writer (see payout_answer)",
        "emergency" => "no driver writer for an emergency event in the K5 writers",
        "urgent_grouping" => "needs the emergency or the not-received writer and the owner's push planner on a device",
        "driver_find" => "no driver-side find-session writer; the owner's start_find is the only entry",
        "delegate_role" => "no delegate enrolment in md-client (invite_delegate writes a record; no device enrols with it)",
        "second_owner_device" => "no call enrols a second owner device into an existing household (enrol_owner makes a new household)",
        _ => return None,
    })
}

/// The DEFINITION ids of PLAN 4.2 and 4.4, each with the properties and operations that reach it (the report derives a status from them).
/// `(id, properties, operations)`.
pub const ID_MAP: &[(&str, &[&str], &[&str])] = &[
    ("PROF-002", &["SP7"], &["approve_profiles", "duty_start"]),
    ("PROF-008", &[], &["join_extra"]),
    ("PROF-009", &["SP7"], &["join_used", "join_expired", "join_wrong"]),
    ("PROF-010", &["SP5"], &["new_phone", "revoke_old_key"]),
    ("D-48", &["SP7"], &["join_used", "join_expired", "join_wrong"]),
    ("INT-01", &[], &["join_extra"]),
    ("INT-16", &["SP5"], &["device_restart", "new_phone"]),
    ("MOV-001", &["SP6"], &["duty_start"]),
    ("MOV-002", &["SP6"], &["duty_fixes"]),
    ("MOV-003", &["SP6"], &["duty_fixes"]),
    ("MOV-014", &["SP4"], &["trip_twice"]),
    ("MOV-020", &[], &["stop"]),
    ("MOV-021", &[], &["stop"]),
    ("MOV-022", &[], &["stop"]),
    ("MOV-023", &[], &["stop"]),
    ("MOV-029", &[], &["duty_fixes"]),
    ("MOV-037", &["SP8"], &["duty_fixes", "clock_offset"]),
    ("INT-26", &["SP8"], &["clock_offset"]),
    ("INT-27", &[], &["duty_fixes"]),
    ("INT-33", &[], &["duty_start"]),
    ("WF-08", &[], &["forgotten_end"]),
    ("WF-02", &["SP3", "SP4"], &["checklist_answer", "checklist_finish", "driver_upload"]),
    ("WF-15", &[], &["leave_request"]),
    ("WF-20", &[], &["advance"]),
    ("WF-38", &[], &["errand_request", "errand_move"]),
    ("WF-39", &[], &["errand_move"]),
    ("PAY-001", &["SP2"], &["post_wages"]),
    ("PAY-005", &["SP4"], &["payout"]),
    ("PAY-006", &["SP3"], &["owner_sync", "driver_upload"]),
    ("PAY-008", &["SP4"], &["confirm_deduction"]),
    ("PAY-010", &["SP2"], &["payout"]),
    ("PAY-011", &["SP2"], &["loan", "repay"]),
    ("PAY-033", &["SP2", "SP8"], &["payout_answer", "advance"]),
    ("PAY-034", &["SP8"], &["employer_posts_72h", "advance"]),
    ("PAY-035", &["SP6"], &["repay"]),
    ("PAY-036", &["SP2"], &["loan"]),
    ("PAY-038", &["SP2"], &["advance"]),
    ("PAY-041", &["SP2"], &["payout"]),
    ("UR-10", &["SP2"], &["confirm_deduction"]),
    ("D-29", &["SP2"], &["payout_answer"]),
    ("D-41", &["SP2"], &["run_pay"]),
    ("G-10", &["SP2"], &["confirm_deduction"]),
    ("G-14", &["SP2"], &["confirm_deduction", "withdraw_deduction"]),
    ("G-05", &["SP3"], &["owner_sync"]),
    ("G-01", &["SP8"], &["advance"]),
    ("D-44", &["SP8"], &["late_sync", "advance"]),
    ("D-45", &["SP8"], &["advance"]),
    ("MOV-036", &["SP8"], &["advance"]),
    ("RWD-20", &["SP8"], &["advance"]),
    ("WATCH-002", &[], &["emergency"]),
    ("WATCH-003", &["SP6"], &["urgent_grouping"]),
    ("WATCH-008", &["SP6"], &["sync_status", "late_sync"]),
    ("WATCH-009", &[], &["urgent_grouping"]),
    ("D-49", &[], &["emergency"]),
    ("FIND-002", &[], &["find_open"]),
    ("FIND-003", &[], &["driver_find"]),
    ("D-33", &[], &["find_open"]),
    ("D-46", &[], &["find_open", "driver_find"]),
    ("PRV-001", &["SP1"], &["isolation"]),
    ("PRV-002", &["SP1"], &["isolation"]),
    ("PRV-018", &["SP1"], &["isolation"]),
    ("PRV-027", &["SP1"], &["isolation"]),
    ("RWD-10", &["SP1"], &["isolation"]),
];

/// The status of a DEFINITION id from what ran: a failed property or an operation that broke a rule is FAIL; an asserted property that held,
/// with at least one of its operations run, is PASS; operations that all report NOT-IMPLEMENTED make it NOT-IMPLEMENTED; operations run with no
/// property that asserts them are OBSERVED; nothing run is NOT-RUN.
pub fn id_status(book: &PropBook, ops: &BTreeMap<&'static str, OpStat>, props: &[&str], names: &[&str]) -> (&'static str, String) {
    let ran = |n: &&str| ops.get(*n).is_some_and(|s| s.run + s.refused_as_expected > 0);
    let ni = |n: &&str| (ops.get(*n).is_some_and(|s| s.not_implemented > 0) || not_implemented_reason(n).is_some()) && !ran(n);
    let broke: Vec<&str> = names.iter().filter(|n| ops.get(**n).is_some_and(|s| s.broke_rule > 0)).copied().collect();
    if !broke.is_empty() {
        return ("FAIL", format!("operation {} did what the rules forbid", broke.join(", ")));
    }
    if let Some(p) = props.iter().find(|p| book.status(p) == "FAIL") {
        return ("FAIL", format!("property {p} failed"));
    }
    let any_ran = names.iter().any(ran);
    let all_ni = !names.is_empty() && names.iter().all(ni);
    if all_ni {
        let why = names.iter().filter_map(|n| not_implemented_reason(n)).next().unwrap_or("no route, writer or screen");
        return ("NOT-IMPLEMENTED", why.to_owned());
    }
    let asserted: Vec<&&str> = props.iter().filter(|p| book.status(p) == "PASS").collect();
    if !asserted.is_empty() && (names.is_empty() || any_ran) {
        return ("PASS", format!("property {} held{}", asserted.iter().map(|p| **p).collect::<Vec<_>>().join(", "), if any_ran { "" } else { " (no operation of its own needed)" }));
    }
    if any_ran {
        return ("OBSERVED", "the operation ran; no property asserts the rule".to_owned());
    }
    ("NOT-RUN", "no operation reaching it ran in this run".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_check_keeps_its_evidence_and_the_first_failure() {
        let mut b = PropBook { at_op: 3, ..PropBook::default() };
        b.check("SP2", true, || "unused".to_owned());
        b.at_op = 5;
        b.check("SP2", false, || "the ledger is out by 7".to_owned());
        b.at_op = 6;
        b.check("SP1", false, || "later".to_owned());
        assert_eq!(b.status("SP2"), "FAIL");
        assert_eq!(b.status("SP3"), "NOT-RUN");
        let first = b.first_failure.as_ref().map(|f| (f.op_index, f.property));
        assert_eq!(first, Some((5, "SP2")));
        assert_eq!(b.props.get("SP2").map(|s| (s.checked, s.failed)), Some((2, 1)));
        assert!(b.props.get("SP2").is_some_and(|s| s.evidence[0].starts_with("op 5: ")));
    }

    #[test]
    fn id_status_follows_the_rules_in_its_doc() {
        let mut b = PropBook::default();
        b.check("SP7", true, String::new);
        let mut ops: BTreeMap<&'static str, OpStat> = BTreeMap::new();
        // The property held and no operation of the id has run: not enough.
        assert_eq!(id_status(&b, &ops, &["SP7"], &["join_used"]).0, "NOT-RUN");
        ops.insert("join_used", OpStat { refused_as_expected: 2, ..OpStat::default() });
        assert_eq!(id_status(&b, &ops, &["SP7"], &["join_used"]).0, "PASS");
        assert_eq!(id_status(&b, &ops, &[], &["join_used"]).0, "OBSERVED");
        ops.insert("join_used", OpStat { broke_rule: 1, ..OpStat::default() });
        assert_eq!(id_status(&b, &ops, &["SP7"], &["join_used"]).0, "FAIL");
        assert_eq!(id_status(&b, &ops, &[], &["set_floor"]).0, "NOT-IMPLEMENTED");
        // An operation that ran, and also reported NOT-IMPLEMENTED for one variant (a second owner device), is not NOT-IMPLEMENTED.
        ops.insert("owner_sync", OpStat { run: 3, not_implemented: 2, ..OpStat::default() });
        assert_eq!(id_status(&b, &ops, &[], &["owner_sync"]).0, "OBSERVED");
        ops.insert("confirm_deduction", OpStat { not_implemented: 2, skipped: 5, ..OpStat::default() });
        assert_eq!(id_status(&b, &ops, &[], &["confirm_deduction"]).0, "NOT-IMPLEMENTED");
    }
}
