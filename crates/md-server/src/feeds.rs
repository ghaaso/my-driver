//! Owner unit: md-x-server-feeds
//! Module `feeds` of md-server: the two outside feeds of ADR-004 (SRV-31 fuel prices, SRV-18 traffic), their jobs and their
//! last good copies, in memory (single replica; a restart fetches again). Feed URLs come from configuration only (https, or
//! http on loopback), a body is untrusted: its size is capped, every field is validated, the whole document is refused if one
//! field is bad, and any failure leaves the previous list in force.
//!
//! Fuel price list (`MD_FUEL_PRICES_URL`), one JSON object, no other members:
//! `{"prices": [{"fuel_type": "petrol"|"high_octane"|"diesel"|"cng", "effective_from_ms": <Unix ms, 0..=4102444800000>,
//! "per_litre_paise": <1..=1000000>}, ..]}`; 1 to 2000 rows, no two rows with the same fuel type and time. Each row is one
//! `PriceList::update`; the price holds from `effective_from_ms` until the next row of that fuel type.
//!
//! Traffic items (`MD_TRAFFIC_URL`), one JSON object, no other members: `{"items": [{"kind": "closure"|"jam"|"accident"|
//! "protest", "location": <location>, "city": <text>, "at_ms": <Unix ms>, "expires_at_ms": <Unix ms, optional>, "source":
//! <text>}, ..]}`; 0 to 5000 items; `city` and `source` are 1 to 64 printable characters; `expires_at_ms` (when given) is after
//! `at_ms`, and without it an item lives 3 hours. A `<location>` is one of `{"type":"point","lat_e7":i32,"lon_e7":i32}`,
//! `{"type":"area","lat_e7":i32,"lon_e7":i32,"radius_m":0..=50000}`, `{"type":"edge","edge_id":u64}` or `{"type":"city"}`
//! (latitude and longitude in degrees times 10^7, in range). An item names no household, driver or car.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError, RwLock},
    time::Duration,
};

use md_fuel::{
    price::{PriceList, PriceVerdict},
    vehicles::FuelType,
};
use md_traffic::{
    dedupe::{dedupe, is_duplicate},
    expiry::{EdgeId, ItemLocation, TrafficItem, TrafficKind, live_items},
    relevance::{CarContext, Relevance, relevance},
    wording::{Affected, Urgency, owner_alert},
};
use md_types::{
    geometry::{LatLon, Latitude, Longitude, Metres},
    ids::HouseholdId,
    money::Money,
    time::Timestamp,
};
use md_wire::dto::{FuelPriceDto, FuelPricesResponse};
use serde::Deserialize;

use crate::{
    jobs::{ClockFn, JobError, spawn_every},
    routes::Api,
};

const MAX_BODY_BYTES: usize = 1024 * 1024;
const MAX_PRICE_ROWS: usize = 2000;
const MAX_TRAFFIC_ITEMS: usize = 5000;
const MAX_TEXT_CHARS: usize = 64;
const MAX_RADIUS_M: u32 = 50_000;
const MAX_PAISE: i64 = 1_000_000;
const MAX_TIME_MS: i64 = 4_102_444_800_000; // 2100-01-01
const MAX_CARS: usize = 100_000;
const MAX_SENT_PER_CAR: usize = 200;
const FETCH_TIMEOUT: Duration = Duration::from_secs(20);
/// How often each feed is fetched: the notified price changes rarely, traffic goes stale in minutes.
pub const FUEL_EVERY: Duration = Duration::from_secs(6 * 3600);
pub const TRAFFIC_EVERY: Duration = Duration::from_secs(300);

fn bad(feed: &str, what: &str) -> JobError {
    JobError::Failed(format!("{feed} feed: {what}"))
}

/// One feed source: the configured URL and an HTTP client that follows no redirect and gives up after 20 s.
pub struct Fetcher {
    client: reqwest::Client,
    url: reqwest::Url,
}

