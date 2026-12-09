//! Owner unit: md-x-int-srv-traffic
//! Module `x_traffic` of md-server: the fleet's edge speed summaries (TRAF-003, TRAF-005). A driver device uploads what its
//! trips measured, `POST /v1/households/{household_id}/traffic-speeds` (driver only, own household only):
//! `{"city": <1..=64 printable characters>, "summaries": [{"edge_id": u64, "bucket": 0..=95, "at_ms": Unix ms, "speed_kmh":
//! 0..=300, "usual_kmh": 1..=300}, ..]}`, 1 to 200 summaries, no other members. `bucket` is the 15-minute slot of the day;
//! `usual_kmh` is the car's own typical speed on that edge and slot. A malformed body is refused 400 whole; a summary older
//! than an hour, or one a device already sent for the same edge and slot at that time or later, is ignored and counted; one
//! more than five minutes in the future makes the body malformed.
//!
//! The server keeps the summaries in memory (single replica, like `feeds`; a restart starts empty), at most one per device,
//! edge and slot, for one hour. Each upload runs md-traffic's `detect_jams` over the touched edges of the city: the baseline of
//! an edge and slot is the median of the `usual_kmh` values reported, and a car is a device. A new jam item (md-traffic's
//! `dedupe` rule decides what is new) goes as a traffic notice to the owner devices of every household whose own summaries
//! covered that edge. The item and the notice name no household, driver or car. A notice that cannot be queued is logged and
//! not retried; it never fails the upload.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::{Arc, Mutex, PoisonError},
};

use axum::{
    Extension, Json, Router,
    body::Bytes,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
};
use md_identity::roles::Role;
use md_traffic::{
    aggregation::{SpeedReport, detect_jams},
    dedupe::is_duplicate,
    expiry::{EdgeId, ItemLocation, TrafficItem},
    wording::{Affected, Urgency, owner_alert},
};
use md_types::{
    ids::{DeviceId, HouseholdId},
    time::Timestamp,
};
use md_wire::codec;
use serde::{Deserialize, Serialize};

use crate::{
    edge::problem,
    routes::{Api, ApiError, Caller},
};

const MAX_SUMMARIES: usize = 200;
const MAX_REPORTS: usize = 10_000;
const MAX_HOUSEHOLDS: usize = 100_000;
const MAX_EDGES_PER_HOUSEHOLD: usize = 2_000;
const MAX_TEXT_CHARS: usize = 64;
const BUCKETS_PER_DAY: u32 = 96;
const MAX_SPEED_KMH: u32 = 300;
const KEEP_MS: i64 = 60 * 60_000;
const FUTURE_MS: i64 = 5 * 60_000;
const SOURCE: &str = "fleet";

type Res<T> = Result<T, Response>;

/// One edge speed summary as the phone sends it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeedSummary {
    pub edge_id: u64,
    pub bucket: u32,
    pub at_ms: i64,
    pub speed_kmh: u32,
    pub usual_kmh: u32,
}

/// The body of `POST .../traffic-speeds`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeedUpload {
    pub city: String,
    pub summaries: Vec<SpeedSummary>,
}

/// What the upload answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeedUploadResponse {
    pub accepted: u32,
    pub ignored: u32,
}

struct Stored {
    city: String,
    report: SpeedReport,
    usual_kmh: u32,
}

#[derive(Default)]
struct Inner {
    /// Keyed by (device, edge, slot): the latest summary of each.
    reports: HashMap<(u128, u64, u32), Stored>,
    /// The edges each household's own summaries covered.
    corridors: HashMap<u128, BTreeSet<u64>>,
    raised: Vec<TrafficItem>,
}

/// The fleet's summaries and the jams raised from them. One per router.
#[derive(Default)]
pub struct Fleet(Mutex<Inner>);

struct Ingested {
    accepted: u32,
    ignored: u32,
    jams: Vec<(TrafficItem, Vec<HouseholdId>)>,
}

/// An opaque per-device tag, used only to count distinct cars; md-traffic never copies it into an item.
fn reporter_tag(device: DeviceId) -> u64 {
    let v = device.as_u128();
    u64::try_from(v & u128::from(u64::MAX)).unwrap_or(0) ^ u64::try_from(v >> 64).unwrap_or(0)
}

fn text_ok(s: &str) -> bool {
    (1..=MAX_TEXT_CHARS).contains(&s.chars().count()) && !s.chars().any(char::is_control)
}

fn upload_ok(up: &SpeedUpload, now_ms: i64) -> bool {
    text_ok(&up.city)
        && (1..=MAX_SUMMARIES).contains(&up.summaries.len())
        && up.summaries.iter().all(|s| {
            s.bucket < BUCKETS_PER_DAY
                && s.speed_kmh <= MAX_SPEED_KMH
                && (1..=MAX_SPEED_KMH).contains(&s.usual_kmh)
                && (0..=now_ms.saturating_add(FUTURE_MS)).contains(&s.at_ms)
        })
}

