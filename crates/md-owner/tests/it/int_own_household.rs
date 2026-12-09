//! Owner unit: md-x-int-own-household. Tests int_own_household_001 to 005 are written here by that unit.
//!
//! A command leaves its record writes on `CommandCtx::writes`; the host signs and uploads them (cycle.rs). These tests do what the host
//! does with a dummy signature (a `Replica` trusts the signatures the log already checked, and md-owner has no P-256 dependency to
//! check them with): every write becomes the next record of the owner's chain, and the replica is built again from all the records,
//! so each view is read from records, as it is on the phone.

use std::cell::RefCell;

use md_attendance::rules::{MinuteOfDay, RuleSet, Segment, WeekMask, ZoneId};
use md_attendance::x_record_kinds::ShiftPlanPublished;
use md_consent::x_consent::BreachNoticeRecord;
use md_owner::commands::household::{HouseholdFact, Topic, parse_fact_write};
use md_owner::{CommandCtx, Replica, handle, query};
use md_records::chain::GENESIS;
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use serde_json::{Value, json};

const HOUSEHOLD: HouseholdId = HouseholdId::from_u128(0x4d59_0002);
const OWNER: DeviceId = DeviceId::from_u128(0x0a);
const DRIVER: DeviceId = DeviceId::from_u128(0xd1);

fn now() -> i64 {
    "2026-12-09T12:00:00+05:00".parse::<jiff::Timestamp>().expect("a time").as_millisecond()
}

/// One device's chain of records, kept as encoded bytes.
struct Chain {
    device: DeviceId,
    records: RefCell<Vec<Vec<u8>>>,
}

impl Chain {
    fn new(device: DeviceId) -> Self {
        Self { device, records: RefCell::new(Vec::new()) }
    }

    /// The next record of this chain (what md-core's private writer does, with a dummy signature).
    fn put<K: RecordKind>(&self, wall_ms: i64, kind: &K) {
        let mut records = self.records.borrow_mut();
        let (seq, prev, lamport) = match records.last() {
            None => (Seq::new(1), GENESIS, 1),
            Some(bytes) => {
                let last = Envelope::decode(bytes).expect("decode");
                (Seq::new(last.id.seq().get() + 1), last.hash().expect("hash"), last.lamport + 1)
            }
        };
        let times = TimeFields { elapsed_realtime_ms: u64::try_from(wall_ms).unwrap_or(0), boot_id: 1, wall: Timestamp::from_unix_millis(wall_ms), gnss: None, last_anchor: None };
        let mut env = Envelope::new(RecordId::new(self.device, seq), lamport, prev, HOUSEHOLD, AuthorId(self.device.as_u128()), KeyId(1), 1, times, None, None, kind)
            .expect("envelope");
        env.signature = vec![7; 64];
        records.push(env.encode().expect("encode"));
    }

    /// The host's part: every write a command left becomes a record.
    fn apply(&self, ctx: &CommandCtx) {
        for write in &ctx.writes {
            let fact = parse_fact_write(write).expect("a household_fact write");
            self.put(fact.at().unix_millis(), &fact);
        }
    }
}

/// The owner phone and the household's other device, with a clock that moves one minute per command.
struct Home {
    owner: Chain,
    driver: Chain,
    clock: RefCell<i64>,
}

impl Home {
    fn new() -> Self {
        Self { owner: Chain::new(OWNER), driver: Chain::new(DRIVER), clock: RefCell::new(now()) }
    }

    fn replica(&self) -> Replica {
        let all: Vec<Vec<u8>> = self.owner.records.borrow().iter().chain(self.driver.records.borrow().iter()).cloned().collect();
        Replica::from_records(OWNER, HOUSEHOLD, &all, Timestamp::from_unix_millis(*self.clock.borrow())).expect("the replica builds")
    }

