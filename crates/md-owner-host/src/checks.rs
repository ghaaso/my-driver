//! Owner unit: md-x-int-host
//! The five properties of INTEGRATION-PLAN section 11 and the `--check` lines of md-loadsim, as pure functions over the evidence the
//! run collected, so a test can plant a violation and see the line fail. Every line is `<id> PASS|FAIL <evidence>`; the report is the
//! JSON form of the lines and the run exits non-zero when any line is FAIL.
//!
//! What the lines assert is only what exists in the product today: the emulator household (convergence, logcat) is not part of a run
//! of this tool and each such line says so in its evidence.

use serde_json::{Value, json};

/// How many items a line quotes before it says "and N more".
const QUOTE: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub id: String,
    pub pass: bool,
    pub evidence: String,
}

impl Line {
    pub fn new(id: &str, pass: bool, evidence: String) -> Self {
        Self { id: id.to_owned(), pass, evidence }
    }

    pub fn result(&self) -> &'static str {
        if self.pass { "PASS" } else { "FAIL" }
    }

    /// `<id> PASS|FAIL <evidence>`
    pub fn text(&self) -> String {
        format!("{} {} {}", self.id, self.result(), self.evidence)
    }

    pub fn to_json(&self) -> Value {
        json!({ "id": self.id, "result": self.result(), "evidence": self.evidence })
    }
}

fn quote(items: &[String]) -> String {
    let shown: Vec<&str> = items.iter().take(QUOTE).map(String::as_str).collect();
    let more = items.len().saturating_sub(QUOTE);
    if more > 0 { format!("{} and {more} more", shown.join("; ")) } else { shown.join("; ") }
}

// ---- 1. isolation ----------------------------------------------------------------------------------------------------------

/// What one cross-household request got.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeOutcome {
    /// The server refused (403 or 404, or 401 for a token it no longer knows).
    Denied(u16),
    /// The server answered with a body: the token read another household's data.
    Leaked(u16),
    /// No usable answer (a 5xx, a transport failure): the probe proved nothing.
    Inconclusive(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeResult {
    /// The household whose token was used.
    pub household: usize,
    /// `owner` or `driver-<n>`.
    pub who: String,
    pub route: String,
    pub outcome: ProbeOutcome,
}

/// A household's own answer that holds an id of another household (a household or a device id).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerLeak {
    pub household: usize,
    pub route: String,
    pub foreign_id: String,
}

#[derive(Clone, Debug, Default)]
pub struct IsolationEvidence {
    pub probes: Vec<ProbeResult>,
    pub leaks: Vec<AnswerLeak>,
    /// Own answers that were read and searched for foreign ids.
    pub answers_checked: usize,
    /// Households that were probed.
    pub households: usize,
    /// Require 404 (ADR-007 D6) instead of accepting 403 as well.
    pub strict_404: bool,
}

/// Property 1: no answer for household A holds a record or id of B, and A's token on B's paths is refused. The server answers 403 on
/// B's paths today (`own_household`), the plan says 404: both are a refusal and both pass unless `strict_404`.
pub fn isolation_line(e: &IsolationEvidence) -> Line {
    let mut bad: Vec<String> = Vec::new();
    let mut denied_403 = 0usize;
    let mut denied_404 = 0usize;
    for p in &e.probes {
        match &p.outcome {
            ProbeOutcome::Denied(404) => denied_404 += 1,
            ProbeOutcome::Denied(code) => {
                denied_403 += 1;
                if e.strict_404 {
                    bad.push(format!("h{} {} {} was refused with {code}, not 404", p.household, p.who, p.route));
                }
            }
            ProbeOutcome::Leaked(code) => bad.push(format!("h{} {} read another household's {} (status {code})", p.household, p.who, p.route)),
            ProbeOutcome::Inconclusive(why) => bad.push(format!("h{} {} {} got no verdict: {why}", p.household, p.who, p.route)),
        }
    }
    for l in &e.leaks {
        bad.push(format!("h{} {} holds the id {} of another household", l.household, l.route, l.foreign_id));
    }
    if e.probes.is_empty() {
        bad.push("no cross-household request was made".to_owned());
    }
    let summary = format!(
        "{} households, {} cross-household requests refused ({denied_404} with 404, {denied_403} with 403), {} own answers searched for foreign ids",
        e.households,
        denied_403 + denied_404,
        e.answers_checked
    );
    if bad.is_empty() { Line::new("isolation", true, summary) } else { Line::new("isolation", false, format!("{summary}; violations: {}", quote(&bad))) }
}

