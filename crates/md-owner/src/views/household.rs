//! Owner unit: md-x-int-own-household
//! The household views (K1): household, hh-driver, hh-places, hh-car, vehicle, hh-rules, delegates, export, end-employment and
//! spot-check, in the shape of `MD_STANDIN.views` (`prototype/owner-ui/data/stand-in.js:73-98`), read from the Replica: the shift plan
//! (`Replica::rules`), the household facts the owner wrote (`Replica::hh`, see commands/household.rs) and the pay book.
//!
//! What no record holds is `null` (or empty) rather than made up: the driver's name and licence (the driver's profile is not a
//! record yet), the consent list, the checklist list (the workflow book keeps its templates private), the fuel fills of a car, the
//! delegates' decisions and the map pack.

use jiff::civil::Weekday;
use md_attendance::duty::DEFAULT_SHIFT_CAP;
use md_attendance::rules::RuleSet;
use serde_json::{Map, Value, json};

use crate::commands::household::{FUEL_TYPES, RECORD_TYPES, Topic};
use crate::replica::{Replica, iso_time, local_date};
use crate::views::money::account_balances;

const WEEK: [Weekday; 7] =
    [Weekday::Monday, Weekday::Tuesday, Weekday::Wednesday, Weekday::Thursday, Weekday::Friday, Weekday::Saturday, Weekday::Sunday];

/// The answer of a household view for `view`, else `None`. A replica that was never built answers `None` (`notBuilt`).
pub fn query(view: &str, params: &Value, replica: &Replica) -> Option<Value> {
    if !replica.built {
        return None;
    }
    match view {
        "household" => Some(household(replica)),
        "hh-driver" => Some(hh_driver(replica)),
        "hh-places" => Some(hh_places(replica)),
        "hh-car" => Some(hh_car(replica)),
        "vehicle" => Some(vehicle(params, replica)),
        "hh-rules" => Some(hh_rules(replica)),
        "delegates" => Some(delegates(replica)),
        "export" => Some(export(params, replica)),
        "end-employment" => Some(end_employment(replica)),
        "spot-check" => Some(spot_check(params, replica)),
        _ => None,
    }
}

/// A bilingual text `{en, ur}` (the Urdu is a draft for layout, as in the stand-in).
fn t(en: &str, ur: &str) -> Value {
    json!({ "en": en, "ur": ur })
}

/// Whole rupees for the pages; the pay book keeps paisa.
fn pkr(minor: i64) -> Value {
    if minor % 100 == 0 { json!(minor / 100) } else { json!(minor as f64 / 100.0) }
}

fn hex(id: u128) -> String {
    format!("{id:032x}")
}

/// The current values of a rule group, or an empty map when the owner never saved it.
fn rule_values(r: &Replica, group: &str) -> Map<String, Value> {
    r.hh.facts.current(Topic::Rule, group).and_then(|b| b["values"].as_object()).cloned().unwrap_or_default()
}

/// `defaults` with every value the owner saved (null means "not set": the default stays, except `keep_null`).
fn over(defaults: Value, saved: &Map<String, Value>, keep_null: &[&str]) -> Value {
    let mut out = defaults;
    for (key, value) in saved {
        if !value.is_null() || keep_null.contains(&key.as_str()) {
            out[key.as_str()] = value.clone();
        }
    }
    out
}

// ---- the shift plan -----------------------------------------------------------------------------------------------------------