impl Fetcher {
    /// `https`, or `http` on a loopback host (a local stub). The URL is never logged.
    pub fn new(url: &str) -> Result<Self, JobError> {
        let url = reqwest::Url::parse(url).map_err(|_| bad("feed", "the url is not a url"))?;
        let loopback = url.host_str().is_some_and(|h| {
            h.eq_ignore_ascii_case("localhost") || h.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok_and(|a| a.is_loopback())
        });
        if url.scheme() != "https" && !(url.scheme() == "http" && loopback) {
            return Err(bad("feed", "the url must be https"));
        }
        // Idempotent: an Err only means a provider is already installed (the workspace builds rustls with `ring` only).
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::Client::builder()
            .timeout(FETCH_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| bad("feed", "could not build the http client"))?;
        Ok(Self { client, url })
    }

    /// The body of a 200 answer, at most 1 MiB; anything else is an `Err`.
    pub async fn get(&self, feed: &str) -> Result<Vec<u8>, JobError> {
        let mut resp = self.client.get(self.url.clone()).send().await.map_err(|_| bad(feed, "fetch failed"))?;
        if resp.status() != reqwest::StatusCode::OK {
            return Err(bad(feed, "the source did not answer 200"));
        }
        let mut body = Vec::new();
        while let Some(chunk) = resp.chunk().await.map_err(|_| bad(feed, "read failed"))? {
            if body.len().saturating_add(chunk.len()) > MAX_BODY_BYTES {
                return Err(bad(feed, "the body is too large"));
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }
}

fn text_ok(s: &str) -> bool {
    let n = s.chars().count();
    (1..=MAX_TEXT_CHARS).contains(&n) && !s.chars().any(char::is_control)
}

fn time_ok(ms: i64) -> bool {
    (0..=MAX_TIME_MS).contains(&ms)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FuelDoc {
    prices: Vec<FuelRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FuelRow {
    fuel_type: String,
    effective_from_ms: i64,
    per_litre_paise: i64,
}

const FUEL_TYPES: [(&str, FuelType); 4] =
    [("petrol", FuelType::Petrol), ("high_octane", FuelType::HighOctane), ("diesel", FuelType::Diesel), ("cng", FuelType::Cng)];

/// The current list as fetched: the `PriceList` the price check reads, the rows as served, and when it was fetched.
pub struct FuelSnapshot {
    pub list: PriceList,
    pub rows: Vec<FuelPriceDto>,
    pub fetched_at: Timestamp,
}

/// Reads a fuel price list (format in the module comment). The whole list is refused on any bad field.
pub fn parse_fuel_prices(body: &[u8], now: Timestamp) -> Result<FuelSnapshot, JobError> {
    let fail = |what: &str| bad("fuel price", what);
    let doc: FuelDoc = serde_json::from_slice(body).map_err(|_| fail("not the expected json"))?;
    if doc.prices.is_empty() || doc.prices.len() > MAX_PRICE_ROWS {
        return Err(fail("no rows or too many rows"));
    }
    let mut list = PriceList::default();
    let mut rows: Vec<FuelPriceDto> = Vec::with_capacity(doc.prices.len());
    for r in doc.prices {
        let Some(&(_, fuel)) = FUEL_TYPES.iter().find(|(n, _)| *n == r.fuel_type) else { return Err(fail("unknown fuel type")) };
        if !time_ok(r.effective_from_ms) || !(1..=MAX_PAISE).contains(&r.per_litre_paise) {
            return Err(fail("a time or price is out of range"));
        }
        if rows.iter().any(|x| x.fuel_type == r.fuel_type && x.effective_from_ms == r.effective_from_ms) {
            return Err(fail("two rows for the same fuel type and time"));
        }
        list.update(fuel, Timestamp::from_unix_millis(r.effective_from_ms), Money::from_minor(r.per_litre_paise))
            .map_err(|_| fail("a price is not positive"))?;
        rows.push(FuelPriceDto { fuel_type: r.fuel_type, effective_from_ms: r.effective_from_ms, per_litre_paise: r.per_litre_paise });
    }
    rows.sort_by(|a, b| (&a.fuel_type, a.effective_from_ms).cmp(&(&b.fuel_type, b.effective_from_ms)));
    Ok(FuelSnapshot { list, rows, fetched_at: now })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TrafficDoc {
    items: Vec<TrafficRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TrafficRow {
    kind: String,
    location: LocationRow,
    city: String,
    at_ms: i64,
    expires_at_ms: Option<i64>,
    source: String,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum LocationRow {
    Point { lat_e7: i32, lon_e7: i32 },
    Area { lat_e7: i32, lon_e7: i32, radius_m: u32 },
    Edge { edge_id: u64 },
    City,
}

fn point(lat_e7: i32, lon_e7: i32) -> Option<LatLon> {
    Some(LatLon::new(Latitude::from_e7(lat_e7).ok()?, Longitude::from_e7(lon_e7).ok()?))
}

/// Reads traffic items (format in the module comment). The whole document is refused on any bad field.
pub fn parse_traffic(body: &[u8]) -> Result<Vec<TrafficItem>, JobError> {
    let fail = |what: &str| bad("traffic", what);
    let doc: TrafficDoc = serde_json::from_slice(body).map_err(|_| fail("not the expected json"))?;
    if doc.items.len() > MAX_TRAFFIC_ITEMS {
        return Err(fail("too many items"));
    }
    doc.items
        .into_iter()
        .map(|r| {
            let kind = match r.kind.as_str() {
                "closure" => TrafficKind::Closure,
                "jam" => TrafficKind::Jam,
                "accident" => TrafficKind::Accident,
                "protest" => TrafficKind::Protest,
                _ => return Err(fail("unknown kind")),
            };
            let location = match r.location {
                LocationRow::Point { lat_e7, lon_e7 } => ItemLocation::Point(point(lat_e7, lon_e7).ok_or_else(|| fail("coordinates out of range"))?),
                LocationRow::Area { lat_e7, lon_e7, radius_m } if radius_m <= MAX_RADIUS_M => {
                    ItemLocation::Area(point(lat_e7, lon_e7).ok_or_else(|| fail("coordinates out of range"))?, Metres::new(radius_m))
                }
                LocationRow::Area { .. } => return Err(fail("radius out of range")),
                LocationRow::Edge { edge_id } => ItemLocation::Edge(EdgeId(edge_id)),
                LocationRow::City => ItemLocation::CityOnly,
            };
            if !text_ok(&r.city) || !text_ok(&r.source) || !time_ok(r.at_ms) || r.expires_at_ms.is_some_and(|e| !time_ok(e) || e <= r.at_ms) {
                return Err(fail("a text or time field is invalid"));
            }
            Ok(TrafficItem {
                kind,
                location,
                city: r.city,
                at: Timestamp::from_unix_millis(r.at_ms),
                expires_at: r.expires_at_ms.map(Timestamp::from_unix_millis),
                source: r.source,
            })
        })
        .collect()
}

/// The last good copy of each feed, and what the traffic job needs to know about cars. One per server (`Api.feeds`).
#[derive(Default)]
pub struct Feeds {
    fuel: RwLock<Option<Arc<FuelSnapshot>>>,
    traffic: Mutex<Vec<TrafficItem>>,
    cars: Mutex<HashMap<u128, HouseholdId>>,
    sent: Mutex<HashMap<u128, Vec<TrafficItem>>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Feeds {
    /// The current fuel price list, or `None` until one was fetched.
    pub fn fuel(&self) -> Option<Arc<FuelSnapshot>> {
        self.fuel.read().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// The price check of a fuel event against the current list (`NoList` before the first fetch).
    pub fn price_check(&self, event: &md_fuel::events::FuelEvent) -> PriceVerdict {
        self.fuel().map_or(PriceVerdict::NoList, |s| s.list.check(event))
    }

    /// The list as `GET /v1/fuel-prices` serves it.
    pub fn fuel_response(&self) -> Option<FuelPricesResponse> {
        self.fuel().map(|s| FuelPricesResponse { fetched_at_ms: s.fetched_at.unix_millis(), prices: s.rows.clone() })
    }

    /// One fuel fetch. The previous list is replaced only when the new one was read in full.
    pub async fn refresh_fuel(&self, source: &Fetcher, now: Timestamp) -> Result<(), JobError> {
        let snapshot = parse_fuel_prices(&source.get("fuel price").await?, now)?;
        *self.fuel.write().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(snapshot));
        Ok(())
    }

    /// A driver device published a fix for `car` of `household` (called after the relay accepted it): the traffic job looks at
    /// this car while its relay gate stays open.
    pub fn note_car(&self, car: HouseholdId, household: HouseholdId) {
        let mut cars = lock(&self.cars);
        if cars.len() < MAX_CARS || cars.contains_key(&car.as_u128()) {
            cars.insert(car.as_u128(), household);
        }
    }

    /// One traffic pass: fetch, then queue one owner alert per car and relevant item. Returns the alerts queued. A fetch or
    /// parse failure changes nothing and is the only error; a failure to queue one alert is logged and retried next pass.
    pub async fn traffic_pass(&self, api: &Api, source: &Fetcher) -> Result<usize, JobError> {
        let items = parse_traffic(&source.get("traffic").await?)?;
        *lock(&self.traffic) = items;
        Ok(self.alert_pass(api).await)
    }

    /// The matching and queueing half of a pass, on the last good items.
    async fn alert_pass(&self, api: &Api) -> usize {
        let now = (api.clock)();
        let live: Vec<TrafficItem> = {
            let items = lock(&self.traffic);
            live_items(&items, now).into_iter().cloned().collect()
        };
        let items: Vec<TrafficItem> = dedupe(&live).into_iter().cloned().collect();
        for sent in lock(&self.sent).values_mut() {
            sent.retain(|i| !i.is_expired(now));
        }
        let cars: Vec<(HouseholdId, HouseholdId)> = lock(&self.cars).iter().map(|(c, h)| (HouseholdId::from_u128(*c), *h)).collect();
        let mut queued = 0;
        for (car, household) in cars {
            // The relay answers only while its gate is open (duty or a find session).
            let Some(fix) = api.relay.latest(car, now) else {
                lock(&self.cars).remove(&car.as_u128());
                continue;
            };
            let Some(here) = fix.lat_microdeg.checked_mul(10).zip(fix.lon_microdeg.checked_mul(10)).and_then(|(a, o)| point(a, o)) else { continue };
            let context = CarContext { city: String::new(), places: vec![here], corridor: Vec::new() };
            let fresh: Vec<&TrafficItem> = {
                let sent = lock(&self.sent);
                let seen = sent.get(&car.as_u128());
                items
                    .iter()
                    .filter(|i| relevance(i, &context) == Relevance::Alert)
                    .filter(|i| !seen.is_some_and(|s| s.iter().any(|k| is_duplicate(k, i))))
                    .collect()
            };
            for item in fresh {
                if self.queue_alert(api, household, item, now).await {
                    let mut sent = lock(&self.sent);
                    let list = sent.entry(car.as_u128()).or_default();
                    if list.len() >= MAX_SENT_PER_CAR {
                        list.remove(0);
                    }
                    list.push(item.clone());
                    queued += 1;
                }
            }
        }
        queued
    }

    /// Queues the alert for every owner device of the household; true if at least one notice was stored.
    async fn queue_alert(&self, api: &Api, household: HouseholdId, item: &TrafficItem, now: Timestamp) -> bool {
        let alert = owner_alert(item, &item.city, &Affected::TripInProgress { label: "drive".to_owned() }, now);
        let tier = if alert.urgency == Urgency::Urgent { "urgent" } else { "daily" };
        let mut any = false;
        for owner in api.directory.owner_devices(household).await {
            match api.enqueue_notice(household, owner, tier, &alert.text).await {
                Ok(()) => any = true,
                Err(_) => tracing::warn!("could not queue a traffic alert"),
            }
        }
        any
    }
}

/// The fuel price job (ADR-004 SRV-31): a fetch now and then every `period`; a failure is logged and the list stays.
pub fn spawn_fuel_prices(feeds: Arc<Feeds>, source: Arc<Fetcher>, clock: ClockFn, period: Duration) -> tokio::task::JoinHandle<()> {
    spawn_every("fuel-prices", period, move || {
        let (feeds, source, clock) = (feeds.clone(), source.clone(), clock.clone());
        Box::pin(async move { feeds.refresh_fuel(&source, clock()).await })
    })
}

/// The traffic job (ADR-004 SRV-18). It runs in its own task and touches no request path: a source that is down only makes
/// this job log and wait for its next turn.
pub fn spawn_traffic(feeds: Arc<Feeds>, api: Arc<Api>, source: Arc<Fetcher>, period: Duration) -> tokio::task::JoinHandle<()> {
    spawn_every("traffic", period, move || {
        let (feeds, api, source) = (feeds.clone(), api.clone(), source.clone());
        Box::pin(async move { feeds.traffic_pass(&api, &source).await.map(drop) })
    })
}
