//! Owner unit: md-x-int-own-household
//! The household commands (K2): `save_place`, `save_vehicle`, `save_rule`, `add_service`, `set_delegate_access`, `revoke_delegate`,
//! `invite_delegate`, `export_records`, `end_employment` and `save_spot_check`, read with the field names the pages send
//! (prototype/owner-ui/js/pages/household.js). A command does not touch the replica: it checks its fields, appends the record write it
//! asks the host to apply to `ctx.writes` (JSON) and answers with the views its write changes. A field the page does not send, or one
//! it sends under another name, refuses the command (`missing_field:<name>`, `bad_field:<name>`, `unknown_field:<name>`).
//!
//! The household's own facts (places, cars, rules, services, delegates, exports, the end of the employment, odometer checks) have no
//! record kind in the other crates, so this unit adds one: [`HouseholdFact`], the owner's statement "the fact `key` of this `topic`
//! is now `body`". The newest statement of a (topic, key) wins and the older ones stay as its history (`Facts`). The host signs and
//! uploads each as the one write `{"kind":"household_fact", ...}` (cycle.rs); `Replica::from_records` folds them back.
//!
//! Tag: md-records gives a tag only inside a crate's block and md-owner has none, so the kind sits in the generic `Records` block at
//! offset 40 (the block's other kinds: offset 10 `Correction`, the tests' 0 and 1).

use std::collections::BTreeMap;

use jiff::civil::Date;
use md_consent::x_consent::BreachNoticeRecord;
use md_records::cbor::{CborError, Reader, Writer};
use md_records::envelope::{Envelope, EnvelopeError};
use md_records::kind::RecordKind;
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_types::time::Timestamp;
use serde_json::{Map, Value, json};

use crate::CmdResult;
use crate::replica::{CommandCtx, Replica};

/// The radius a new place gets (MOV-024) and the least a place may have (MOV-047, D-18), in metres.
pub const DEFAULT_RADIUS_M: i64 = 150;
pub const MIN_RADIUS_M: i64 = 100;
const MAX_RADIUS_M: i64 = 5_000;
/// The five kinds of place the page offers.
pub const PLACE_KINDS: [&str; 5] = ["home", "parking", "office", "school", "frequent"];
pub const FUEL_TYPES: [&str; 4] = ["petrol", "diesel", "cng", "hybrid"];
/// What a delegate may be given access to, in the order the delegates page lists them.
pub const RECORD_TYPES: [&str; 5] = ["location", "flags", "pay", "records", "face"];
const NAME_KEYS: [&str; 4] = ["cmd", "type", "command", "name"];

// ---- the record kind -------------------------------------------------------------------------------------------------------

/// What a household fact is about. The code is what the record holds, so it never changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Topic {
    Place,
    Vehicle,
    Rule,
    Service,
    Delegate,
    Export,
    Employment,
    SpotCheck,
}

impl Topic {
    pub const ALL: [Topic; 8] =
        [Self::Place, Self::Vehicle, Self::Rule, Self::Service, Self::Delegate, Self::Export, Self::Employment, Self::SpotCheck];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Place => "place",
            Self::Vehicle => "vehicle",
            Self::Rule => "rule",
            Self::Service => "service",
            Self::Delegate => "delegate",
            Self::Export => "export",
            Self::Employment => "employment",
            Self::SpotCheck => "spot_check",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.name() == name)
    }

    const fn code(self) -> u64 {
        self as u64 + 1
    }

    fn from_code(code: u64) -> Option<Self> {
        usize::try_from(code).ok().and_then(|c| c.checked_sub(1)).and_then(|i| Self::ALL.get(i).copied())
    }
}

/// Why a fact is not valid.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FactError {
    #[error("the fact key is empty or longer than 96 characters")]
    Key,
    #[error("the fact body is not a JSON object")]
    Body,
    #[error("the write has no usable field `{0}`")]
    Field(&'static str),
    #[error("the write is not a `household_fact` write")]
    Kind,
}

/// One statement of the household's facts. Valid by construction: the key is short and the body is a JSON object (held as text).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HouseholdFact {
    topic: Topic,
    key: String,
    body: String,
    at: Timestamp,
}

