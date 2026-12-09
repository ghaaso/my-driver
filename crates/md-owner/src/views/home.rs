//! Owner unit: md-x-int-owner-core
//! The home views (K1): `home`, `setup`, `inbox`, `flag` and `evidence`, in the shape of `MD_STANDIN.views` (stand-in.js:20-98, the
//! builders at stand-in.js:486-690). A replica that was never built (`Replica::default()`) answers `None`, so `md_owner::query`
//! answers `{"notBuilt":true}`. A flag id the household does not have answers JSON `null` (the pages show their "unavailable" page,
//! as they do for the stand-in's `null`).

use md_attendance::duty::DEFAULT_SHIFT_CAP;
use md_attendance::hours::Session;
use md_flags::engine::{FlagKind, Grade, IntegrityLevel};
use serde_json::{Value, json};

use crate::replica::{DecisionKind, DecisionStatus, EmergencyNote, FindPoint, FlagEntry, FlagStatus, PAISA_PER_PKR, Replica, TrafficNotice, flag_page_id, iso_time, local_date};

/// A bilingual text `{en, ur}` (the Urdu is a draft for layout, as in the stand-in).
fn t(en: &str, ur: &str) -> Value {
    json!({ "en": en, "ur": ur })
}

/// The view object for `view` when this area builds it, else `None`.
pub fn query(view: &str, params: &Value, replica: &Replica) -> Option<Value> {
    if !replica.built {
        return None;
    }
    match view {
        "home" => Some(home(replica)),
        "setup" => Some(setup(replica)),
        "inbox" => Some(inbox(replica)),
        "flag" => Some(flag(params, replica)),
        "evidence" => Some(evidence(params, replica)),
        "decision" => Some(decision(params, replica)), // md-x-int-own-home2
        "find" => Some(find(replica)),                  // md-x-int-own-home2
        _ => None,
    }
}

// ---- the kinds of flag ----------------------------------------------------------------------------------------------------

/// The page words for a kind of flag: the id the pages show, the group of LR 1.4a, and the title in both languages.
struct KindWords {
    id: &'static str,
    group: &'static str,
    en: &'static str,
    ur: &'static str,
}

const fn words(kind: FlagKind) -> KindWords {
    let (id, group, en, ur) = match kind {
        FlagKind::ChainBreak => ("chain_break", "integrity", "Break in the signed record chain", "دستخط شدہ ریکارڈ کی زنجیر میں خلل"),
        FlagKind::ConsistencyProofFailed => ("consistency_proof_failed", "integrity", "A consistency proof failed", "مطابقت کا ثبوت ناکام"),
        FlagKind::AttestationFailure => {
            ("attestation_failure", "integrity", "Device attestation failed at shift start", "شفٹ کے آغاز پر ڈیوائس کی تصدیق ناکام")
        }
        FlagKind::TimeAnchorContradiction => {
            ("time_anchor_contradiction", "integrity", "A time anchor contradicts the records", "وقت کا ایسا حوالہ جو ریکارڈ سے متضاد ہے")
        }
        FlagKind::MockLocation => ("mock_location", "integrity", "Mock location detected", "جعلی لوکیشن ملی"),
        FlagKind::ImplausibleSpeed => ("implausible_speed", "integrity", "Implausible speed between two fixes", "دو لوکیشنز کے درمیان ناممکن رفتار"),
        FlagKind::AccuracyTooGood => {
            ("accuracy_too_good", "integrity", "Location accuracy too good to be real", "لوکیشن کی درستگی جو حقیقی ہونے کے لیے حد سے زیادہ ہے")
        }
        FlagKind::ProviderDisagreement => {
            ("provider_disagreement", "integrity", "GNSS and network locations disagree", "GNSS اور نیٹ ورک لوکیشن میں اختلاف")
        }
        FlagKind::UniformCn0 => ("uniform_cn0", "integrity", "Uniform satellite signal strength", "سیٹلائٹ سگنل کی یکساں طاقت"),
        FlagKind::AgcDrop => ("agc_drop", "integrity", "Drop in the receiver gain level", "ریسیور گین میں کمی"),
        FlagKind::TimeGap => ("time_gap", "location", "Unexplained gap in time", "وقت میں بے وضاحت خلا"),
        FlagKind::CoverageGap => ("coverage_gap", "location", "A gap in location coverage", "لوکیشن ریکارڈ میں خلا"),
        FlagKind::StaleSampler => ("stale_sampler", "integrity", "Location recording went silent", "لوکیشن ریکارڈنگ کا خاموش یا پرانا ہونا"),
        FlagKind::PermissionChange => ("permission_change", "location", "App permissions changed", "ایپ کی اجازتوں میں تبدیلی"),
        FlagKind::LocationSettingChange => {
            ("location_setting_change", "location", "Phone location settings changed", "فون کی لوکیشن سیٹنگ میں تبدیلی")
        }
        FlagKind::ContradictedCrossing => {
            ("contradicted_crossing", "location", "A fence crossing that other evidence contradicts", "ایسا حد عبور جسے دوسرا ثبوت جھٹلاتا ہے")
        }
        FlagKind::ShiftCapPassed => ("shift_cap_passed", "location", "Duty passed the shift cap", "ڈیوٹی شفٹ کی حد سے آگے چلی گئی"),
        FlagKind::NoSelfie => ("no_selfie", "face", "No selfie at duty start", "مطلوبہ سیلفی کے بغیر ڈیوٹی کا دن"),
        FlagKind::FuelBundle => ("fuel_bundle", "fuel", "Bundle of fuel evidence", "ایندھن کے شواہد کا مجموعہ"),
        FlagKind::Driving => ("speeding_episode", "driving", "Driving event over the flag margin", "ڈرائیونگ کا واقعہ جو حد سے زیادہ ہے"),
    };
    KindWords { id, group, en, ur }
}