fn clock(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

fn shift_summary(rules: &RuleSet) -> Value {
    let days = WEEK.iter().filter(|d| rules.mask().works_on(**d)).count();
    match rules.segments().first() {
        Some(s) => t(&format!("{days} days a week, {} to {}", clock(s.start().get()), clock(s.end().get())), &format!("ہفتے میں {days} دن، {} سے {}", clock(s.start().get()), clock(s.end().get()))),
        None => t("No hours", "اوقات نہیں"),
    }
}

/// The shift plan in force today (or the newest one) in the `hh-places.shift` shape.
fn shift(r: &Replica) -> Option<Value> {
    let versions = r.rules.versions();
    let current = local_date(r.now_ms).and_then(|d| r.rules.in_force(d)).or_else(|| versions.last())?;
    let segment = current.segments().first()?;
    let history: Vec<Value> = versions
        .iter()
        .filter(|v| v.valid_from() < current.valid_from())
        .map(|v| json!({ "validFrom": v.valid_from().to_string(), "summary": shift_summary(v) }))
        .collect();
    Some(json!({
        "id": "sh-1",
        "days": WEEK.iter().map(|d| if current.mask().works_on(*d) { "work" } else { "rest" }).collect::<Vec<_>>(),
        "start": clock(segment.start().get()),
        "end": clock(segment.end().get()),
        "graceMin": current.grace().get(),
        "capH": f64::from(DEFAULT_SHIFT_CAP.get()) / 60.0,
        "overnight": segment.is_overnight(),
        "split": current.segments().len() > 1,
        "validFrom": current.valid_from().to_string(),
        "history": history,
    }))
}

// ---- household, driver, places ------------------------------------------------------------------------------------------------

fn household(r: &Replica) -> Value {
    let f = &r.hh.facts;
    let places = f.list(Topic::Place).len();
    let vehicles = f.list(Topic::Vehicle).len();
    let setup = crate::views::home::query("setup", &json!({}), r).unwrap_or(Value::Null);
    let steps: Vec<&Value> = setup["steps"].as_array().map(|s| s.iter().filter(|s| s.get("notNeeded").is_none()).collect()).unwrap_or_default();
    let done = steps
        .iter()
        .filter(|s| {
            s["state"] == "done"
                || match s["id"].as_str() {
                    Some("places") => places > 0,
                    Some("vehicle") => vehicles > 0,
                    Some("pay") => f.current(Topic::Rule, "pay").is_some(),
                    _ => false,
                }
        })
        .count();
    json!({
        "driver": { "name": null, "licence": null },
        "places": places,
        "shifts": usize::from(shift(r).is_some()),
        "vehicles": vehicles,
        "setupDone": done,
        "setupTotal": steps.len(),
    })
}

fn hh_driver(r: &Replica) -> Value {
    let face = over(json!({ "mode": "off", "perShift": false, "randomRechecks": 0, "keepPhotos": false }), &rule_values(r, "face"), &[]);
    let phones: Vec<Value> = r
        .driver
        .map(|d| {
            let last = r.last_driver_record_ms.map_or(Value::Null, |ms| json!(((r.now_ms - ms) / 60_000).max(0)));
            vec![json!({ "id": hex(d.as_u128()), "approved": true, "lastSyncMin": last })]
        })
        .unwrap_or_default();
    json!({
        "name": null, "photo": null, "licence": null, "phones": phones, "consent": [], "face": face,
        "whatsapp": false, "phone": null, "contract": "none",
    })
}

fn hh_places(r: &Replica) -> Value {
    let places: Vec<Value> = r
        .hh
        .facts
        .list(Topic::Place)
        .into_iter()
        .map(|(id, b)| {
            json!({
                "id": id, "name": b["name"], "kind": b["kind"], "radiusM": b["radiusM"], "fuelStation": b["fuelStation"],
                "lat": b["lat"], "lng": b["lng"], "polygon": b.get("polygon").cloned().unwrap_or(Value::Null),
            })
        })
        .collect();
    json!({ "places": places, "shift": shift(r), "checklists": [] })
}

// ---- cars ----------------------------------------------------------------------------------------------------------------------

fn vehicle_entry(id: &str, b: &Value) -> Value {
    json!({ "id": id, "name": b["name"], "plate": b["plate"], "fuelType": b["fuelType"], "tankL": b["tankL"], "kmPerL": b["kmPerL"], "driver": b["driver"], "fence": b["fence"] })
}

fn hh_car(r: &Replica) -> Value {
    let vehicles: Vec<Value> = r.hh.facts.list(Topic::Vehicle).into_iter().map(|(id, b)| vehicle_entry(id, b)).collect();
    let from = r.hh.facts.current(Topic::Rule, "fuel").map_or(Value::Null, |b| b["validFrom"].clone());
    let fuel = rule_values(r, "fuel");
    let prices: Vec<Value> = FUEL_TYPES
        .iter()
        .filter_map(|k| fuel.get(*k).filter(|v| !v.is_null()).map(|rs| json!({ "type": k, "rs": rs, "from": from })))
        .collect();
    // D-30: 10 km/h over the limit, 100 km/h, until the owner says otherwise.
    let driving = over(json!({ "toleranceKmh": 10, "maxKmh": 100, "marginKmh": 10 }), &rule_values(r, "driving"), &[]);
    json!({ "vehicles": vehicles, "fuelPrices": prices, "driving": driving })
}

fn vehicle(params: &Value, r: &Replica) -> Value {
    let f = &r.hh.facts;
    let list = f.list(Topic::Vehicle);
    let wanted = params.get("id").and_then(Value::as_str);
    let found = list.iter().find(|(id, _)| Some(*id) == wanted).or_else(|| list.first());
    let Some((id, b)) = found else {
        return json!({
            "id": wanted, "name": null, "plate": null, "baselineKmPerL": null, "baseline": null,
            "fills": [], "odometer": [], "service": [], "fuelType": null, "tankL": null,
        });
    };
    let of_car = |topic: Topic| -> Vec<&Value> { f.list(topic).into_iter().map(|(_, v)| v).filter(|v| v["vehicleId"] == *id).collect() };
    let mut service: Vec<&Value> = of_car(Topic::Service);
    service.sort_by(|a, c| c["date"].as_str().cmp(&a["date"].as_str()));
    let odometer: Vec<Value> = spot_checks(r, id)
        .iter()
        .rev()
        .map(|(at, b)| json!({ "date": iso_time(*at).get(..10), "km": b["typed"], "kind": "spotCheck" }))
        .collect();
    json!({
        "id": id, "name": b["name"], "plate": b["plate"], "baselineKmPerL": b["kmPerL"], "baseline": "provisional",
        "fills": [], "odometer": odometer,
        "service": service.iter().map(|s| json!({ "date": s["date"], "label": s["label"], "km": s["km"] })).collect::<Vec<_>>(),
        "fuelType": b["fuelType"], "tankL": b["tankL"],
    })
}

/// The odometer checks of a car, oldest first, with the time each was first written.
fn spot_checks<'a>(r: &'a Replica, vehicle: &str) -> Vec<(i64, &'a Value)> {
    let f = &r.hh.facts;
    let mut out: Vec<(i64, &Value)> = f
        .list(Topic::SpotCheck)
        .into_iter()
        .filter(|(_, b)| b["vehicleId"] == vehicle)
        .filter_map(|(key, b)| key.rsplit('/').next().and_then(|ms| i64::from_str_radix(ms, 16).ok()).map(|at| (at, b)))
        .collect();
    out.sort_by_key(|(at, _)| *at);
    out
}