impl HouseholdFact {
    pub fn new(topic: Topic, key: &str, body: &Value, at: Timestamp) -> Result<Self, FactError> {
        if key.is_empty() || key.len() > 96 {
            return Err(FactError::Key);
        }
        if !body.is_object() {
            return Err(FactError::Body);
        }
        Ok(Self { topic, key: key.to_owned(), body: body.to_string(), at })
    }

    pub const fn topic(&self) -> Topic {
        self.topic
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub const fn at(&self) -> Timestamp {
        self.at
    }

    pub fn body(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }
}

record_kind!(HouseholdFact, owner: TagOwner::Records, offset: 40, version: 1, requires_place: false,
    encode: |f: &HouseholdFact, w: &mut Writer| {
        w.array(4)?.u64(f.topic.code())?.text(&f.key)?.text(&f.body)?.i64(f.at.unix_millis()).map(drop)
    },
    decode: |r: &mut Reader<'_>| {
        r.array(4)?;
        let topic = Topic::from_code(r.u64()?).ok_or(CborError::Invalid("unknown household fact topic"))?;
        let key = r.text()?.to_owned();
        let body = r.text()?.to_owned();
        let at = Timestamp::from_unix_millis(r.i64()?);
        let parsed: Value = serde_json::from_str(&body).map_err(|_| CborError::Invalid("household fact body is not JSON"))?;
        HouseholdFact::new(topic, &key, &parsed, at).map_err(|_| CborError::Invalid("household fact is not valid"))
    });

/// The `HouseholdFact` a `"kind":"household_fact"` write request stands for.
pub fn parse_fact_write(w: &Value) -> Result<HouseholdFact, FactError> {
    if w.get("kind").and_then(Value::as_str) != Some("household_fact") {
        return Err(FactError::Kind);
    }
    let topic = w.get("topic").and_then(Value::as_str).and_then(Topic::from_name).ok_or(FactError::Field("topic"))?;
    let key = w.get("key").and_then(Value::as_str).ok_or(FactError::Field("key"))?;
    let body = w.get("body").ok_or(FactError::Field("body"))?;
    let at = Timestamp::from_unix_millis(w.get("atMs").and_then(Value::as_i64).ok_or(FactError::Field("atMs"))?);
    HouseholdFact::new(topic, key, body, at)
}

// ---- the facts as the replica holds them -------------------------------------------------------------------------------------

/// Every statement of every (topic, key), oldest first.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    map: BTreeMap<(Topic, String), Vec<(Timestamp, Value)>>,
}

impl Facts {
    /// Records are folded in time order, so the last statement pushed is the current one.
    pub fn insert(&mut self, fact: &HouseholdFact) {
        self.map.entry((fact.topic, fact.key.clone())).or_default().push((fact.at, fact.body()));
    }

    /// The current body of a fact.
    pub fn current(&self, topic: Topic, key: &str) -> Option<&Value> {
        self.map.get(&(topic, key.to_owned()))?.last().map(|(_, v)| v)
    }

    /// Every earlier statement of a fact, oldest first (the current one is not in it).
    pub fn earlier(&self, topic: Topic, key: &str) -> &[(Timestamp, Value)] {
        match self.map.get(&(topic, key.to_owned())) {
            Some(list) if !list.is_empty() => &list[..list.len() - 1],
            _ => &[],
        }
    }

    /// The facts of a topic as (key, current body), the one first stated first.
    pub fn list(&self, topic: Topic) -> Vec<(&str, &Value)> {
        let mut out: Vec<(Timestamp, &str, &Value)> = self
            .map
            .iter()
            .filter(|((t, _), list)| *t == topic && !list.is_empty())
            .filter_map(|((_, key), list)| Some((list.first()?.0, key.as_str(), &list.last()?.1)))
            .collect();
        out.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
        out.into_iter().map(|(_, k, v)| (k, v)).collect()
    }
}

/// What this unit adds to the replica.
#[derive(Clone, Debug, Default)]
pub struct HouseholdPart {
    pub facts: Facts,
    /// The breach records the owner's log holds (PRV-019).
    pub breaches: Vec<BreachNoticeRecord>,
    /// How many records the log held when the replica was built (the export's row count).
    pub records: usize,
}