    /// Sends a command as a page does, applies its writes and answers its K2 object.
    fn send(&self, cmd: &str, mut args: Value) -> Value {
        args["cmd"] = json!(cmd);
        *self.clock.borrow_mut() += 60_000;
        let mut ctx = CommandCtx { now_ms: *self.clock.borrow(), writes: Vec::new() };
        let answer = handle(cmd, &args, &self.replica(), &mut ctx).expect("a known command").to_json();
        if answer["ok"] == true {
            self.owner.apply(&ctx);
        } else {
            assert!(ctx.writes.is_empty(), "a refused command writes nothing: {answer}");
        }
        answer
    }

    fn view(&self, id: &str, params: Value) -> Value {
        query(id, &params, &self.replica()).expect("a known view")
    }

    /// The driver joined: his device wrote a record (a fact of his own, which the owner's replica must not read as a household fact).
    fn driver_joins(&self) {
        let fact = HouseholdFact::new(Topic::Place, "p-driver", &json!({ "name": "not the owner's" }), Timestamp::from_unix_millis(now())).expect("fact");
        self.driver.put(now(), &fact);
    }
}

fn error_of(answer: &Value) -> String {
    answer["error"].as_str().unwrap_or("").to_owned()
}

fn keys(value: &Value) -> Vec<String> {
    let mut out: Vec<String> = value.as_object().expect("an object").keys().cloned().collect();
    out.sort();
    out
}

fn sorted(names: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
    out.sort();
    out
}

fn point(lat: f64, lng: f64) -> Value {
    json!({ "lat": lat, "lng": lng })
}

fn square(lat: f64, lng: f64, half: f64) -> Value {
    json!([point(lat - half, lng - half), point(lat - half, lng + half), point(lat + half, lng + half), point(lat + half, lng - half)])
}

fn place(name: &str) -> Value {
    json!({ "name": name, "kind": "home", "lat": 31.4697, "lng": 74.4078 })
}

fn shift_plan() -> ShiftPlanPublished {
    let date = "2026-07-01".parse().expect("a date");
    let days = [jiff::civil::Weekday::Monday, jiff::civil::Weekday::Tuesday, jiff::civil::Weekday::Wednesday, jiff::civil::Weekday::Thursday, jiff::civil::Weekday::Friday, jiff::civil::Weekday::Saturday];
    let segment = Segment::new(MinuteOfDay::from_hm(8, 0).expect("minute"), MinuteOfDay::from_hm(17, 0).expect("minute")).expect("segment");
    let rules = RuleSet::new(date, WeekMask::from_days(&days).expect("mask"), vec![segment], ZoneId::new("Asia/Karachi").expect("zone"), jiff::civil::Weekday::Monday).expect("rules");
    ShiftPlanPublished(rules)
}

// ---- int_own_household_001 ---------------------------------------------------------------------------------------------------