const fn level_id(level: IntegrityLevel) -> &'static str {
    match level {
        IntegrityLevel::Hardware => "L-hardware",
        IntegrityLevel::Unlocked => "L-unlocked",
        IntegrityLevel::Software => "L-software",
        IntegrityLevel::None => "L-none",
    }
}

/// Kinds that are evidence for the record only (MOV-033 and the signal checks): never urgent, never in the daily list.
const fn record_only(kind: FlagKind) -> bool {
    matches!(
        kind,
        FlagKind::AccuracyTooGood
            | FlagKind::ProviderDisagreement
            | FlagKind::UniformCn0
            | FlagKind::AgcDrop
            | FlagKind::TimeGap
            | FlagKind::CoverageGap
            | FlagKind::StaleSampler
            | FlagKind::PermissionChange
            | FlagKind::LocationSettingChange
    )
}

/// Where the owner meets a flag: a closed flag is on the record; a hard open flag is urgent; the other open flags are daily,
/// except the evidence-only kinds, which are on the record.
fn tier(f: &FlagEntry) -> &'static str {
    if !f.status.is_open() || record_only(f.kind) {
        "record"
    } else if f.grade == Grade::Hard || f.kind == FlagKind::Driving {
        // WATCH-002: a driving flag (DRIVE-004) is urgent.
        "urgent"
    } else {
        "daily"
    }
}

fn rule_text(grade: Grade) -> Value {
    match grade {
        Grade::Hard => t(
            "A hard flag: the evidence is strong. You can confirm a deduction, or dismiss the flag.",
            "مضبوط فلیگ: ثبوت مضبوط ہے۔ آپ کٹوتی کی تصدیق کر سکتے ہیں یا فلیگ خارج کر سکتے ہیں۔",
        ),
        Grade::Soft => t(
            "A soft flag: the evidence is shown for you to judge. You can confirm a deduction, or dismiss the flag.",
            "نرم فلیگ: ثبوت آپ کے فیصلے کے لیے دکھایا گیا ہے۔ آپ کٹوتی کی تصدیق کر سکتے ہیں یا فلیگ خارج کر سکتے ہیں۔",
        ),
    }
}

/// The deduction amount the page shows, in whole rupees: the confirmed figure of a confirmed flag, the owner's rules' proposal for
/// an open one, else `null` (not known yet; the owner types the figure in).
fn amount_pkr(r: &Replica, f: &FlagEntry) -> Value {
    match f.status {
        FlagStatus::Confirmed { minor } => json!(minor / PAISA_PER_PKR),
        FlagStatus::Open => r.proposals.get(&f.kind).map_or(Value::Null, |a| json!(a)),
        FlagStatus::Dismissed => Value::Null,
    }
}