fn spot_check(params: &Value, r: &Replica) -> Value {
    let list = r.hh.facts.list(Topic::Vehicle);
    let wanted = params.get("id").or_else(|| params.get("vehicleId")).and_then(Value::as_str);
    let Some((id, b)) = list.iter().find(|(id, _)| Some(*id) == wanted).or_else(|| list.first()) else {
        return json!({ "vehicle": null, "lastKm": null, "lastAt": null, "reading": null });
    };
    let newest = spot_checks(r, id).last().copied();
    // A reading taken today is the one the page shows as taken; an older one is only the last known figure.
    let today = newest.filter(|(at, _)| local_date(*at) == local_date(r.now_ms));
    json!({
        "vehicle": { "id": id, "name": b["name"] },
        "lastKm": newest.map(|(_, b)| b["typed"].clone()),
        "lastAt": newest.map(|(at, _)| iso_time(at)),
        "reading": today.map(|(at, b)| json!({ "km": b["typed"], "at": iso_time(at) })),
    })
}

// ---- rules and delegates --------------------------------------------------------------------------------------------------------

fn hh_rules(r: &Replica) -> Value {
    let f = &r.hh.facts;
    let defaults = json!({ "period": "monthly", "cut": "18:00", "floor": null, "ackHours": 72, "advances": false, "rate": null });
    let mut pay = over(defaults, &rule_values(r, "pay"), &["floor", "rate"]);
    pay["validFrom"] = f.current(Topic::Rule, "pay").map_or(Value::Null, |b| b["validFrom"].clone());
    pay["history"] = Value::Array(
        f.earlier(Topic::Rule, "pay").iter().map(|(_, b)| json!({ "validFrom": b["validFrom"], "summary": b["summary"] })).collect(),
    );
    let tiers = over(
        json!({
            "urgent": ["mock_location", "emergency", "not_received"],
            "daily": ["coverage_gap", "face_no_verify", "price_above_notified", "done_with_gaps", "consent_withdrawn", "traffic"],
            "record": ["clock_drift", "root_signal", "speeding_episode", "late", "short_rest"],
        }),
        &rule_values(r, "alerts"),
        &[],
    );
    let breaches: Vec<Value> = r
        .hh
        .breaches
        .iter()
        .map(|b| {
            let state = match b.notified_at {
                Some(_) => "notified",
                None if r.now_ms > b.notify_by.unix_millis() => "overdue",
                None => "open",
            };
            json!({
                "detectedAt": iso_time(b.detected_at.unix_millis()),
                "notifyBy": iso_time(b.notify_by.unix_millis()),
                "notifiedAt": b.notified_at.map(|n| iso_time(n.unix_millis())),
                "state": state,
            })
        })
        .collect();
    json!({
        "pay": pay, "tiers": tiers, "delegates": live_delegates(r).len(), "mapStorageMb": 0,
        "mapPack": { "state": "notDownloaded", "mb": 0 }, "breaches": breaches,
    })
}