// ---- 2. money --------------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct MoneyEvidence {
    pub households: usize,
    /// Pay-book transactions the owners listed on the server in all.
    pub transactions: usize,
    /// Households whose pay book was read from both sides.
    pub compared: usize,
    /// A transaction whose debits and credits differ, or a book that does not read.
    pub unbalanced: Vec<String>,
    /// The owner replica and the driver's pay book list different transaction ids.
    pub mismatched: Vec<String>,
}

/// Property 2: every household's pay book balances, and after the final sync the owner replica and the driver's pay book list the same
/// transaction ids.
pub fn money_line(e: &MoneyEvidence) -> Line {
    let summary = format!("{} households, {} transactions, {} compared owner against driver", e.households, e.transactions, e.compared);
    let mut bad = e.unbalanced.clone();
    bad.extend(e.mismatched.iter().cloned());
    if bad.is_empty() { Line::new("money", true, summary) } else { Line::new("money", false, format!("{summary}; {}", quote(&bad))) }
}

// ---- 3. convergence ------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct ConvergenceEvidence {
    pub households: usize,
    /// Records the owners hold in all after the quiet final sync.
    pub records: u64,
    /// A household whose owner replica count differs from the server's, or whose count could not be read.
    pub mismatches: Vec<String>,
}

/// Property 3: after a quiet final sync each owner replica's record count equals the server's count for its household. The emulator
/// household's "owner app shows the driver's last entry" is not a part of this tool's run.
pub fn convergence_line(e: &ConvergenceEvidence) -> Line {
    let summary = format!("{} households, {} records held by the owners (emulator household: not in this run)", e.households, e.records);
    if e.mismatches.is_empty() { Line::new("convergence", true, summary) } else { Line::new("convergence", false, format!("{summary}; {}", quote(&e.mismatches))) }
}

// ---- 4. liveness ---------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct LivenessEvidence {
    pub requests: usize,
    pub max_ms: u64,
    pub p95_ms: u64,
    /// Requests that answered 5xx outside the restart window, or took over the limit.
    pub violations: Vec<String>,
    /// 5xx or failed requests inside the restart window (allowed).
    pub in_window: usize,
    /// Threads that finished after their deadline.
    pub late_threads: Vec<String>,
    /// Errors a thread gave up on (not a transient network error).
    pub thread_errors: Vec<String>,
}

/// Property 4: no request answers 5xx outside the restart window or takes over 15 s, no thread passes its deadline. The emulators'
/// logcat (`ANR in cc.mydriver.app`, `FATAL EXCEPTION`) is not read by this tool.
pub fn liveness_line(e: &LivenessEvidence) -> Line {
    let summary = format!(
        "{} requests, slowest {} ms, 95th percentile {} ms, {} failures inside the restart window (allowed); logcat: not in this run",
        e.requests, e.max_ms, e.p95_ms, e.in_window
    );
    let mut bad = e.violations.clone();
    bad.extend(e.late_threads.iter().map(|t| format!("thread {t} finished after its deadline")));
    bad.extend(e.thread_errors.iter().cloned());
    if bad.is_empty() { Line::new("liveness", true, summary) } else { Line::new("liveness", false, format!("{summary}; {}", quote(&bad))) }
}

// ---- 5. restart ------------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct RestartEvidence {
    /// Whether the run asked for a restart.
    pub requested: bool,
    /// What the restart command did (`None` when not requested): its exit status or why it did not start.
    pub command: Option<Result<i32, String>>,
    /// Requests that were sent again with the same `Idempotency-Key` after a failure.
    pub retried: usize,
    /// Devices whose chain was compared with the server's.
    pub devices: usize,
    /// A device whose sequence on the server is not contiguous or whose count differs from what the client sent.
    pub bad_devices: Vec<String>,
}

/// Property 5: after the restart the clients retry with the same `Idempotency-Key`, and afterwards no record is lost or duplicated:
/// each device's sequence on the server is contiguous and its count equals what the client wrote.
pub fn restart_line(e: &RestartEvidence) -> Line {
    let what = if !e.requested {
        "no restart was requested in this run (the chains were checked all the same)".to_owned()
    } else {
        match &e.command {
            Some(Ok(0)) => format!("the server was restarted, {} requests were sent again with the same Idempotency-Key", e.retried),
            Some(Ok(code)) => return Line::new("restart", false, format!("the restart command exited with status {code}")),
            Some(Err(why)) => return Line::new("restart", false, format!("the restart command did not run: {why}")),
            None => return Line::new("restart", false, "the restart was requested and never happened (the run ended first)".to_owned()),
        }
    };
    let summary = format!("{what}; {} device chains compared", e.devices);
    if e.bad_devices.is_empty() { Line::new("restart", true, summary) } else { Line::new("restart", false, format!("{summary}; {}", quote(&e.bad_devices))) }
}