fn flag_object(r: &Replica, f: &FlagEntry) -> Value {
    let w = words(f.kind);
    let amount = amount_pkr(r, f);
    json!({
        "id": flag_page_id(f.id),
        "kind": w.id,
        "group": w.group,
        "title": t(w.en, w.ur),
        "grade": if f.grade == Grade::Hard { "hard" } else { "soft" },
        "level": level_id(f.level),
        "eligible": f.status.is_open() && !amount.is_null(),
        "amount": amount,
        "rule": rule_text(f.grade),
        "status": f.status.as_str(),
        "tier": tier(f),
        "time": iso_time(f.at.unix_millis()),
    })
}

fn item(r: &Replica, f: &FlagEntry) -> Value {
    let w = words(f.kind);
    json!({
        "id": flag_page_id(f.id),
        "kind": w.id,
        "group": w.group,
        "title": t(w.en, w.ur),
        "time": iso_time(f.at.unix_millis()),
        "status": f.status.as_str(),
        "tier": tier(f),
        "go": ["flag", { "id": flag_page_id(f.id) }],
        "amount": amount_pkr(r, f),
    })
}

// ---- inbox, flag, evidence ------------------------------------------------------------------------------------------------

/// The three lists, newest first; closed flags stay on the record with their closed status.
fn lists(r: &Replica) -> [Vec<Value>; 3] {
    let mut out: [Vec<Value>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut flags: Vec<&FlagEntry> = r.flags.iter().collect();
    flags.sort_by(|a, b| b.at.cmp(&a.at).then(b.id.cmp(&a.id)));
    for f in flags {
        let slot = match tier(f) {
            "urgent" => 0,
            "daily" => 1,
            _ => 2,
        };
        out[slot].push(item(r, f));
    }
    // md-x-int-own-home2: the decisions waiting for the owner are daily; a traffic notice (TRAF-003) is urgent or daily.
    for d in r.home2.decisions.iter().filter(|d| d.status == DecisionStatus::Pending) {
        out[1].push(json!({
            "id": d.id, "kind": d.kind.as_str(), "title": decision_title(d.kind), "time": iso_time(d.at.unix_millis()),
            "status": "open", "tier": "daily", "go": ["decision", { "id": d.id }],
        }));
    }
    if let Some(e) = recent_emergency(r) {
        out[0].push(json!({
            "id": format!("em-{}", e.at_ms), "kind": "emergency", "title": emergency_title(e.kind), "time": iso_time(e.at_ms),
            "status": "open", "tier": "urgent", "go": ["live", {}],
        }));
    }
    for n in live_traffic(r) {
        let tier = if n.urgent { "urgent" } else { "daily" };
        out[if n.urgent { 0 } else { 1 }].push(json!({
            "id": n.id, "kind": "traffic", "title": t(&n.text_en, &n.text_ur), "time": iso_time(n.at_ms),
            "status": "open", "tier": tier, "go": ["day", {}],
        }));
    }
    for list in &mut out[..2] {
        list.sort_by(|a, b| b["time"].as_str().cmp(&a["time"].as_str()));
    }
    out
}

/// The traffic notices not yet expired at the replica's clock.
fn live_traffic(r: &Replica) -> impl Iterator<Item = &TrafficNotice> {
    r.home2.traffic.iter().filter(|n| n.expires_ms.is_none_or(|e| r.now_ms < e))
}

fn decision_title(kind: DecisionKind) -> Value {
    match kind {
        DecisionKind::Profile => t("Check the driver's profile", "ڈرائیور کی پروفائل دیکھیں"),
        DecisionKind::Phone => t("Approve a new phone for the driver?", "ڈرائیور کے نئے فون کی منظوری؟"),
    }
}

// ---- decision and find (md-x-int-own-home2) ---------------------------------------------------------------------------------

fn act(outcome: &str, en: &str, ur: &str, kind: &str) -> Value {
    json!({ "outcome": outcome, "label": t(en, ur), "kind": kind })
}

/// What one decision shows. A decision that is not there, or no longer waits, is `resolved` with no acts.
fn decision(params: &Value, r: &Replica) -> Value {
    let wanted = ["id", "decisionId"].iter().find_map(|k| params.get(*k).and_then(Value::as_str));
    let found = match wanted {
        Some(id) => r.home2.decisions.iter().find(|d| d.id == id),
        None => r.home2.decisions.iter().find(|d| d.status == DecisionStatus::Pending),
    };
    let Some(d) = found else {
        return json!({
            "id": wanted, "type": null, "title": t("Nothing waiting here", "یہاں کچھ منتظر نہیں"), "who": null, "time": null,
            "evidence": [], "acts": [], "resolved": true,
        });
    };
    let pending = d.status == DecisionStatus::Pending;
    let evidence = match d.kind {
        DecisionKind::Profile => vec![json!({ "label": t("Terms", "شرائط"), "value": "accepted by the driver" })],
        DecisionKind::Phone => vec![
            json!({ "label": t("Asked at", "وقت"), "value": iso_time(d.at.unix_millis()) }),
            json!({ "label": t("Chain mark", "چین کا نشان"), "value": "new-device chain" }),
        ],
    };
    let acts = match (pending, d.kind) {
        (false, _) => Vec::new(),
        (true, DecisionKind::Profile) => vec![act("accept", "Accept", "قبول", "primary"), act("decline", "Decline", "مسترد", "secondary")],
        (true, DecisionKind::Phone) => vec![act("approve", "Approve", "منظور", "primary"), act("decline", "Decline", "مسترد", "secondary")],
    };
    json!({
        "id": d.id, "type": d.kind.as_str(), "title": decision_title(d.kind), "who": null, "time": iso_time(d.at.unix_millis()),
        "evidence": evidence, "acts": acts, "resolved": !pending,
    })
}

/// FIND-001: an open session shows the driver's last relayed position as a distance range and a bearing from the owner's own;
/// without a fix of either it is `noFix`; after 15 minutes, or once the driver's phone wrote its record, it is `ended`.
fn find(r: &Replica) -> Value {
    let (whatsapp, phone) = (false, Value::Null);
    let Some(f) = r.home2.find else {
        return json!({
            "mode": "noFix", "bearingDeg": null, "distanceMin": null, "distanceMax": null, "ownAccM": null, "driverAccM": null,
            "secondsLeft": 0, "parked": null, "whatsapp": whatsapp, "phone": phone,
        });
    };
    let left = (FIND_MAX_MS - (r.now_ms - f.started_ms)).max(0) / 1000;
    let ended = left == 0 || r.home2.find_closed.contains(&f.session);
    let (bearing, min, max) = match (f.driver, f.own) {
        (Some(d), Some(o)) => {
            let (dist, bearing) = distance_and_bearing(o, d);
            let slack = f64::from(d.accuracy_m) + f64::from(o.accuracy_m);
            (json!(bearing.round()), json!((dist - slack).max(0.0).round()), json!((dist + slack).round()))
        }
        _ => (Value::Null, Value::Null, Value::Null),
    };
    let mode = match (ended, f.driver, f.own) {
        (true, ..) => "ended",
        (_, None, _) | (_, _, None) => "noFix",
        (_, Some(d), _) if d.accuracy_m > FIND_LOW_ACCURACY_M => "lowAccuracy",
        (_, Some(_), Some(_)) if max.as_f64().is_some_and(|m| m <= FIND_CLOSE_M) => "close",
        _ => "live",
    };
    json!({
        "mode": mode, "bearingDeg": bearing, "distanceMin": min, "distanceMax": max,
        "ownAccM": f.own.map(|p| p.accuracy_m), "driverAccM": f.driver.map(|p| p.accuracy_m),
        "secondsLeft": if ended { 0 } else { left }, "parked": null, "whatsapp": whatsapp, "phone": phone,
        "ownPoint": f.own.map(point_degrees), "driverPoint": f.driver.map(point_degrees),
    })
}

/// A find fix as `{lat, lng}` in degrees (md-x-int-w3-owner: the owner page draws both points).
fn point_degrees(p: FindPoint) -> Value {
    json!({ "lat": f64::from(p.lat_e7) / 1e7, "lng": f64::from(p.lon_e7) / 1e7 })
}

/// A find session lasts 15 minutes (FIND-002).
const FIND_MAX_MS: i64 = 15 * 60_000;
/// A driver fix worse than this is shown as low accuracy.
const FIND_LOW_ACCURACY_M: u32 = 100;
/// The farthest end of the range at which the page says "close".
const FIND_CLOSE_M: f64 = 60.0;

/// Metres and the compass bearing (degrees from north) from `from` to `to`, on a flat patch (a find is a few hundred metres).
fn distance_and_bearing(from: FindPoint, to: FindPoint) -> (f64, f64) {
    let (lat1, lat2) = (f64::from(from.lat_e7) / 1e7, f64::from(to.lat_e7) / 1e7);
    let north = (lat2 - lat1) * 111_320.0;
    let east = (f64::from(to.lon_e7) - f64::from(from.lon_e7)) / 1e7 * 111_320.0 * ((lat1 + lat2) / 2.0).to_radians().cos();
    let bearing = east.atan2(north).to_degrees().rem_euclid(360.0);
    (north.hypot(east), bearing)
}

fn inbox(r: &Replica) -> Value {
    let [urgent, daily, record] = lists(r);
    json!({ "urgent": urgent, "daily": daily, "record": record })
}

fn flag_of<'a>(params: &Value, r: &'a Replica) -> Option<&'a FlagEntry> {
    let given = ["id", "flagId"].iter().find_map(|k| params.get(*k).and_then(Value::as_str));
    match given {
        Some(id) => r.flag(id),
        None => r.flags.iter().find(|f| f.status.is_open()).or_else(|| r.flags.first()),
    }
}

