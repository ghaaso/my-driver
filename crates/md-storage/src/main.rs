//! md-storage: the object store binary. `md-storage --dir <path> --listen 127.0.0.1:<port>`.
//! Exit 0 after a clean stop, 1 for a refused (non-loopback) address or a runtime failure, 2 for a usage error.

use std::process::ExitCode;
use std::sync::Arc;

use anyhow::Context;
use md_storage::{Config, Store, router};

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cfg = match Config::from_args(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("md-storage: {e}");
            return ExitCode::from(e.exit_code());
        }
    };
    // Logs go to stderr; stdout carries only the one "listening" line the start scripts read.
    let _ = tracing_subscriber::fmt().with_writer(std::io::stderr).try_init();
    match run(cfg).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("md-storage: {e:#}");
            ExitCode::from(1)
        }
    }
}

async fn run(cfg: Config) -> anyhow::Result<()> {
    let store = Arc::new(Store::open(&cfg.dir).await.with_context(|| format!("cannot open --dir {}", cfg.dir.display()))?);
    let listener = tokio::net::TcpListener::bind(cfg.listen).await.with_context(|| format!("cannot listen on {}", cfg.listen))?;
    println!("md-storage listening on {}", listener.local_addr().context("listener address")?);
    axum::serve(listener, router(store)).with_graceful_shutdown(stop_signal()).await.context("serving")?;
    Ok(())
}

/// Resolves on ctrl-c, or on SIGTERM where the platform has it.
async fn stop_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! { _ = term.recv() => {}, _ = tokio::signal::ctrl_c() => {} }
            }
            Err(e) => tracing::error!("cannot listen for SIGTERM: {e}"),
        }
    }
    #[cfg(not(unix))]
    {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!("cannot listen for ctrl-c: {e}");
        }
    }
}