impl HouseholdPart {
    /// Reads one owner record: a household fact or a breach record; any other kind is not this area's and is left alone.
    pub fn fold(&mut self, env: &Envelope) -> Result<(), EnvelopeError> {
        if env.tag == HouseholdFact::TAG && env.schema_version == HouseholdFact::SCHEMA_VERSION {
            self.facts.insert(&env.payload_as::<HouseholdFact>()?);
        } else if env.tag == BreachNoticeRecord::TAG && env.schema_version == BreachNoticeRecord::SCHEMA_VERSION {
            self.breaches.push(env.payload_as::<BreachNoticeRecord>()?);
        }
        Ok(())
    }
}

// ---- the commands ------------------------------------------------------------------------------------------------------------

/// Why a command was refused. The `Display` text is the `error` the page shows.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
enum Refusal {
    #[error("missing_field:{0}")]
    Missing(&'static str),
    #[error("bad_field:{0}")]
    Bad(&'static str),
    #[error("unknown_field:{0}")]
    Unknown(String),
    #[error("not_found")]
    NotFound,
    #[error("{0}")]
    Other(&'static str),
}

type Outcome = Result<CmdResult, Refusal>;

/// The answer of command `cmd` when this area handles it, else `None`. A replica that was never built answers `None`
/// (`md_owner::handle` then answers `not_built`).
pub fn handle(cmd: &str, args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Option<CmdResult> {
    if !replica.built {
        return None;
    }
    let outcome = match cmd {
        "save_place" => save_place(args, replica, ctx),
        "save_vehicle" => save_vehicle(args, replica, ctx),
        "save_rule" => save_rule(args, ctx),
        "add_service" => add_service(args, replica, ctx),
        "set_delegate_access" => set_delegate_access(args, replica, ctx),
        "revoke_delegate" => revoke_delegate(args, replica, ctx),
        "invite_delegate" => invite_delegate(args, replica, ctx),
        "export_records" => export_records(args, ctx),
        "end_employment" => end_employment(args, replica, ctx),
        "save_spot_check" => save_spot_check(args, replica, ctx),
        _ => return None,
    };
    Some(outcome.unwrap_or_else(|refusal| CmdResult::refused(&refusal.to_string())))
}

fn only_fields(args: &Value, allowed: &[&str]) -> Result<(), Refusal> {
    let object = args.as_object().ok_or(Refusal::Bad("command"))?;
    match object.keys().find(|k| !allowed.contains(&k.as_str()) && !NAME_KEYS.contains(&k.as_str())) {
        Some(key) => Err(Refusal::Unknown(key.clone())),
        None => Ok(()),
    }
}

/// A field that may be left out (absent or null).
fn optional<'a>(args: &'a Value, key: &str) -> Option<&'a Value> {
    args.get(key).filter(|v| !v.is_null())
}

fn required<'a>(args: &'a Value, key: &'static str) -> Result<&'a Value, Refusal> {
    optional(args, key).ok_or(Refusal::Missing(key))
}

fn text_of<'a>(value: &'a Value, key: &'static str, max: usize) -> Result<&'a str, Refusal> {
    value.as_str().map(str::trim).filter(|s| !s.is_empty() && s.chars().count() <= max).ok_or(Refusal::Bad(key))
}

fn flag_field(args: &Value, key: &'static str) -> Result<bool, Refusal> {
    optional(args, key).map_or(Ok(false), |v| v.as_bool().ok_or(Refusal::Bad(key)))
}

/// A finite number inside `[min, max]`.
fn number_in(value: &Value, key: &'static str, min: f64, max: f64) -> Result<f64, Refusal> {
    value.as_f64().filter(|n| n.is_finite() && *n >= min && *n <= max).ok_or(Refusal::Bad(key))
}

/// A number as the pages show it: a whole one stays whole (`0`, not `0.0`).
fn num_json(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 1e15 { json!(n as i64) } else { json!(n) }
}

/// A whole number inside `[min, max]`.
fn whole_in(value: &Value, key: &'static str, min: i64, max: i64) -> Result<i64, Refusal> {
    let n = number_in(value, key, min as f64, max as f64)?;
    if n.fract() == 0.0 { Ok(n as i64) } else { Err(Refusal::Bad(key)) }
}

fn date_of(value: &Value, key: &'static str) -> Result<Date, Refusal> {
    text_of(value, key, 10)?.parse::<Date>().map_err(|_| Refusal::Bad(key))
}

/// `HH:MM`.
fn clock_ok(value: &Value, key: &'static str) -> Result<(), Refusal> {
    let text = text_of(value, key, 5)?;
    let (h, m) = text.split_once(':').ok_or(Refusal::Bad(key))?;
    let (h, m): (u32, u32) = (h.parse().map_err(|_| Refusal::Bad(key))?, m.parse().map_err(|_| Refusal::Bad(key))?);
    if h < 24 && m < 60 { Ok(()) } else { Err(Refusal::Bad(key)) }
}

/// An id a page may send: short, letters, digits, `-` and `_`.
fn id_of(value: &Value, key: &'static str) -> Result<String, Refusal> {
    let text = text_of(value, key, 40)?;
    if text.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') { Ok(text.to_owned()) } else { Err(Refusal::Bad(key)) }
}

fn new_id(prefix: &str, ctx: &CommandCtx) -> String {
    format!("{prefix}-{:x}", ctx.now_ms)
}

fn t(en: &str) -> Value {
    json!({ "en": en, "ur": en })
}

fn write(ctx: &mut CommandCtx, topic: Topic, key: &str, body: Value) {
    ctx.writes.push(json!({ "kind": "household_fact", "topic": topic.name(), "key": key, "body": body, "atMs": ctx.now_ms }));
}

fn done(effects: &[&str], id: &str) -> Outcome {
    Ok(CmdResult::ok(effects.iter().map(|e| (*e).to_owned()).collect()).with_id(id))
}

// ---- places, with polygons -----------------------------------------------------------------------------------------------------

/// A position, valid by construction: finite, latitude within 90, longitude within 180.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    lat: f64,
    lng: f64,
}

impl Point {
    fn new(lat: f64, lng: f64) -> Option<Self> {
        (lat.is_finite() && lng.is_finite() && lat.abs() <= 90.0 && lng.abs() <= 180.0).then_some(Self { lat, lng })
    }

