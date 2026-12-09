//! Owner unit: md-x-int-w3-owner. Tests int_w3_owner_001 and 002.

use md_owner::replica::{FindPoint, FindState};
use md_owner::{CommandCtx, Replica, handle, query};
use serde_json::json;

/// int_w3_owner_001: approve_reward, propose_goal, send_statement and send_thanks are reached by name (an answer, never `None`).
#[test]
fn int_w3_owner_001_money_commands_are_reachable_by_name() {
    let replica = Replica::default();
    let mut ctx = CommandCtx::default();
    for cmd in ["approve_reward", "propose_goal", "send_statement", "send_thanks"] {
        let answer = handle(cmd, &json!({ "cmd": cmd }), &replica, &mut ctx);
        assert!(answer.is_some(), "command {cmd} must be reachable by its name");
        assert_ne!(answer.and_then(|a| a.error).as_deref(), Some("bad_command"), "command {cmd}");
    }
    assert!(handle("nope", &json!({}), &replica, &mut ctx).is_none());
}

/// int_w3_owner_002: the find view carries ownPoint and driverPoint as {lat, lng} in degrees, and null for a missing fix.
#[test]
fn int_w3_owner_002_find_view_carries_both_points() {
    let mut r = Replica { built: true, ..Replica::default() };
    let none = query("find", &json!({}), &r).expect("find view");
    assert_eq!(none["mode"], "noFix", "no session: {none}");

    let session = md_types::ids::EventId::from_u128(7);
    r.home2.find = Some(FindState {
        session,
        started_ms: r.now_ms,
        driver: Some(FindPoint { lat_e7: 315_183_000, lon_e7: 743_490_000, accuracy_m: 10 }),
        own: Some(FindPoint { lat_e7: 315_173_000, lon_e7: 743_480_000, accuracy_m: 10 }),
    });
    let both = query("find", &json!({}), &r).expect("find view");
    assert_eq!(both["ownPoint"], json!({ "lat": 31.5173, "lng": 74.348 }));
    assert_eq!(both["driverPoint"], json!({ "lat": 31.5183, "lng": 74.349 }));

    if let Some(f) = r.home2.find.as_mut() {
        f.own = None;
    }
    let missing = query("find", &json!({}), &r).expect("find view");
    assert!(missing["ownPoint"].is_null(), "no own fix: {missing}");
    assert_eq!(missing["driverPoint"]["lat"], json!(31.5183));
}