fn flag(params: &Value, r: &Replica) -> Value {
    flag_of(params, r).map_or(Value::Null, |f| flag_object(r, f))
}

fn evidence(params: &Value, r: &Replica) -> Value {
    let Some(f) = flag_of(params, r) else { return Value::Null };
    let w = words(f.kind);
    let mut records = vec![(
        f.at.unix_millis(),
        json!({
            "time": iso_time(f.at.unix_millis()),
            "label": t(&format!("Flag raised: {}", w.id.replace('_', " ")), &format!("فلیگ: {}", w.id)),
            "value": w.en,
        }),
    )];
    let mut chain_ok = true;
    for id in &f.records {
        chain_ok &= r.chain_ok.get(&id.device()).copied().unwrap_or(false);
        match r.notes.get(id) {
            Some(n) => records.push((
                n.at.unix_millis(),
                json!({ "time": iso_time(n.at.unix_millis()), "label": t(&n.label_en, &n.label_ur), "value": n.value }),
            )),
            None => {
                chain_ok = false;
                records.push((
                    f.at.unix_millis(),
                    json!({
                        "time": iso_time(f.at.unix_millis()),
                        "label": t("Record not on this phone yet", "ریکارڈ ابھی اس فون پر نہیں"),
                        "value": format!("{:032x}-{}", id.device().as_u128(), id.seq().get()),
                    }),
                ));
            }
        }
    }
    records.sort_by_key(|(at, _)| *at);
    let photos: Vec<Value> = f
        .media
        .iter()
        .map(|m| {
            let hash: String = m.content_id.iter().map(|b| format!("{b:02x}")).collect();
            json!({ "label": t("Photo from the driver", "ڈرائیور کی فوٹو"), "hash": format!("sha256:{hash}") })
        })
        .collect();
    let rule = rule_text(f.grade);
    json!({
        "flagId": flag_page_id(f.id),
        "records": records.into_iter().map(|(_, v)| v).collect::<Vec<_>>(),
        "proofs": {
            "integrity": level_id(f.level),
            "witnessed": matches!(f.level, IntegrityLevel::Hardware | IntegrityLevel::Unlocked),
            "chainOk": chain_ok,
        },
        "photos": photos,
        "readings": [],
        "explanation": t(
            &format!("The app only shows what happened and does not decide. {}", rule["en"].as_str().unwrap_or_default()),
            &format!("ایپ صرف دکھاتی ہے، فیصلہ نہیں کرتی۔ {}", rule["ur"].as_str().unwrap_or_default()),
        ),
    })
}

