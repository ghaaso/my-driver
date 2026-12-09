//! Owner unit: md-c-wire
//! Module `routes` of md-wire: the `/v1` route list. Paths use `{name}` for path parameters.

/// HTTP method of a route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

impl Method {
    /// True for every method that changes server state.
    pub const fn is_mutating(self) -> bool {
        !matches!(self, Method::Get)
    }
}

/// One route: method, path, DTO names of request and response (see `dto::NAMES`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    pub method: Method,
    pub path: &'static str,
    pub request: &'static str,
    pub response: &'static str,
    /// Mutating routes require the `Idempotency-Key` header (ADR-004 D9).
    pub idempotency_key: bool,
}

/// Header carrying the idempotency key on every mutating request.
pub const IDEMPOTENCY_KEY_HEADER: &str = "Idempotency-Key";
/// Header carrying the app version of the caller.
pub const APP_VERSION_HEADER: &str = "App-Version";

const fn get(path: &'static str, response: &'static str) -> Route {
    Route {
        method: Method::Get,
        path,
        request: "Empty",
        response,
        idempotency_key: false,
    }
}

const fn write(
    method: Method,
    path: &'static str,
    request: &'static str,
    response: &'static str,
) -> Route {
    Route {
        method,
        path,
        request,
        response,
        idempotency_key: true,
    }
}

/// The `/v1` route list.
pub const ROUTES: &[Route] = &[
    get("/v1/min-version", "MinVersionResponse"),
    write(
        Method::Post,
        "/v1/enrol/owner",
        "EnrolOwnerRequest",
        "SessionTokens",
    ),
    write(
        Method::Post,
        "/v1/enrol/driver",
        "EnrolDriverRequest",
        "SessionTokens",
    ),
    write(Method::Post, "/v1/auth/nonce", "Empty", "NonceResponse"),
    write(
        Method::Post,
        "/v1/auth/refresh",
        "RefreshRequest",
        "SessionTokens",
    ),
    write(
        Method::Post,
        "/v1/households/{household_id}/records",
        "UploadRequest",
        "UploadResponse",
    ),
    get("/v1/households/{household_id}/records", "PullResponse"),
    get("/v1/households/{household_id}/tree-head", "TreeHeadDto"),
    get(
        "/v1/households/{household_id}/sync-status",
        "SyncStatusResponse",
    ),
    write(
        Method::Post,
        "/v1/households/{household_id}/chunks",
        "ChunkUploadRequest",
        "ChunkUploadResponse",
    ),
    get("/v1/households/{household_id}/outbox", "OutboxResponse"),
    write(
        Method::Post,
        "/v1/households/{household_id}/outbox/ack",
        "AckRequest",
        "Empty",
    ),
    write(
        Method::Put,
        "/v1/devices/{device_id}/push-token",
        "PushTokenRequest",
        "Empty",
    ),
    write(
        Method::Delete,
        "/v1/devices/{device_id}",
        "RevokeDeviceRequest",
        "Empty",
    ),
    get("/v1/households/{household_id}/cars/{car_id}/fix", "FixDto"),
    write(
        Method::Post,
        "/v1/households/{household_id}/cars/{car_id}/fix",
        "FixDto",
        "Empty",
    ),
    write(
        Method::Post,
        "/v1/households/{household_id}/cars/{car_id}/duty",
        "DutyRequest",
        "Empty",
    ),
    write(
        Method::Post,
        "/v1/households/{household_id}/cars/{car_id}/find",
        "Empty",
        "Empty",
    ),
    write(
        Method::Post,
        "/v1/households/{household_id}/cars/{car_id}/find/close",
        "Empty",
        "Empty",
    ),
    get("/v1/households/{household_id}/cars/{car_id}/live", "FixDto"),
    write(
        Method::Post,
        "/v1/households/{household_id}/invites",
        "Empty",
        "InviteResponse",
    ),
    write(
        Method::Post,
        "/v1/households/{household_id}/waivers",
        "WaiverRequest",
        "Empty",
    ),
    write(
        Method::Post,
        "/v1/households/{household_id}/anchors",
        "AnchorRequest",
        "AnchorResponse",
    ),
    get("/v1/fuel-prices", "FuelPricesResponse"),
    write(
        Method::Post,
        "/v1/households/{household_id}/media",
        "MediaUploadRequest",
        "MediaUploadResponse",
    ),
    get(
        "/v1/households/{household_id}/media/{content_id}",
        "MediaResponse",
    ),
];