/// int_own_household_001: the ten household views answer with the K1 shapes (`stand-in.js:73-98`) from a replica built from records, and
/// answer nothing (so `notBuilt`) for a replica that was never built.
#[test]
fn int_own_household_001_the_ten_views_answer_with_the_k1_shapes() {
    let home = Home::new();
    home.driver_joins();
    home.owner.put(now() - 86_400_000, &shift_plan());
    home.owner.put(now() - 3_600_000, &BreachNoticeRecord { detected_at: Timestamp::from_unix_millis(now() - 3_600_000), notify_by: Timestamp::from_unix_millis(now() + 3_600_000), notified_at: None });
    assert_eq!(home.send("save_place", place("Home, DHA")), json!({ "ok": true, "effects": ["hh-places", "household", "setup", "home"], "id": home.view("hh-places", json!({}))["places"][0]["id"] }));
    let car = home.send("save_vehicle", json!({ "name": "Honda City", "plate": "LEC-1827", "fuelType": "petrol", "tankL": 40, "kmPerL": 11.5, "driver": null }));
    let car_id = car["id"].as_str().expect("a car id").to_owned();
    assert_eq!(home.send("save_rule", json!({ "group": "pay", "values": { "period": "monthly", "floor": 0, "rate": 90000 }, "validFrom": "2026-12-01" }))["ok"], true);
    assert_eq!(home.send("add_service", json!({ "vehicleId": car_id, "entry": { "date": "2026-12-01", "label": { "en": "Oil change", "ur": "تیل" }, "km": 48000 } }))["ok"], true);
    assert_eq!(home.send("invite_delegate", json!({ "name": "Farooq" }))["ok"], true);
    assert_eq!(home.send("save_spot_check", json!({ "vehicleId": car_id, "typed": 48210, "read": 48210 }))["ok"], true);

    let shapes: [(&str, &[&str]); 10] = [
        ("household", &["driver", "places", "shifts", "vehicles", "setupDone", "setupTotal"]),
        ("hh-driver", &["name", "photo", "licence", "phones", "consent", "face", "whatsapp", "phone", "contract"]),
        ("hh-places", &["places", "shift", "checklists"]),
        ("hh-car", &["vehicles", "fuelPrices", "driving"]),
        ("vehicle", &["id", "name", "plate", "baselineKmPerL", "baseline", "fills", "odometer", "service", "fuelType", "tankL"]),
        ("hh-rules", &["pay", "tiers", "delegates", "mapStorageMb", "mapPack", "breaches"]),
        ("delegates", &["people", "recordTypes", "decisions", "invited"]),
        ("export", &["what", "vehicles", "drivers", "filters", "rows"]),
        ("end-employment", &["driver", "lines", "net", "loanRemainder", "ended", "lastDay", "debtShown"]),
        ("spot-check", &["vehicle", "lastKm", "lastAt", "reading"]),
    ];
    for (view, expected) in shapes {
        assert_eq!(keys(&home.view(view, json!({}))), sorted(expected), "view {view}");
        assert_eq!(query(view, &json!({}), &Replica::default()), Some(json!({ "notBuilt": true })), "view {view} on a replica never built");
    }

    let household = home.view("household", json!({}));
    assert_eq!((household["places"].clone(), household["shifts"].clone(), household["vehicles"].clone()), (json!(1), json!(1), json!(1)));
    assert_eq!(household["driver"], json!({ "name": null, "licence": null }));
    let places = home.view("hh-places", json!({}));
    let shift = &places["shift"];
    assert_eq!(
        (shift["days"].clone(), shift["start"].clone(), shift["end"].clone(), shift["graceMin"].clone(), shift["validFrom"].clone()),
        (json!(["work", "work", "work", "work", "work", "work", "rest"]), json!("08:00"), json!("17:00"), json!(10), json!("2026-07-01"))
    );
    // The driver's own record names a "place" fact; only the owner's records are household facts.
    assert_eq!(places["places"].as_array().map(Vec::len), Some(1));
    assert_eq!(places["places"][0]["radiusM"], 150);
    let rules = home.view("hh-rules", json!({}));
    assert_eq!((rules["pay"]["floor"].clone(), rules["pay"]["rate"].clone(), rules["pay"]["validFrom"].clone()), (json!(0), json!(90000), json!("2026-12-01")));
    assert_eq!((rules["delegates"].clone(), rules["breaches"][0]["state"].clone()), (json!(1), json!("open")));
    let vehicle = home.view("vehicle", json!({ "id": car_id }));
    assert_eq!((vehicle["service"][0]["km"].clone(), vehicle["odometer"][0]["km"].clone(), vehicle["service"][0]["label"]["en"].clone()), (json!(48000), json!(48210), json!("Oil change")));
    assert_eq!(home.view("hh-driver", json!({}))["phones"].as_array().map(Vec::len), Some(1));
    assert_eq!(home.view("export", json!({}))["rows"], 9);
}

// ---- int_own_household_002 ---------------------------------------------------------------------------------------------------