impl Fleet {
    fn ingest(&self, caller: &Caller, up: SpeedUpload, now: Timestamp) -> Ingested {
        let mut guard = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let inner = &mut *guard;
        let oldest = now.unix_millis().saturating_sub(KEEP_MS);
        inner.reports.retain(|_, s| s.report.at.unix_millis() >= oldest);
        inner.raised.retain(|i| !i.is_expired(now));
        let (device, household) = (caller.device.as_u128(), caller.household.as_u128());
        let reporter = reporter_tag(caller.device);
        let (mut accepted, mut ignored) = (0u32, 0u32);
        let mut touched: BTreeSet<EdgeId> = BTreeSet::new();
        for s in up.summaries {
            let key = (device, s.edge_id, s.bucket);
            let newest_known = inner.reports.get(&key).map(|o| o.report.at.unix_millis());
            let full = inner.reports.len() >= MAX_REPORTS && newest_known.is_none();
            if s.at_ms < oldest || full || newest_known.is_some_and(|t| t >= s.at_ms) {
                ignored = ignored.saturating_add(1);
                continue;
            }
            let edge = EdgeId(s.edge_id);
            inner.reports.insert(
                key,
                Stored {
                    city: up.city.clone(),
                    report: SpeedReport { reporter, edge, bucket: s.bucket, at: Timestamp::from_unix_millis(s.at_ms), speed_kmh: s.speed_kmh },
                    usual_kmh: s.usual_kmh,
                },
            );
            if inner.corridors.len() < MAX_HOUSEHOLDS || inner.corridors.contains_key(&household) {
                let edges = inner.corridors.entry(household).or_default();
                if edges.len() < MAX_EDGES_PER_HOUSEHOLD || edges.contains(&s.edge_id) {
                    edges.insert(s.edge_id);
                }
            }
            touched.insert(edge);
            accepted = accepted.saturating_add(1);
        }
        let jams = Self::raise(inner, &up.city, &touched);
        Ingested { accepted, ignored, jams }
    }

    /// Runs `detect_jams` over the touched edges of `city`; returns each jam not already raised with the households it reaches.
    fn raise(inner: &mut Inner, city: &str, touched: &BTreeSet<EdgeId>) -> Vec<(TrafficItem, Vec<HouseholdId>)> {
        let mut reports = Vec::new();
        let mut usuals: BTreeMap<(EdgeId, u32), Vec<u32>> = BTreeMap::new();
        for s in inner.reports.values().filter(|s| s.city == city && touched.contains(&s.report.edge)) {
            reports.push(s.report);
            usuals.entry((s.report.edge, s.report.bucket)).or_default().push(s.usual_kmh);
        }
        let baseline: BTreeMap<(EdgeId, u32), u32> = usuals
            .into_iter()
            .filter_map(|(k, mut v)| {
                v.sort_unstable();
                v.get(v.len() / 2).map(|m| (k, *m))
            })
            .collect();
        let mut out = Vec::new();
        for item in detect_jams(&reports, |e, b| baseline.get(&(e, b)).copied(), city, SOURCE) {
            if inner.raised.iter().any(|k| is_duplicate(k, &item)) {
                continue;
            }
            let ItemLocation::Edge(edge) = item.location else { continue };
            let mut reached: Vec<u128> = inner.corridors.iter().filter(|(_, edges)| edges.contains(&edge.0)).map(|(h, _)| *h).collect();
            reached.sort_unstable();
            inner.raised.push(item.clone());
            out.push((item, reached.into_iter().map(HouseholdId::from_u128).collect()));
        }
        out
    }
}

/// Queues the notice for every owner device of each household reached. A failure is logged; the upload still succeeds.
async fn notify(api: &Api, item: &TrafficItem, households: &[HouseholdId], now: Timestamp) {
    let alert = owner_alert(item, &item.city, &Affected::TripInProgress { label: "drive".to_owned() }, now);
    let tier = if alert.urgency == Urgency::Urgent { "urgent" } else { "daily" };
    for &household in households {
        for owner in api.directory.owner_devices(household).await {
            if api.enqueue_notice(household, owner, tier, &alert.text).await.is_err() {
                tracing::warn!("could not queue a traffic notice");
            }
        }
    }
}

fn bad_request() -> Response {
    problem(StatusCode::BAD_REQUEST, "bad-request", "Malformed request")
}

async fn upload(
    State(api): State<Arc<Api>>,
    Extension(fleet): Extension<Arc<Fleet>>,
    Extension(caller): Extension<Caller>,
    Path(h): Path<String>,
    body: Bytes,
) -> Res<Response> {
    let household = codec::household_id_from_hex(&h).map_err(|e| ApiError::from(e).into_response())?;
    // The caller's own household only; another household answers like one that does not exist (ADR-007 D6).
    if household != caller.household {
        return Err(problem(StatusCode::NOT_FOUND, "not-found", "No such resource"));
    }
    if caller.role != Role::Driver {
        return Err(problem(StatusCode::FORBIDDEN, "forbidden", "Not allowed for this caller"));
    }
    let up: SpeedUpload = codec::parse_json(&body).map_err(|_| bad_request())?;
    let now = (api.clock)();
    if !upload_ok(&up, now.unix_millis()) {
        return Err(bad_request());
    }
    // The lock is released inside `ingest`; nothing is held across an await.
    let done = fleet.ingest(&caller, up, now);
    for (item, households) in &done.jams {
        notify(&api, item, households, now).await;
    }
    Ok(Json(SpeedUploadResponse { accepted: done.accepted, ignored: done.ignored }).into_response())
}

/// The traffic route; merged into the authenticated router (bearer, caller and idempotency layers wrap it).
pub fn routes() -> Router<Arc<Api>> {
    Router::new().route("/v1/households/{household_id}/traffic-speeds", post(upload)).layer(Extension(Arc::new(Fleet::default())))
}