/// The delegates who were not removed: (id, body).
fn live_delegates(r: &Replica) -> Vec<(&str, &Value)> {
    r.hh.facts.list(Topic::Delegate).into_iter().filter(|(_, b)| b["revoked"] != json!(true)).collect()
}

fn delegates(r: &Replica) -> Value {
    let live = live_delegates(r);
    let label = |id: &str| match id {
        "location" => t("Live position", "لائیو لوکیشن"),
        "flags" => t("Flags", "فلیگ"),
        "pay" => t("Pay and money", "تنخواہ اور رقم"),
        "records" => t("Day records", "روزانہ ریکارڈ"),
        _ => t("Face checks", "چہرے کی تصدیق"),
    };
    json!({
        "people": live.iter().map(|(id, b)| json!({ "id": id, "name": b["name"], "types": b["types"] })).collect::<Vec<_>>(),
        "recordTypes": RECORD_TYPES.iter().map(|id| json!({ "id": id, "label": label(id) })).collect::<Vec<_>>(),
        "decisions": [],
        "invited": live.iter().filter(|(_, b)| b["invited"] == json!(true)).map(|(id, b)| json!({ "id": id, "name": b["name"], "code": null })).collect::<Vec<_>>(),
    })
}

// ---- export and the end of the employment --------------------------------------------------------------------------------------

fn export(params: &Value, r: &Replica) -> Value {
    let pick = |key: &str| params.get(key).filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null);
    json!({
        "what": [t("Day records and trips", "روزانہ ریکارڈ اور سفر"), t("Flags and evidence", "فلیگ اور ثبوت"), t("Pay runs, payments and ledger", "تنخواہ، ادائیگیاں اور لیجر")],
        "vehicles": r.hh.facts.list(Topic::Vehicle).iter().map(|(id, b)| json!({ "id": id, "name": b["name"] })).collect::<Vec<_>>(),
        "drivers": r.driver.map(|d| vec![json!({ "id": hex(d.as_u128()), "name": t("Driver", "ڈرائیور") })]).unwrap_or_default(),
        "filters": { "vehicle": pick("vehicle"), "driver": pick("driver") },
        "rows": r.hh.records,
    })
}

fn end_employment(r: &Replica) -> Value {
    let ended = r.hh.facts.current(Topic::Employment, "employment");
    let choice = ended.map_or("whole", |b| if b["loanChoice"] == "instalments" { "instalments" } else { "whole" });
    // The pay book gives what is owed to the driver (account 7) and what he still owes on loans (account 9).
    let book = r.driver.and(account_balances(r));
    let (owed, loan) = book.as_ref().map_or((0, 0), |bal| (bal.get(&7).copied().unwrap_or(0), bal.get(&9).copied().unwrap_or(0)));
    let lines = if book.is_some() {
        vec![
            json!({ "label": t("Pay to date", "اب تک کی تنخواہ"), "amount": pkr(owed), "source": "pay book, wages payable" }),
            json!({ "label": t("Loan remainder", "قرض کی باقی رقم"), "amount": pkr(-loan), "source": "pay book, loans" }),
        ]
    } else {
        Vec::new()
    };
    let net = owed - loan;
    json!({
        "driver": null, "lines": lines, "net": pkr(net),
        "loanRemainder": { "amount": pkr(loan), "choice": choice, "instalment": 0 },
        "ended": ended.is_some(), "lastDay": ended.map_or(Value::Null, |b| b["lastDay"].clone()), "debtShown": net < 0,
    })
}