/// int_own_household_002: `save_place` refuses a radius under 100 m (MOV-047), gives a place with no radius 150 m (MOV-024), and
/// accepts a polygon with holes (MOV-018) but refuses one that crosses itself or whose hole is not inside it.
#[test]
fn int_own_household_002_save_place_radius_rules_and_polygon_with_holes() {
    let home = Home::new();
    let with = |extra: Value| {
        let mut args = place("Office");
        for (k, v) in extra.as_object().expect("object") {
            args[k.as_str()] = v.clone();
        }
        args
    };
    assert_eq!(error_of(&home.send("save_place", with(json!({ "radiusM": 99 })))), "bad_field:radiusM");
    assert_eq!(error_of(&home.send("save_place", with(json!({ "radiusM": 100.5 })))), "bad_field:radiusM");
    assert_eq!(error_of(&home.send("save_place", with(json!({ "radiusM": 20 })))), "bad_field:radiusM");
    assert_eq!(home.send("save_place", with(json!({ "radiusM": 100 })))["ok"], true);
    assert_eq!(home.send("save_place", with(json!({ "name": "School", "kind": "school" })))["ok"], true);
    let list = home.view("hh-places", json!({}))["places"].clone();
    assert_eq!((list[0]["radiusM"].clone(), list[1]["radiusM"].clone(), list[1]["kind"].clone()), (json!(100), json!(150), json!("school")));

    // A field the page does not send, a name it does not give, a kind it does not offer.
    assert_eq!(error_of(&home.send("save_place", with(json!({ "colour": "red" })))), "unknown_field:colour");
    assert_eq!(error_of(&home.send("save_place", with(json!({ "kind": "castle" })))), "bad_field:kind");
    assert_eq!(error_of(&home.send("save_place", json!({ "kind": "home", "lat": 31.4, "lng": 74.4 }))), "missing_field:name");
    assert_eq!(error_of(&home.send("save_place", json!({ "name": "No spot", "kind": "home" }))), "missing_field:lat");
    assert_eq!(error_of(&home.send("save_place", with(json!({ "lat": 91.0 })))), "bad_field:lat");
    assert_eq!(error_of(&home.send("save_place", with(json!({ "id": "p-nowhere" })))), "not_found");

    // A polygon with a hole: the hole is inside the outer ring.
    let polygon = json!({ "outer": square(31.45, 74.35, 0.02), "holes": [square(31.45, 74.35, 0.005)] });
    let saved = home.send("save_place", with(json!({ "name": "Park", "kind": "frequent", "polygon": polygon })));
    assert_eq!(saved["ok"], true, "{saved}");
    let park = home.view("hh-places", json!({}))["places"].as_array().and_then(|l| l.iter().find(|p| p["name"] == "Park").cloned()).expect("the park");
    assert_eq!((park["polygon"]["outer"].as_array().map(Vec::len), park["polygon"]["holes"][0].as_array().map(Vec::len)), (Some(4), Some(4)));
    assert_eq!(park["polygon"]["outer"][0], point(31.43, 74.33));

    // Editing it by id keeps its position when the page sends none.
    let id = saved["id"].as_str().expect("an id").to_owned();
    assert_eq!(home.send("save_place", json!({ "id": id, "name": "Park gate", "kind": "frequent", "radiusM": 120 }))["ok"], true);
    let park = home.view("hh-places", json!({}))["places"].as_array().and_then(|l| l.iter().find(|p| p["id"] == id.as_str()).cloned()).expect("the park");
    assert_eq!((park["name"].clone(), park["lat"].clone(), park["polygon"].clone()), (json!("Park gate"), json!(31.4697), json!(null)));

    // A ring that crosses itself, a hole outside the outer ring, a hole that crosses it, two holes that overlap, too few points.
    let bowtie = json!([point(31.40, 74.30), point(31.50, 74.40), point(31.50, 74.30), point(31.40, 74.40)]);
    let polygon_error = |polygon: Value| error_of(&home.send("save_place", with(json!({ "polygon": polygon }))));
    assert_eq!(polygon_error(json!({ "outer": bowtie })), "bad_field:polygon");
    assert_eq!(polygon_error(json!({ "outer": square(31.45, 74.35, 0.02), "holes": [square(31.60, 74.35, 0.005)] })), "bad_field:polygon");
    assert_eq!(polygon_error(json!({ "outer": square(31.45, 74.35, 0.02), "holes": [square(31.45, 74.37, 0.01)] })), "bad_field:polygon");
    assert_eq!(polygon_error(json!({ "outer": square(31.45, 74.35, 0.02), "holes": [square(31.45, 74.35, 0.01), square(31.45, 74.352, 0.004)] })), "bad_field:polygon");
    assert_eq!(polygon_error(json!({ "outer": [point(31.4, 74.3), point(31.5, 74.4)] })), "bad_field:polygon");
    assert_eq!(polygon_error(json!({ "holes": [] })), "missing_field:polygon");
}