// ---- setup and home -------------------------------------------------------------------------------------------------------

const STEPS: [&str; 9] = ["signup", "invite", "profile", "contract", "places", "shifts", "vehicle", "pay", "face"];

fn step_title(id: &str) -> Value {
    match id {
        "signup" => t("Create your account", "اکاؤنٹ بنائیں"),
        "invite" => t("Invite your driver", "ڈرائیور کو مدعو کریں"),
        "profile" => t("Check the driver's profile", "ڈرائیور کی پروفائل دیکھیں"),
        "contract" => t("Driver accepts the contract", "ڈرائیور معاہدہ قبول کرے"),
        "places" => t("Add your places", "جگہیں شامل کریں"),
        "shifts" => t("Set the working week", "کام کا ہفتہ طے کریں"),
        "vehicle" => t("Add the car", "گاڑی شامل کریں"),
        "pay" => t("Set up pay", "تنخواہ کی ترتیب"),
        _ => t("Face check enrolment", "چہرے کی تصدیق کا اندراج"),
    }
}

fn step_sub(id: &str, waiting_for_driver: bool) -> Value {
    match id {
        "signup" => t("Role and passkey", "کردار اور پاس کی"),
        "invite" => t("Show the code to your driver. It works for 10 minutes.", "کوڈ ڈرائیور کو دکھائیں۔ 10 منٹ چلتا ہے۔"),
        "profile" if waiting_for_driver => t("Waiting for the driver to join", "ڈرائیور کے شامل ہونے کا انتظار"),
        "profile" => t("Five documents to look at", "پانچ دستاویزات دیکھنی ہیں"),
        "contract" => t("Duty cannot start until he accepts", "جب تک وہ قبول نہ کرے ڈیوٹی شروع نہیں"),
        "places" => t("Home, school, office, fuel station", "گھر، اسکول، دفتر، پمپ"),
        "shifts" => t("Which days and hours he works", "کون سے دن اور اوقات"),
        "vehicle" => t("Fuel type and the car's parking fence", "ایندھن کی قسم اور پارکنگ کی حد"),
        "pay" => t("Period, floor and when he can answer", "مدت، کم از کم رقم، جواب کی مدت"),
        _ => t("A short code, only if face checks need it", "مختصر کوڈ، صرف ضرورت ہو تو"),
    }
}

