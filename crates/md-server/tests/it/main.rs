//! Integration tests of md-server (one `mod` line per test file, sorted).

mod int_drv_feed;
mod int_public;
mod int_srv_404;
mod int_srv_invite;
mod int_srv_traffic;
mod server_api;
mod server_edge;
mod x_core_consent;
mod x_core_fuel;
mod x_core_location;
mod x_core_pay;
mod x_core_workflow;
mod x_load;
#[cfg(unix)]
mod x_ops_scripts;
mod x_record_kinds_2;
mod x_server_archive;
mod x_server_evidence;
mod x_server_evidence_2;
mod x_server_feeds;
mod x_server_flags;
mod x_server_harden;
mod x_server_idem;
mod x_server_main;
mod x_server_media;
#[cfg(unix)]
mod x_server_metrics;
mod x_server_pg;
mod x_server_relay;
mod x_server_rls;
mod x_server_signin;
mod x_server_witness;