// ---- int_own_household_003 ---------------------------------------------------------------------------------------------------

/// int_own_household_003: `save_vehicle`, `save_rule` and `add_service` write their records and the views follow (hh-car, vehicle,
/// hh-rules, setup count); a rule saved again keeps the older one as history.
#[test]
fn int_own_household_003_vehicle_rule_and_service_writes_and_the_views_follow() {
    let home = Home::new();
    let car = home.send("save_vehicle", json!({ "name": "Honda City", "plate": "LEC-1827", "fuelType": "petrol", "tankL": 40, "driver": "Imran", "fence": { "lat": 31.4697, "lng": 74.4078, "radiusM": 150 } }));
    assert_eq!(car["ok"], true, "{car}");
    assert_eq!(car["effects"], json!(["hh-car", "vehicle", "spot-check", "export", "household", "setup", "home"]));
    let id = car["id"].as_str().expect("an id").to_owned();
    let hh_car = home.view("hh-car", json!({}));
    assert_eq!(
        hh_car["vehicles"][0],
        json!({ "id": id, "name": "Honda City", "plate": "LEC-1827", "fuelType": "petrol", "tankL": 40, "kmPerL": null, "driver": "Imran", "fence": { "lat": 31.4697, "lng": 74.4078, "radiusM": 150 } })
    );
    assert_eq!(hh_car["driving"], json!({ "toleranceKmh": 10, "maxKmh": 100, "marginKmh": 10 }));

    assert_eq!(error_of(&home.send("save_vehicle", json!({ "name": "x", "plate": "y", "fuelType": "steam" }))), "bad_field:fuelType");
    assert_eq!(error_of(&home.send("save_vehicle", json!({ "plate": "y", "fuelType": "petrol" }))), "missing_field:name");
    assert_eq!(error_of(&home.send("save_vehicle", json!({ "name": "x", "plate": "y", "fuelType": "petrol", "fence": { "lat": 31.4, "lng": 74.4, "radiusM": 99 } }))), "bad_field:fence");
    assert_eq!(error_of(&home.send("save_vehicle", json!({ "id": "v-nowhere", "name": "x", "plate": "y", "fuelType": "petrol" }))), "not_found");

    // The same car again by id changes it; the list still has one.
    assert_eq!(home.send("save_vehicle", json!({ "id": id, "name": "Honda City 2019", "plate": "LEC-1827", "fuelType": "diesel", "kmPerL": 12 }))["ok"], true);
    let hh_car = home.view("hh-car", json!({}));
    assert_eq!((hh_car["vehicles"].as_array().map(Vec::len), hh_car["vehicles"][0]["name"].clone(), hh_car["vehicles"][0]["fuelType"].clone()), (Some(1), json!("Honda City 2019"), json!("diesel")));

    // Rules: the pay floor may be zero (UR-3); a second save keeps the first as history.
    assert_eq!(home.send("save_rule", json!({ "group": "pay", "values": { "period": "monthly", "floor": 0, "rate": 80000, "ackHours": 72, "advances": true, "validFrom": "2026-01-01" }, "validFrom": "2026-01-01" }))["ok"], true);
    assert_eq!(home.send("save_rule", json!({ "group": "pay", "values": { "period": "weekly", "floor": 20000, "rate": 90000 }, "validFrom": "2026-07-01" }))["ok"], true);
    assert_eq!(home.send("save_rule", json!({ "group": "fuel", "values": { "petrol": 268, "diesel": 278 }, "validFrom": "2026-12-01" }))["ok"], true);
    assert_eq!(home.send("save_rule", json!({ "group": "driving", "values": { "toleranceKmh": 5, "maxKmh": 120, "marginKmh": 20 } }))["ok"], true);
    let rules = home.view("hh-rules", json!({}));
    assert_eq!((rules["pay"]["period"].clone(), rules["pay"]["floor"].clone(), rules["pay"]["validFrom"].clone()), (json!("weekly"), json!(20000), json!("2026-07-01")));
    assert_eq!(rules["pay"]["history"], json!([{ "validFrom": "2026-01-01", "summary": { "en": "Rs 80000 a month", "ur": "Rs 80000 a month" } }]));
    let hh_car = home.view("hh-car", json!({}));
    assert_eq!(hh_car["fuelPrices"], json!([{ "type": "petrol", "rs": 268, "from": "2026-12-01" }, { "type": "diesel", "rs": 278, "from": "2026-12-01" }]));
    assert_eq!(hh_car["driving"]["maxKmh"], 120);
    assert_eq!(error_of(&home.send("save_rule", json!({ "group": "pay", "values": { "period": "daily" } }))), "bad_field:values");
    assert_eq!(error_of(&home.send("save_rule", json!({ "group": "pay", "values": { "floor": -1 } }))), "bad_field:values");
    assert_eq!(error_of(&home.send("save_rule", json!({ "group": "pay", "values": { "colour": 1 } }))), "bad_field:values");
    assert_eq!(error_of(&home.send("save_rule", json!({ "group": "mood", "values": { "a": 1 } }))), "bad_field:group");
    assert_eq!(error_of(&home.send("save_rule", json!({ "group": "pay", "values": { "floor": 0 }, "validFrom": "next week" }))), "bad_field:validFrom");

    // Services of the car, newest date first; a car that is not there is refused.
    for (date, label, km) in [("2026-10-14", "Oil and filter change", 46000), ("2026-06-02", "Tyre rotation", 41500)] {
        assert_eq!(home.send("add_service", json!({ "vehicleId": id, "entry": { "date": date, "label": label, "km": km } }))["ok"], true);
    }
    assert_eq!(home.send("add_service", json!({ "vehicleId": "v-nowhere", "entry": { "date": "2026-10-14", "label": "x", "km": 1 } }))["error"], "not_found");
    assert_eq!(error_of(&home.send("add_service", json!({ "vehicleId": id, "entry": { "date": "soon", "label": "x" } }))), "bad_field:entry");
    let vehicle = home.view("vehicle", json!({ "id": id }));
    assert_eq!(vehicle["service"], json!([
        { "date": "2026-10-14", "label": { "en": "Oil and filter change", "ur": "Oil and filter change" }, "km": 46000 },
        { "date": "2026-06-02", "label": { "en": "Tyre rotation", "ur": "Tyre rotation" }, "km": 41500 },
    ]));
    assert_eq!((vehicle["name"].clone(), vehicle["baselineKmPerL"].clone(), vehicle["baseline"].clone()), (json!("Honda City 2019"), json!(12), json!("provisional")));
    // No id asks for the first car; an unknown id has no car.
    assert_eq!(home.view("vehicle", json!({}))["id"], id.as_str());
    assert_eq!(home.view("vehicle", json!({ "id": "nope" }))["id"], id.as_str());
    assert_eq!(home.view("household", json!({}))["vehicles"], 1);
}

