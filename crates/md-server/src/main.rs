//! Owner unit: md-x-server-main
//! The `md-server` binary: configuration from the environment, then `routes::app::build_server`, served until SIGTERM.

use md_server::{
    edge::{init_logging, serve},
    routes::app::{DRAIN, ServerConfig, build_server},
};
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_logging()?;
    // A missing setting is named here and nothing else is started.
    let cfg = ServerConfig::from_env()?;
    let listen = cfg.listen;
    let server = build_server(cfg).await?;
    let listener = tokio::net::TcpListener::bind(listen).await?;
    tracing::info!("listening on {listen}");
    let stop = CancellationToken::new();
    let on_signal = stop.clone();
    tokio::spawn(async move {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! { _ = term.recv() => {}, _ = tokio::signal::ctrl_c() => {} }
            }
            Err(e) => tracing::error!("cannot listen for SIGTERM: {e}"),
        }
        on_signal.cancel();
    });
    serve(listener, server.app.clone(), stop, DRAIN).await?;
    server.stop_jobs();
    Ok(())
}
