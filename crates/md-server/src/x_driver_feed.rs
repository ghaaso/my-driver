//! Owner unit: md-x-int-drv-feed
//! K-D5 of INTEGRATION-PLAN section 17.2: `GET /v1/households/{household_id}/driver-feed?cursor=` for a driver device. It answers
//! `{records, cursor}`: the signed records (base64, as stored) that the household's owner wrote for the driver and that no other
//! projection serves (profile accepted, leave decided, goal proposed, reward approved, statement sent, thank-you). Deny by
//! default: a record is served only when its author device is an owner device of the household (the directory says so) and its tag
//! is on [`ADDRESSED`] or in the Notify block. The household log is never served whole; flags, evidence and pay-book records
//! have their own routes or none.
//!
//! The cursor is the log position the pull route uses (a decimal text, empty or absent for the start). The answer's `cursor` is the
//! position after the last record looked at, so a second call with it returns only newer records. A call looks at no more than
//! [`MAX_PAGES`] pages, so an answer with no records can still carry a newer cursor: the caller asks again with it.

use std::{collections::HashMap, sync::Arc};

use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use md_identity::roles::Role;
use md_records::{
    envelope::Envelope,
    tags::{Tag, TagOwner},
};
use md_types::ids::DeviceId;
use md_wire::codec;
use serde::{Deserialize, Serialize};

use crate::edge::problem;
use crate::routes::{Api, Caller};

/// Owner-written kinds served to the driver: the reward entry (reward approved) and the goal proposal, both of the Rewards block.
/// A new owner-to-driver kind that is not in the Notify block adds its tag here.
/// md-x-int-drv-ffi added four owner kinds the driver's phone reads: TermsAccepted (100, profile accepted), NewDeviceApproval (101),
/// Correction (10) and DayCorrected (704).
const ADDRESSED: [Tag; 6] = [
    Tag::new(TagOwner::Rewards, 0),
    Tag::new(TagOwner::Rewards, 2),
    Tag::new(TagOwner::Identity, 0),
    Tag::new(TagOwner::Identity, 1),
    Tag::new(TagOwner::Records, 10),
    Tag::new(TagOwner::Flags, 4),
];

/// Most pages of the log one call looks at.
const MAX_PAGES: usize = 16;

#[derive(Deserialize)]
pub struct FeedQuery {
    cursor: Option<String>,
}

#[derive(Serialize)]
struct FeedAnswer {
    records: Vec<String>,
    cursor: String,
}

/// True when `tag` is a kind the owner writes for the driver.
fn addressed(tag: Tag) -> bool {
    ADDRESSED.contains(&tag) || TagOwner::owner_of(tag.get()) == Some(TagOwner::Notify)
}

fn not_found() -> Response {
    problem(StatusCode::NOT_FOUND, "not-found", "No such resource")
}

/// `GET /v1/households/{household_id}/driver-feed`: another household's path is 404 (ADR-007 D6), a caller of its own household
/// that is not a driver is 403, a cursor that is not a decimal number is 400.
pub async fn driver_feed(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>, Query(q): Query<FeedQuery>) -> Response {
    let Ok(household) = codec::household_id_from_hex(&h) else { return problem(StatusCode::BAD_REQUEST, "bad-request", "Malformed household id") };
    if household != caller.household {
        return not_found();
    }
    if caller.role != Role::Driver {
        return problem(StatusCode::FORBIDDEN, "forbidden", "Not allowed for this caller");
    }
    let mut after: u64 = match q.cursor.as_deref() {
        None | Some("") => 0,
        Some(c) => match c.parse() {
            Ok(n) => n,
            Err(_) => return problem(StatusCode::BAD_REQUEST, "bad-request", "Malformed cursor"),
        },
    };
    let mut roles: HashMap<DeviceId, Option<Role>> = HashMap::new();
    let mut records = Vec::new();
    for _ in 0..MAX_PAGES {
        let page = match api.state.page(household, after).await {
            Ok(p) => p,
            Err(e) => return e.into_response(),
        };
        for bytes in &page.records {
            // A stored record that does not decode is not served (the pull route is the owner's, and it holds the bytes).
            let Ok(env) = Envelope::decode(bytes) else { continue };
            if !addressed(env.tag) {
                continue;
            }
            let device = env.id.device();
            let role = match roles.get(&device) {
                Some(r) => *r,
                None => {
                    let r = api.directory.device_role(household, device).await;
                    roles.insert(device, r);
                    r
                }
            };
            if role == Some(Role::Owner) {
                records.push(codec::b64_encode(bytes));
            }
        }
        after = page.last;
        if !page.more {
            break;
        }
    }
    Json(FeedAnswer { records, cursor: after.to_string() }).into_response()
}