// ---- int_own_household_004 ---------------------------------------------------------------------------------------------------

/// int_own_household_004: `invite_delegate`, `set_delegate_access` and `revoke_delegate` write their records and the delegates view follows.
#[test]
fn int_own_household_004_delegate_writes_and_the_delegates_view_follows() {
    let home = Home::new();
    let invited = home.send("invite_delegate", json!({ "id": "dg-farooq", "name": "Farooq Malik" }));
    assert_eq!((invited["ok"].clone(), invited["id"].clone(), invited["effects"].clone()), (json!(true), json!("dg-farooq"), json!(["delegates", "hh-rules"])));
    assert_eq!(error_of(&home.send("invite_delegate", json!({ "id": "dg-farooq", "name": "Farooq again" }))), "already_invited");
    assert_eq!(error_of(&home.send("invite_delegate", json!({ "name": "  " }))), "bad_field:name");
    let saira = home.send("invite_delegate", json!({ "name": "Dr Saira" }))["id"].as_str().expect("an id").to_owned();
    assert!(saira.starts_with("dg-"));

    assert_eq!(home.send("set_delegate_access", json!({ "id": "dg-farooq", "type": "pay", "granted": true }))["ok"], true);
    assert_eq!(home.send("set_delegate_access", json!({ "id": "dg-farooq", "type": "location", "granted": true }))["ok"], true);
    assert_eq!(home.send("set_delegate_access", json!({ "id": saira, "type": "location", "granted": true }))["ok"], true);
    let view = home.view("delegates", json!({}));
    // The types come back in the order the page lists them, not the order they were given.
    assert_eq!(view["people"][0], json!({ "id": "dg-farooq", "name": "Farooq Malik", "types": ["location", "pay"] }));
    assert_eq!(view["people"].as_array().map(Vec::len), Some(2));
    assert_eq!(view["recordTypes"].as_array().map(|l| l.iter().map(|r| r["id"].clone()).collect::<Vec<_>>()), Some(vec![json!("location"), json!("flags"), json!("pay"), json!("records"), json!("face")]));
    assert_eq!(home.view("hh-rules", json!({}))["delegates"], 2);

    // Taking a type away leaves the other.
    assert_eq!(home.send("set_delegate_access", json!({ "id": "dg-farooq", "type": "location", "granted": false }))["ok"], true);
    assert_eq!(home.view("delegates", json!({}))["people"][0]["types"], json!(["pay"]));
    assert_eq!(error_of(&home.send("set_delegate_access", json!({ "id": "dg-farooq", "type": "secrets", "granted": true }))), "bad_field:type");
    assert_eq!(error_of(&home.send("set_delegate_access", json!({ "id": "dg-farooq", "type": "pay" }))), "missing_field:granted");
    assert_eq!(error_of(&home.send("set_delegate_access", json!({ "id": "dg-nobody", "type": "pay", "granted": true }))), "not_found");

    // Revoked: gone from the list and the count, and no access can be given to him again.
    let revoked = home.send("revoke_delegate", json!({ "id": "dg-farooq" }));
    assert_eq!((revoked["ok"].clone(), revoked["effects"].clone()), (json!(true), json!(["delegates", "hh-rules"])));
    let view = home.view("delegates", json!({}));
    assert_eq!(view["people"].as_array().map(|l| l.iter().map(|p| p["id"].clone()).collect::<Vec<_>>()), Some(vec![json!(saira)]));
    assert_eq!(view["invited"].as_array().map(Vec::len), Some(1));
    assert_eq!(home.view("hh-rules", json!({}))["delegates"], 1);
    assert_eq!(error_of(&home.send("revoke_delegate", json!({ "id": "dg-farooq" }))), "not_found");
    assert_eq!(error_of(&home.send("set_delegate_access", json!({ "id": "dg-farooq", "type": "pay", "granted": true }))), "not_found");
    assert_eq!(error_of(&home.send("revoke_delegate", json!({ "id": "dg-farooq", "extra": 1 }))), "unknown_field:extra");
}

