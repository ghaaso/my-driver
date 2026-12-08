//! Owner unit: md-x-server-main
//! The `md-server` binary: configuration from the environment, then `routes::app::build_server`, served until SIGTERM.

use md_server::{
    edge::{init_logging, serve},
    metrics::metrics_router,
    routes::app::{DRAIN, ServerConfig, build_server},
};
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_logging()?;
    // A missing setting is named here and nothing else is started.
    let cfg = ServerConfig::from_env()?;
    let (listen, metrics_listen) = (cfg.listen, cfg.metrics_listen);
    let server = build_server(cfg).await?;
    let server_metrics = server.metrics.clone();
    let listener = tokio::net::TcpListener::bind(listen).await?;
    tracing::info!("listening on {listen}");
    let stop = CancellationToken::new();
    // The metrics listener is separate from the public one (default loopback); it is not part of `server.app`.
    if !metrics_listen.ip().is_loopback() {
        tracing::warn!("metrics are served on a non-loopback address {metrics_listen}; keep it off the public network");
    }
    let metrics_listener = tokio::net::TcpListener::bind(metrics_listen).await?;
    let metrics_stop = stop.clone();
    tokio::spawn(async move {
        let app = metrics_router(server_metrics);
        if let Err(e) = axum::serve(metrics_listener, app).with_graceful_shutdown(metrics_stop.cancelled_owned()).await {
            tracing::error!("metrics listener stopped: {e}");
        }
    });
    let on_signal = stop.clone();
    tokio::spawn(async move {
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
        on_signal.cancel();
    });
    serve(listener, server.app.clone(), stop, DRAIN).await?;
    server.stop_jobs();
    Ok(())
}
