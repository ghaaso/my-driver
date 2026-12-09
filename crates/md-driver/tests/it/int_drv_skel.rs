//! Owner unit: md-x-int-drv-skel
//! int_drv_skel_001 to int_drv_skel_003: the K-D6 skeleton of md-driver (view ids, command names, K1/K2 answers) and the place of
//! the new crate in xtask's layer lists.

use std::path::{Path, PathBuf};

use md_driver::{CmdResult, CommandCtx, DriverReplica, Feeds, ReplicaError, command_name, handle, query};
use md_types::ids::{DeviceId, HouseholdId};
use md_types::time::Timestamp;
use serde_json::{Value, json};

/// The 23 view ids of DRIVER-UI K-D1, written out here independently of `md_driver::VIEW_IDS`.
const VIEWS: [&str; 23] = [
    "join", "profile", "status", "consent", "duty", "trip", "errand", "fuel", "checklist", "face-check", "pay", "pay-notice", "payment",
    "statement", "advance", "pay-book", "me", "progress", "rewards", "leave", "driving", "records", "details",
];

/// The 28 command names of DRIVER-UI K-D2, written out here independently of `md_driver::COMMAND_NAMES`.
const COMMANDS: [&str; 28] = [
    "join", "send_profile", "permission_answer", "consent_decide", "contract_sign", "face_enrol", "duty_start", "duty_end",
    "trip_answer", "place_add", "parking_photo", "errand_step", "fuel_record", "odometer_record", "checklist_answer",
    "checklist_finish", "face_check", "emergency", "notice_seen", "payment_answer", "statement_answer", "advance_request",
    "expense_record", "goal_answer", "leave_request", "payout_set", "consent_withdraw", "export",
];

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// int_drv_skel_001: the crate builds and exports exactly the 23 view ids and the K-D2 command names, each name once.
#[test]
fn int_drv_skel_001_the_view_ids_and_command_names_are_the_contract() {
    assert_eq!(VIEWS.len(), 23);
    assert_eq!(COMMANDS.len(), 28);
    assert_eq!(md_driver::VIEW_IDS, VIEWS);
    assert_eq!(md_driver::COMMAND_NAMES, COMMANDS);
    for list in [&VIEWS[..], &COMMANDS[..]] {
        let mut sorted = list.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), list.len(), "a name is listed twice");
    }
}

/// int_drv_skel_002: `query` answers the K1 `notBuilt` object for each known view and `None` for an unknown id; `handle` answers the
/// K2 `not_built` envelope for each known command and `None` for an unknown name; the replica builds from empty feeds and refuses a
/// record that is not an envelope.
#[test]
fn int_drv_skel_002_query_and_handle_follow_k1_and_k2() {
    let replica = DriverReplica::default();
    assert!(!replica.built);
    for view in VIEWS {
        assert_eq!(query(view, &json!({}), &replica), Some(json!({ "notBuilt": true })), "view {view}");
    }
    for view in ["", "nope", "Join", "join ", "home", "face-checks"] {
        assert_eq!(query(view, &json!({}), &replica), None, "view {view:?}");
    }

    let mut ctx = CommandCtx::default();
    for cmd in COMMANDS {
        let answer = handle(cmd, &json!({ "cmd": cmd }), &replica, &mut ctx).map(|a| a.to_json());
        assert_eq!(answer, Some(json!({ "ok": false, "error": "not_built", "effects": [] })), "command {cmd}");
    }
    assert_eq!(handle("nope", &json!({}), &replica, &mut ctx), None);
    assert_eq!(handle("sign_up", &json!({}), &replica, &mut ctx), None);
    assert_eq!(handle("", &json!({}), &replica, &mut ctx), None);
    assert!(ctx.writes.is_empty());

    for key in ["cmd", "type", "name", "command"] {
        assert_eq!(command_name(&json!({ key: "duty_start" })), Some("duty_start"), "key {key}");
    }
    assert_eq!(command_name(&Value::Null), None);
    let ok = CmdResult::ok(vec!["pay".to_owned()]).with_id("x-1").with_queued().to_json();
    assert_eq!(ok, json!({ "ok": true, "effects": ["pay"], "id": "x-1", "queued": true }));

    let (device, household) = (DeviceId::from_u128(7), HouseholdId::from_u128(9));
    let built = DriverReplica::from_feeds(device, household, &[], &Feeds::default(), Timestamp::from_unix_millis(1_000)).expect("empty feeds build");
    assert!(built.built);
    assert_eq!((built.household, built.device, built.now_ms), (Some(household), Some(device), 1_000));
    let bad = Feeds { driver_feed: vec![vec![1, 2, 3]], ..Feeds::default() };
    let refused = DriverReplica::from_feeds(device, household, &[], &bad, Timestamp::from_unix_millis(1_000));
    assert!(matches!(refused, Err(ReplicaError::Envelope { source_name: "driver-feed", index: 0, .. })), "{refused:?}");
}

/// int_drv_skel_003: md-driver is a workspace dependency, is listed in xtask's `ADAPTERS`, and xtask's invariants count 35 crates and
/// 15 adapters.
#[test]
fn int_drv_skel_003_md_driver_is_an_adapter_of_the_workspace() {
    let root = workspace_root();
    let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));

    let source = read("crates/xtask/src/workspace.rs");
    let start = source.find("pub const ADAPTERS").expect("ADAPTERS in workspace.rs");
    let end = start + source[start..].find("];").expect("end of ADAPTERS");
    assert!(source[start..end].contains("\"md-driver\""), "md-driver is not in ADAPTERS");
    assert!(source[start..end].starts_with("pub const ADAPTERS: [&str; 15]"), "ADAPTERS is not sized 15");

    let invariants = read("crates/xtask/tests/it/invariants.rs");
    assert!(invariants.contains("names.len() == 35"), "invariants.rs does not count 35 crates");
    assert!(invariants.contains("ADAPTERS.len() == 15"), "invariants.rs does not count 15 adapters");

    let root_manifest = read("Cargo.toml");
    assert!(root_manifest.contains("md-driver = { path = \"crates/md-driver\" }"), "md-driver is not a workspace dependency");
}