// ---- int_own_household_005 ---------------------------------------------------------------------------------------------------

/// int_own_household_005: `export_records`, `end_employment` and `save_spot_check` write their records; the export and end-employment
/// views follow, and the records read back as the same facts.
#[test]
fn int_own_household_005_export_end_employment_and_spot_check_write_records() {
    let home = Home::new();
    let car = home.send("save_vehicle", json!({ "name": "Honda City", "plate": "LEC-1827", "fuelType": "petrol" }))["id"].as_str().expect("an id").to_owned();

    // Spot check: needs a car; typed and read are kept, and today's reading is the page's `reading`.
    assert_eq!(home.view("spot-check", json!({}))["reading"], Value::Null);
    assert_eq!(error_of(&home.send("save_spot_check", json!({ "vehicleId": "v-nowhere", "typed": 5 }))), "not_found");
    assert_eq!(error_of(&home.send("save_spot_check", json!({ "vehicleId": car }))), "missing_field:typed");
    assert_eq!(error_of(&home.send("save_spot_check", json!({ "vehicleId": car, "typed": -3 }))), "bad_field:typed");
    let saved = home.send("save_spot_check", json!({ "vehicleId": car, "typed": 48210, "read": 48201 }));
    assert_eq!((saved["ok"].clone(), saved["effects"].clone()), (json!(true), json!(["spot-check", "vehicle"])));
    let check = home.view("spot-check", json!({}));
    assert_eq!((check["vehicle"].clone(), check["lastKm"].clone(), check["reading"]["km"].clone()), (json!({ "id": car, "name": "Honda City" }), json!(48210), json!(48210)));
    assert_eq!(home.view("vehicle", json!({ "id": car }))["odometer"][0], json!({ "date": "2026-12-09", "km": 48210, "kind": "spotCheck" }));

    // Export: what to export is required; a format outside csv and pdf is refused; the row count is the log's size.
    assert_eq!(error_of(&home.send("export_records", json!({ "what": [] }))), "bad_field:what");
    assert_eq!(error_of(&home.send("export_records", json!({ "what": ["pay"], "format": "exe" }))), "bad_field:format");
    let before = home.view("export", json!({}))["rows"].as_u64().expect("a count");
    let exported = home.send("export_records", json!({ "what": ["Day records and trips"], "range": "2026-12", "vehicle": car, "driver": null, "format": "pdf" }));
    assert_eq!((exported["ok"].clone(), exported["effects"].clone()), (json!(true), json!(["export"])));
    let view = home.view("export", json!({ "vehicle": car }));
    assert_eq!((view["rows"].as_u64(), view["filters"].clone(), view["vehicles"][0]["id"].clone()), (Some(before + 1), json!({ "vehicle": car, "driver": null }), json!(car)));
    assert_eq!(view["drivers"], json!([]));

    // End of employment: there must be a driver, once only; the choice and the last day are kept.
    assert_eq!(error_of(&home.send("end_employment", json!({ "lastDay": "2026-12-31", "loanChoice": "whole" }))), "no_driver");
    home.driver_joins();
    assert_eq!(home.view("end-employment", json!({}))["ended"], false);
    assert_eq!(error_of(&home.send("end_employment", json!({ "lastDay": "2026-12-31", "loanChoice": "never" }))), "bad_field:loanChoice");
    assert_eq!(error_of(&home.send("end_employment", json!({ "loanChoice": "whole" }))), "missing_field:lastDay");
    assert_eq!(error_of(&home.send("end_employment", json!({ "lastDay": "tomorrow", "loanChoice": "whole" }))), "bad_field:lastDay");
    let ended = home.send("end_employment", json!({ "lastDay": "2026-12-31", "loanChoice": "instalments", "loanRemainder": "instalments" }));
    assert_eq!((ended["ok"].clone(), ended["id"].clone()), (json!(true), json!("employment")));
    let view = home.view("end-employment", json!({}));
    assert_eq!((view["ended"].clone(), view["lastDay"].clone(), view["loanRemainder"]["choice"].clone()), (json!(true), json!("2026-12-31"), json!("instalments")));
    assert_eq!(view["lines"].as_array().map(Vec::len), Some(2));
    assert_eq!((view["net"].clone(), view["debtShown"].clone()), (json!(0), json!(false)));
    assert_eq!(error_of(&home.send("end_employment", json!({ "lastDay": "2027-01-31", "loanChoice": "whole" }))), "already_ended");

    // A write the cycle reads back: the same fact, and nothing else is a household write.
    let write = json!({ "kind": "household_fact", "topic": "spot_check", "key": "v-1/1", "body": { "typed": 1 }, "atMs": 5 });
    assert_eq!(parse_fact_write(&write).map(|f| (f.topic(), f.key().to_owned(), f.body())), Ok((Topic::SpotCheck, "v-1/1".to_owned(), json!({ "typed": 1 }))));
    for broken in [json!({ "kind": "pay_transaction" }), json!({ "kind": "household_fact", "topic": "mood", "key": "k", "body": {}, "atMs": 1 }), json!({ "kind": "household_fact", "topic": "place", "key": "", "body": {}, "atMs": 1 }), json!({ "kind": "household_fact", "topic": "place", "key": "k", "body": [], "atMs": 1 })] {
        assert!(parse_fact_write(&broken).is_err(), "{broken}");
    }
}