    fn of(value: &Value) -> Option<Self> {
        Self::new(value.get("lat")?.as_f64()?, value.get("lng")?.as_f64()?)
    }

    fn json(self) -> Value {
        let round = |d: f64| (d * 1e7).round() / 1e7;
        json!({ "lat": round(self.lat), "lng": round(self.lng) })
    }
}

fn cross(o: Point, a: Point, b: Point) -> f64 {
    (a.lng - o.lng) * (b.lat - o.lat) - (a.lat - o.lat) * (b.lng - o.lng)
}

/// Do the segments `ab` and `cd` cross (properly, at a point inside both)?
fn segments_cross(a: Point, b: Point, c: Point, d: Point) -> bool {
    let (d1, d2, d3, d4) = (cross(c, d, a), cross(c, d, b), cross(a, b, c), cross(a, b, d));
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}

fn edges(ring: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    ring.iter().enumerate().map(|(i, p)| (*p, ring[(i + 1) % ring.len()]))
}

/// A ring that crosses itself is refused (MOV-018).
fn self_crossing(ring: &[Point]) -> bool {
    let list: Vec<(Point, Point)> = edges(ring).collect();
    list.iter().enumerate().any(|(i, (a, b))| {
        list.iter().enumerate().skip(i + 2).any(|(j, (c, d))| !(i == 0 && j == list.len() - 1) && segments_cross(*a, *b, *c, *d))
    })
}

/// Is `p` inside `ring` (ray casting)?
fn inside(ring: &[Point], p: Point) -> bool {
    let mut inside = false;
    for (a, b) in edges(ring) {
        if (a.lat > p.lat) != (b.lat > p.lat) && p.lng < (b.lng - a.lng) * (p.lat - a.lat) / (b.lat - a.lat) + a.lng {
            inside = !inside;
        }
    }
    inside
}

fn rings_cross(a: &[Point], b: &[Point]) -> bool {
    edges(a).any(|(p, q)| edges(b).any(|(r, s)| segments_cross(p, q, r, s)))
}

fn ring_of(value: &Value, key: &'static str) -> Result<Vec<Point>, Refusal> {
    let mut ring: Vec<Point> = value.as_array().ok_or(Refusal::Bad(key))?.iter().map(|p| Point::of(p).ok_or(Refusal::Bad(key))).collect::<Result<_, _>>()?;
    // A ring may repeat its first point at the end.
    if ring.len() > 1 && ring.first() == ring.last() {
        ring.pop();
    }
    if ring.len() < 3 || ring.len() > 500 || self_crossing(&ring) {
        return Err(Refusal::Bad(key));
    }
    Ok(ring)
}

/// `{outer: [{lat,lng}...], holes?: [[{lat,lng}...]...]}`: simple rings, every hole inside the outer ring and the holes apart.
fn polygon_of(value: &Value) -> Result<Value, Refusal> {
    let outer = ring_of(value.get("outer").ok_or(Refusal::Missing("polygon"))?, "polygon")?;
    let holes: Vec<Vec<Point>> = match optional(value, "holes") {
        None => Vec::new(),
        Some(h) => h.as_array().ok_or(Refusal::Bad("polygon"))?.iter().map(|r| ring_of(r, "polygon")).collect::<Result<_, _>>()?,
    };
    for (i, hole) in holes.iter().enumerate() {
        let apart = holes.iter().skip(i + 1).all(|o| !rings_cross(hole, o) && !inside(o, hole[0]) && !inside(hole, o[0]));
        if rings_cross(hole, &outer) || !inside(&outer, hole[0]) || !apart {
            return Err(Refusal::Bad("polygon"));
        }
    }
    let ring_json = |r: &[Point]| Value::Array(r.iter().map(|p| p.json()).collect());
    Ok(json!({ "outer": ring_json(&outer), "holes": holes.iter().map(|h| ring_json(h)).collect::<Vec<_>>() }))
}

fn save_place(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Outcome {
    only_fields(args, &["id", "name", "kind", "radiusM", "fuelStation", "lat", "lng", "pin", "polygon"])?;
    let facts = &replica.hh.facts;
    let name = text_of(required(args, "name")?, "name", 80)?;
    let kind = text_of(required(args, "kind")?, "kind", 16)?;
    if !PLACE_KINDS.contains(&kind) {
        return Err(Refusal::Bad("kind"));
    }
    // MOV-024 and MOV-047: no radius means 150 m, and under 100 m is refused.
    let radius = optional(args, "radiusM").map_or(Ok(DEFAULT_RADIUS_M), |v| whole_in(v, "radiusM", MIN_RADIUS_M, MAX_RADIUS_M))?;
    let id = match optional(args, "id") {
        Some(v) => {
            let id = id_of(v, "id")?;
            facts.current(Topic::Place, &id).ok_or(Refusal::NotFound)?;
            id
        }
        None => new_id("p", ctx),
    };
    let point = match (optional(args, "lat"), optional(args, "lng")) {
        (Some(lat), Some(lng)) => Point::of(&json!({ "lat": lat, "lng": lng })).ok_or(Refusal::Bad("lat"))?,
        (None, None) => facts.current(Topic::Place, &id).and_then(Point::of).ok_or(Refusal::Missing("lat"))?,
        (Some(_), None) => return Err(Refusal::Missing("lng")),
        (None, Some(_)) => return Err(Refusal::Missing("lat")),
    };
    let polygon = optional(args, "polygon").map(polygon_of).transpose()?;
    let mut body = json!({ "name": name, "kind": kind, "radiusM": radius, "fuelStation": flag_field(args, "fuelStation")?, "lat": point.json()["lat"], "lng": point.json()["lng"] });
    if let Some(p) = polygon {
        body["polygon"] = p;
    }
    write(ctx, Topic::Place, &id, body);
    done(&["hh-places", "household", "setup", "home"], &id)
}

// ---- cars, rules and services --------------------------------------------------------------------------------------------------

fn save_vehicle(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Outcome {
    only_fields(args, &["id", "name", "plate", "fuelType", "tankL", "kmPerL", "driver", "fence"])?;
    let name = text_of(required(args, "name")?, "name", 60)?;
    let plate = text_of(required(args, "plate")?, "plate", 16)?;
    let fuel = text_of(required(args, "fuelType")?, "fuelType", 8)?;
    if !FUEL_TYPES.contains(&fuel) {
        return Err(Refusal::Bad("fuelType"));
    }
    let tank = optional(args, "tankL").map(|v| number_in(v, "tankL", 1.0, 300.0)).transpose()?.map(num_json);
    let km_per_l = optional(args, "kmPerL").map(|v| number_in(v, "kmPerL", 0.5, 100.0)).transpose()?.map(num_json);
    let driver = optional(args, "driver").map(|v| text_of(v, "driver", 60)).transpose()?;
    let fence = match optional(args, "fence") {
        None => Value::Null,
        Some(f) => {
            let point = Point::of(f).ok_or(Refusal::Bad("fence"))?;
            let radius = whole_in(f.get("radiusM").ok_or(Refusal::Bad("fence"))?, "fence", MIN_RADIUS_M, MAX_RADIUS_M)?;
            json!({ "lat": point.json()["lat"], "lng": point.json()["lng"], "radiusM": radius })
        }
    };
    let id = match optional(args, "id") {
        Some(v) => {
            let id = id_of(v, "id")?;
            replica.hh.facts.current(Topic::Vehicle, &id).ok_or(Refusal::NotFound)?;
            id
        }
        None => new_id("v", ctx),
    };
    write(ctx, Topic::Vehicle, &id, json!({ "name": name, "plate": plate, "fuelType": fuel, "tankL": tank, "kmPerL": km_per_l, "driver": driver, "fence": fence }));
    done(&["hh-car", "vehicle", "spot-check", "export", "household", "setup", "home"], &id)
}

/// What a value of a rule must be.
enum Shape {
    Num(f64, f64),
    Choice(&'static [&'static str]),
    Bool,
    Time,
    Tier,
}

/// The keys of each rule group the pages send, and what each must be.
fn rule_shape(group: &str, key: &str) -> Option<Shape> {
    Some(match (group, key) {
        ("pay", "rate" | "floor") => Shape::Num(0.0, 100_000_000.0),
        ("pay", "period") => Shape::Choice(&["weekly", "monthly"]),
        ("pay", "cut") => Shape::Time,
        ("pay", "ackHours") => Shape::Num(1.0, 720.0),
        ("pay", "advances") | ("face", "perShift" | "keepPhotos") => Shape::Bool,
        ("face", "mode") => Shape::Choice(&["off", "selfie", "match"]),
        ("face", "randomRechecks") => Shape::Num(0.0, 20.0),
        ("driving", "toleranceKmh" | "marginKmh") => Shape::Num(0.0, 100.0),
        ("driving", "maxKmh") => Shape::Num(10.0, 300.0),
        ("fuel", k) if FUEL_TYPES.contains(&k) => Shape::Num(0.0, 10_000.0),
        ("alerts", "urgent" | "daily" | "record") => Shape::Tier,
        _ => return None,
    })
}

fn rule_value(shape: &Shape, value: &Value) -> Result<Value, Refusal> {
    let bad = Refusal::Bad("values");
    Ok(match shape {
        Shape::Num(min, max) => num_json(number_in(value, "values", *min, *max)?),
        Shape::Choice(options) => json!(value.as_str().filter(|s| options.contains(s)).ok_or(bad)?),
        Shape::Bool => json!(value.as_bool().ok_or(bad)?),
        Shape::Time => {
            clock_ok(value, "values")?;
            value.clone()
        }
        Shape::Tier => {
            let kinds = value.as_array().ok_or(Refusal::Bad("values"))?;
            let ok = kinds.iter().all(|k| k.as_str().is_some_and(|s| !s.is_empty() && s.len() <= 40 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')));
            if !ok {
                return Err(bad);
            }
            value.clone()
        }
    })
}

fn rule_summary(group: &str, values: &Map<String, Value>) -> Value {
    match (group, values.get("rate").and_then(Value::as_f64)) {
        ("pay", Some(rate)) => {
            let per = if values.get("period").and_then(Value::as_str) == Some("weekly") { "a week" } else { "a month" };
            t(&format!("Rs {rate:.0} {per}"))
        }
        ("pay", None) => t("Pay settings"),
        ("face", _) => t("Face check settings"),
        ("driving", _) => t("Driving settings"),
        ("fuel", _) => t("Fuel prices"),
        _ => t("Alert tiers"),
    }
}

fn save_rule(args: &Value, ctx: &mut CommandCtx) -> Outcome {
    only_fields(args, &["group", "values", "validFrom"])?;
    let group = text_of(required(args, "group")?, "group", 8)?;
    if !["pay", "face", "driving", "fuel", "alerts"].contains(&group) {
        return Err(Refusal::Bad("group"));
    }
    let given = required(args, "values")?.as_object().ok_or(Refusal::Bad("values"))?;
    // A key the group does not know is not stored (the page also sends `validFrom` inside `values`); a value it knows must fit.
    let mut values = Map::new();
    for (key, value) in given {
        if let Some(shape) = rule_shape(group, key) {
            values.insert(key.clone(), if value.is_null() { Value::Null } else { rule_value(&shape, value)? });
        }
    }
    if values.is_empty() {
        return Err(Refusal::Bad("values"));
    }
    let valid_from = optional(args, "validFrom").map(|v| date_of(v, "validFrom")).transpose()?.map(|d| d.to_string());
    let summary = rule_summary(group, &values);
    write(ctx, Topic::Rule, group, json!({ "values": values, "validFrom": valid_from, "summary": summary }));
    done(&["hh-rules", "hh-car", "hh-driver", "household", "setup", "home"], group)
}

fn add_service(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Outcome {
    only_fields(args, &["vehicleId", "entry"])?;
    let vehicle = id_of(required(args, "vehicleId")?, "vehicleId")?;
    replica.hh.facts.current(Topic::Vehicle, &vehicle).ok_or(Refusal::NotFound)?;
    let entry = required(args, "entry")?;
    let date = date_of(entry.get("date").ok_or(Refusal::Missing("entry"))?, "entry")?;
    let label = match entry.get("label").ok_or(Refusal::Missing("entry"))? {
        Value::String(s) => t(text_of(&Value::String(s.clone()), "entry", 80)?),
        o @ Value::Object(_) => {
            let en = text_of(o.get("en").unwrap_or(&Value::Null), "entry", 80)?;
            let ur = o.get("ur").and_then(Value::as_str).map_or(en, str::trim);
            json!({ "en": en, "ur": if ur.is_empty() { en } else { ur } })
        }
        _ => return Err(Refusal::Bad("entry")),
    };
    let km = optional(entry, "km").map(|v| whole_in(v, "entry", 0, 9_999_999)).transpose()?;
    let key = format!("{vehicle}/{:x}", ctx.now_ms);
    write(ctx, Topic::Service, &key, json!({ "vehicleId": vehicle, "date": date.to_string(), "label": label, "km": km }));
    done(&["vehicle", "hh-car"], &key)
}

// ---- delegates ---------------------------------------------------------------------------------------------------------------

/// A delegate who is still allowed in: the current body of the fact, or the refusal.
fn live_delegate<'a>(args: &Value, replica: &'a Replica) -> Result<(String, &'a Value), Refusal> {
    let id = id_of(required(args, "id")?, "id")?;
    let body = replica.hh.facts.current(Topic::Delegate, &id).filter(|b| b["revoked"] != json!(true)).ok_or(Refusal::NotFound)?;
    Ok((id, body))
}

fn invite_delegate(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Outcome {
    only_fields(args, &["id", "name"])?;
    let name = text_of(required(args, "name")?, "name", 60)?;
    let id = optional(args, "id").map_or_else(|| Ok(new_id("dg", ctx)), |v| id_of(v, "id"))?;
    if replica.hh.facts.current(Topic::Delegate, &id).is_some() {
        return Err(Refusal::Other("already_invited"));
    }
    write(ctx, Topic::Delegate, &id, json!({ "name": name, "types": [], "invited": true, "revoked": false }));
    done(&["delegates", "hh-rules"], &id)
}

fn set_delegate_access(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Outcome {
    only_fields(args, &["id", "type", "granted"])?;
    let (id, body) = live_delegate(args, replica)?;
    let kind = text_of(required(args, "type")?, "type", 16)?;
    if !RECORD_TYPES.contains(&kind) {
        return Err(Refusal::Bad("type"));
    }
    let granted = required(args, "granted")?.as_bool().ok_or(Refusal::Bad("granted"))?;
    let has = |k: &str| body["types"].as_array().is_some_and(|l| l.iter().any(|v| v.as_str() == Some(k)));
    let types: Vec<&str> = RECORD_TYPES.iter().copied().filter(|k| if *k == kind { granted } else { has(k) }).collect();
    let mut next = body.clone();
    next["types"] = json!(types);
    write(ctx, Topic::Delegate, &id, next);
    done(&["delegates", "hh-rules"], &id)
}

fn revoke_delegate(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Outcome {
    only_fields(args, &["id"])?;
    let (id, body) = live_delegate(args, replica)?;
    let mut next = body.clone();
    next["types"] = json!([]);
    next["revoked"] = json!(true);
    write(ctx, Topic::Delegate, &id, next);
    done(&["delegates", "hh-rules"], &id)
}

// ---- export, the end of the employment and the odometer check --------------------------------------------------------------

fn export_records(args: &Value, ctx: &mut CommandCtx) -> Outcome {
    only_fields(args, &["what", "range", "vehicle", "driver", "format"])?;
    let what = required(args, "what")?.as_array().filter(|w| !w.is_empty() && w.len() <= 10).ok_or(Refusal::Bad("what"))?;
    let format = optional(args, "format").map_or(Ok("csv"), |v| text_of(v, "format", 3))?;
    if !["csv", "pdf"].contains(&format) {
        return Err(Refusal::Bad("format"));
    }
    let pick = |key: &'static str| optional(args, key).map(|v| id_of(v, key)).transpose();
    let key = new_id("x", ctx);
    let body = json!({ "what": what, "range": optional(args, "range"), "vehicle": pick("vehicle")?, "driver": pick("driver")?, "format": format });
    write(ctx, Topic::Export, &key, body);
    done(&["export"], &key)
}

fn end_employment(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Outcome {
    only_fields(args, &["lastDay", "loanChoice", "loanRemainder"])?;
    if replica.driver.is_none() {
        return Err(Refusal::Other("no_driver"));
    }
    if replica.hh.facts.current(Topic::Employment, "employment").is_some() {
        return Err(Refusal::Other("already_ended"));
    }
    let last_day = date_of(required(args, "lastDay")?, "lastDay")?;
    let choice = text_of(required(args, "loanChoice")?, "loanChoice", 12)?;
    if !["whole", "instalments"].contains(&choice) {
        return Err(Refusal::Bad("loanChoice"));
    }
    write(ctx, Topic::Employment, "employment", json!({ "lastDay": last_day.to_string(), "loanChoice": choice }));
    done(&["end-employment", "household", "hh-driver", "home", "money"], "employment")
}

fn save_spot_check(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Outcome {
    only_fields(args, &["vehicleId", "typed", "read"])?;
    let facts = &replica.hh.facts;
    let vehicle = match optional(args, "vehicleId") {
        Some(v) => id_of(v, "vehicleId")?,
        None => facts.list(Topic::Vehicle).first().map(|(k, _)| (*k).to_owned()).ok_or(Refusal::NotFound)?,
    };
    facts.current(Topic::Vehicle, &vehicle).ok_or(Refusal::NotFound)?;
    let typed = whole_in(required(args, "typed")?, "typed", 0, 9_999_999)?;
    let read = optional(args, "read").map(|v| whole_in(v, "read", 0, 9_999_999)).transpose()?;
    let key = format!("{vehicle}/{:x}", ctx.now_ms);
    write(ctx, Topic::SpotCheck, &key, json!({ "vehicleId": vehicle, "typed": typed, "read": read, "differs": read.is_some_and(|r| r != typed) }));
    done(&["spot-check", "vehicle"], &key)
}
