//! Owner unit: md-x-int-skel
//! int_skel_001 to int_skel_004: the skeleton answers (K1, K2) and the shape of the new crates.

use std::path::{Path, PathBuf};
use std::process::Command;

use md_owner::{CmdResult, CommandCtx, Replica, command_name, handle, query};
use serde_json::{Value, json};

/// The 34 view ids of the owner UI, written out here independently of `md_owner::VIEW_IDS`.
const VIEWS: [&str; 34] = [
    "home", "setup", "inbox", "flag", "evidence", "decision", "find", "errand", "day", "month", "trip", "live", "driving",
    "face-checks", "checklist-run", "money", "payrun", "payments", "payment", "record-payment", "balances", "loan", "rewards",
    "ledger", "household", "hh-driver", "hh-places", "hh-car", "vehicle", "hh-rules", "delegates", "export", "end-employment",
    "spot-check",
];

/// The 29 command names of the owner UI, written out here independently of `md_owner::COMMAND_NAMES`.
const COMMANDS: [&str; 29] = [
    "sign_up", "invite_driver", "accept_profile", "confirm_deduction", "dismiss_flag", "decide", "start_find", "request_errand",
    "cancel_errand", "approve_hours", "run_pay", "release_pay", "post_without_ack", "void_payment", "record_payment",
    "change_loan_plan", "withdraw_deduction", "save_place", "save_shift", "save_checklist", "save_vehicle", "save_rule",
    "add_service", "set_delegate_access", "revoke_delegate", "invite_delegate", "export_records", "end_employment",
    "save_spot_check",
];

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// int_skel_001: each of the 34 view ids is declared by `md_owner::VIEW_IDS` and `query` reaches it by name (an object, never `None`).
#[test]
fn int_skel_001_query_answers_not_built_for_every_view() {
    assert_eq!(VIEWS.len(), 34);
    assert_eq!(md_owner::VIEW_IDS, VIEWS);
    let replica = Replica::default();
    for view in VIEWS {
        let answer = query(view, &json!({}), &replica);
        assert!(answer.as_ref().is_some_and(Value::is_object), "view {view} must be reachable by its name, got {answer:?}");
    }
}

/// int_skel_002: `query` answers `None` (the host's 404 `unknown_view`) for an id outside the 34.
#[test]
fn int_skel_002_query_answers_none_for_an_unknown_view() {
    let replica = Replica::default();
    for view in ["", "nope", "Home", "home ", "edit-place", "recovery"] {
        assert_eq!(query(view, &json!({}), &replica), None, "view {view:?}");
    }
}

/// int_skel_003: each of the 29 command names is declared by `md_owner::COMMAND_NAMES` and `handle` reaches it by name (a K2 answer
/// with a boolean `ok` and an `effects` array, never `None`); an unknown name answers `None`.
#[test]
fn int_skel_003_handle_answers_not_built_for_every_command() {
    assert_eq!(COMMANDS.len(), 29);
    assert_eq!(md_owner::COMMAND_NAMES, COMMANDS);
    let replica = Replica::default();
    let mut ctx = CommandCtx::default();
    for cmd in COMMANDS {
        let answer: Option<CmdResult> = handle(cmd, &json!({ "cmd": cmd }), &replica, &mut ctx);
        let json = answer.map(|a| a.to_json());
        let reached = json.as_ref().is_some_and(|j| j["ok"].is_boolean() && j["effects"].is_array());
        assert!(reached, "command {cmd} must be reachable by its name, got {json:?}");
    }
    assert_eq!(handle("nope", &json!({}), &replica, &mut ctx), None);
    assert_eq!(handle("", &json!({}), &replica, &mut ctx), None);
    // The pages name the command under one of four keys.
    for key in ["cmd", "type", "name", "command"] {
        assert_eq!(command_name(&json!({ key: "sign_up" })), Some("sign_up"), "key {key}");
    }
    assert_eq!(command_name(&Value::Null), None);
}

/// int_skel_004: the four new crate names are in xtask's `ADAPTERS`, and md-client's normal dependency tree holds no HTTP, TLS or
/// async runtime crate (it is compiled into the phone library).
#[test]
fn int_skel_004_new_crates_are_adapters_and_md_client_is_phone_clean() {
    let root = workspace_root();
    let source = std::fs::read_to_string(root.join("crates/xtask/src/workspace.rs")).expect("read crates/xtask/src/workspace.rs");
    let start = source.find("pub const ADAPTERS").expect("ADAPTERS in workspace.rs");
    let end = start + source[start..].find("];").expect("end of ADAPTERS");
    let adapters = &source[start..end];
    for name in ["md-client", "md-owner", "md-owner-host", "md-storage"] {
        assert!(adapters.contains(&format!("\"{name}\"")), "{name} is not in ADAPTERS");
    }

    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .current_dir(&root)
        .args(["tree", "-p", "md-client", "-e", "normal", "--prefix", "none", "--offline", "--locked"])
        .output()
        .expect("run cargo tree");
    assert!(out.status.success(), "cargo tree failed: {}", String::from_utf8_lossy(&out.stderr));
    let tree = String::from_utf8_lossy(&out.stdout);
    let names: Vec<&str> = tree.lines().filter_map(|l| l.split_whitespace().next()).collect();
    assert!(names.contains(&"md-core") && names.contains(&"serde_json"), "the tree looks empty: {names:?}");
    for name in &names {
        for banned in ["reqwest", "hyper", "tokio", "rustls"] {
            assert!(!name.starts_with(banned), "md-client reaches {name} through its normal dependencies");
        }
    }
}