/// The page and parameters each step opens.
fn step_go(id: &str) -> (&'static str, Value) {
    match id {
        "signup" => ("setup-signup", json!({})),
        "invite" => ("setup-invite", json!({})),
        "profile" => ("decision", json!({ "id": "dec-profile-1" })),
        "contract" => ("hh-driver", json!({})),
        "places" => ("edit-place", json!({ "id": null, "setup": true })),
        "shifts" => ("edit-shift", json!({ "id": "sh-1", "setup": true })),
        "vehicle" => ("edit-vehicle", json!({ "id": null, "setup": true })),
        "pay" => ("edit-rule", json!({ "group": "pay", "setup": true })),
        _ => ("setup-face", json!({})),
    }
}

/// The chain of setup steps. What the records show is `done`: the account (the replica was built for an owner device), the
/// driver (a second device wrote records, so he joined and his profile came through) and the shift plan. A step no record shows
/// is `available` once the driver joined and `blocked` before; the face step is not needed (no face check is asked for).
fn setup(r: &Replica) -> Value {
    let joined = r.driver.is_some();
    let steps: Vec<Value> = STEPS
        .iter()
        .map(|id| {
            let state = match *id {
                "signup" => "done",
                "invite" if joined => "done",
                "invite" => "available",
                "profile" if joined => "done",
                "shifts" if r.shift_plan_published => "done",
                "contract" | "places" | "shifts" | "vehicle" | "pay" if joined => "available",
                _ => "blocked",
            };
            let (page, params) = step_go(id);
            let mut s = json!({
                "id": id,
                "title": step_title(id),
                "sub": step_sub(id, !joined),
                "state": state,
                "page": page,
                "params": params,
            });
            if *id == "face" {
                s["notNeeded"] = json!(true);
            }
            s
        })
        .collect();
    let counted: Vec<&Value> = steps.iter().filter(|s| s.get("notNeeded").is_none()).collect();
    let done = counted.iter().filter(|s| s["state"] == "done").count();
    json!({ "steps": steps, "done": done, "total": counted.len() })
}