// ---- the report ------------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Report {
    pub properties: Vec<Line>,
    /// The `--check` line, when one was asked for.
    pub checks: Vec<Line>,
    pub header: Value,
    pub stats: Value,
    pub errors: Vec<String>,
}

impl Report {
    pub fn passed(&self) -> bool {
        self.properties.iter().chain(self.checks.iter()).all(|l| l.pass)
    }

    /// 0 when every line is PASS, 1 otherwise.
    pub fn exit_code(&self) -> i32 {
        i32::from(!self.passed())
    }

    pub fn text_lines(&self) -> Vec<String> {
        self.checks.iter().chain(self.properties.iter()).map(Line::text).collect()
    }

    pub fn to_json(&self) -> Value {
        json!({
            "tool": "md-loadsim",
            "run": self.header,
            "properties": self.properties.iter().map(Line::to_json).collect::<Vec<_>>(),
            "checks": self.checks.iter().map(Line::to_json).collect::<Vec<_>>(),
            "lines": self.text_lines(),
            "stats": self.stats,
            "errors": self.errors,
            "pass": self.passed(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe(outcome: ProbeOutcome) -> ProbeResult {
        ProbeResult { household: 0, who: "owner".to_owned(), route: "records".to_owned(), outcome }
    }

    #[test]
    fn isolation_passes_on_403_and_404_and_fails_on_a_leak_or_no_verdict() {
        let mut e = IsolationEvidence { probes: vec![probe(ProbeOutcome::Denied(403)), probe(ProbeOutcome::Denied(404))], households: 1, ..Default::default() };
        assert!(isolation_line(&e).pass);
        e.strict_404 = true;
        assert!(!isolation_line(&e).pass, "a 403 is not a 404 when 404 is required");
        e.strict_404 = false;
        e.probes.push(probe(ProbeOutcome::Leaked(200)));
        let line = isolation_line(&e);
        assert!(!line.pass && line.text().starts_with("isolation FAIL"), "{}", line.text());
        e.probes.pop();
        e.probes.push(probe(ProbeOutcome::Inconclusive("transport".to_owned())));
        assert!(!isolation_line(&e).pass);
        e.probes.pop();
        e.leaks.push(AnswerLeak { household: 0, route: "pay-book".to_owned(), foreign_id: "ab".repeat(16) });
        assert!(!isolation_line(&e).pass);
        assert!(!isolation_line(&IsolationEvidence::default()).pass, "no probe at all is not a pass");
    }

    #[test]
    fn money_and_convergence_name_what_is_wrong() {
        let mut m = MoneyEvidence { households: 2, transactions: 4, compared: 2, ..Default::default() };
        assert!(money_line(&m).pass);
        m.unbalanced.push("h1 transaction 1 debits 5 credits 4".to_owned());
        assert!(!money_line(&m).pass && money_line(&m).evidence.contains("h1 transaction 1"));
        let c = ConvergenceEvidence { households: 1, records: 9, mismatches: vec!["h0 holds 9 the server 10".to_owned()] };
        assert!(!convergence_line(&c).pass);
    }

    #[test]
    fn restart_needs_the_command_to_have_run_when_asked() {
        let mut r = RestartEvidence { requested: true, command: Some(Ok(0)), retried: 3, devices: 6, bad_devices: vec![] };
        assert!(restart_line(&r).pass);
        r.command = Some(Ok(1));
        assert!(!restart_line(&r).pass);
        r.command = None;
        assert!(!restart_line(&r).pass);
        r.requested = false;
        assert!(restart_line(&r).pass);
        r.bad_devices.push("h0 driver-0 holds 3 records, the server 2".to_owned());
        assert!(!restart_line(&r).pass);
    }

    #[test]
    fn the_report_is_json_with_every_line_and_exits_non_zero_on_a_fail() {
        let ok = Line::new("isolation", true, "fine".to_owned());
        let bad = Line::new("money", false, "no".to_owned());
        let report = Report { properties: vec![ok.clone()], checks: vec![], header: json!({}), stats: json!({}), errors: vec![] };
        assert_eq!(report.exit_code(), 0);
        let report = Report { properties: vec![ok, bad], ..report };
        assert_eq!(report.exit_code(), 1);
        let json = report.to_json();
        assert_eq!(json["pass"], false);
        assert_eq!(json["properties"][1]["result"], "FAIL");
        assert_eq!(json["lines"][1], "money FAIL no");
    }
}