/// Today's line of the home page. Only what the records show is stated; a figure no record gives is `null`.
fn today(r: &Replica) -> Value {
    let unknown = json!({ "state": null, "place": null, "verdict": null, "lateMin": null, "lastSyncMin": null, "neutral": true });
    let (Some(_), Some(day)) = (r.driver, local_date(r.now_ms)) else { return unknown };
    let rules = r.rules.in_force(day);
    let planned_start = rules.and_then(|rs| rs.planned_segments(day).ok()).and_then(|p| p.first().map(|(s, _)| s.unix_millis()));
    let grace_ms = rules.map_or(0, |rs| i64::from(rs.grace().get()) * 60_000);
    let cap_ms = i64::from(DEFAULT_SHIFT_CAP.get()) * 60_000;

    let mut todays: Vec<&Session> = r.sessions.iter().filter(|s| local_date(s.start.unix_millis()) == Some(day)).collect();
    todays.sort_by_key(|s| s.start);
    let open = todays.iter().rev().find(|s| s.end.is_none());

    let state = match (open, todays.is_empty(), rules.is_some(), planned_start.is_some()) {
        (Some(s), ..) if r.now_ms - s.start.unix_millis() > cap_ms => "openPastCap",
        // On duty, but no record says whether the car moves: not known.
        (Some(_), ..) => "unknown",
        (None, false, ..) => "off",
        (None, true, false, _) => "unknown",
        (None, true, true, true) => "notStarted",
        (None, true, true, false) => "rest",
    };
    let (verdict, late_min) = match (todays.first(), planned_start) {
        (Some(first), Some(p)) => {
            let after = first.start.unix_millis() - p;
            if after > grace_ms { (json!("late"), json!(after / 60_000)) } else { (json!("present"), json!(0)) }
        }
        (Some(_), None) => (json!("present"), Value::Null),
        (None, Some(p)) if r.now_ms <= p + grace_ms => (json!("pending"), Value::Null),
        (None, Some(p)) => (json!("late"), json!((r.now_ms - p) / 60_000)),
        (None, None) => (Value::Null, Value::Null),
    };
    let last_sync = r.last_driver_record_ms.map_or(Value::Null, |ms| json!(((r.now_ms - ms) / 60_000).max(0)));
    json!({ "state": state, "place": null, "verdict": verdict, "lateMin": late_min, "lastSyncMin": last_sync, "neutral": false })
}

fn home(r: &Replica) -> Value {
    let [urgent, daily, record] = lists(r);
    let open = |list: &[Value]| list.iter().filter(|i| i["status"] == "open").count();
    let top = urgent.iter().chain(daily.iter()).find(|i| i["status"] == "open").map_or(Value::Null, |i| {
        json!({ "kind": i["kind"], "text": i["title"], "id": i["id"], "tier": i["tier"], "go": i["go"] })
    });
    let joined = r.driver.is_some();
    let day_mode = joined && r.shift_plan_published;
    json!({
        "mode": if day_mode { "day" } else { "setup" },
        "today": today(r),
        "needs": { "urgent": open(&urgent), "daily": open(&daily), "record": open(&record), "top": top },
        "emergency": recent_emergency(r).map(emergency_object),
        "driver": { "name": null, "joined": joined, "whatsapp": false, "phone": null },
        "money": { "waiting": 0, "worst": "none", "payday": null },
        "setup": setup(r),
        "offline": false,
        "stage": if day_mode { "live" } else { "setup" },
    })
}

// ---- the driver's emergency (WATCH-009, md-x-int-own-home2) ------------------------------------------------------------------

/// An emergency counts for 24 hours; there is no way to close one, it is "not a flag".
const EMERGENCY_WINDOW_MS: i64 = 24 * 60 * 60_000;

fn recent_emergency(r: &Replica) -> Option<&EmergencyNote> {
    r.home2.emergencies.iter().filter(|e| r.now_ms - e.at_ms <= EMERGENCY_WINDOW_MS).max_by_key(|e| e.at_ms)
}

const fn emergency_kind(code: u8) -> &'static str {
    match code {
        0 => "accident",
        1 => "breakdown",
        _ => "other",
    }
}

fn emergency_title(code: u8) -> Value {
    match code {
        0 => t("The driver reports an accident", "ڈرائیور نے حادثے کی اطلاع دی"),
        1 => t("The driver reports a breakdown", "ڈرائیور نے خرابی کی اطلاع دی"),
        _ => t("The driver reports an emergency", "ڈرائیور نے ہنگامی صورتحال کی اطلاع دی"),
    }
}

fn emergency_object(e: &EmergencyNote) -> Value {
    json!({
        "kind": emergency_kind(e.kind),
        "time": iso_time(e.at_ms),
        "place": format!("{:.5}, {:.5}", f64::from(e.lat_e7) / 1e7, f64::from(e.lon_e7) / 1e7),
        "phone": null,
    })
}
