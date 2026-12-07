//! Owner unit: md-store-pg
//! Module `pool` of md-store-pg: the connection pool and the adapter's one error type.
//! Plain TCP (`NoTls`): TLS to the database is an operations setting for the deployment, not this adapter.

use deadpool_postgres::{Config, CreatePoolError, Pool, PoolError, Runtime};
use md_types::ids::RecordId;
use tokio_postgres::NoTls;

/// Failure of the PostgreSQL adapter.
#[derive(Debug, thiserror::Error)]
pub enum PgError {
    #[error("cannot create the pool: {0}")]
    Create(#[from] CreatePoolError),
    #[error("no connection available: {0}")]
    Pool(#[from] PoolError),
    #[error("database error: {0}")]
    Db(#[from] tokio_postgres::Error),
    /// Same `(device_id, seq)`, different bytes: a fork or a fault, never silently accepted.
    #[error("record {0:?} already exists with different bytes")]
    Conflict(RecordId),
    #[error("refused: {0}")]
    Refused(String),
}

/// Builds a pool from a `postgres://` URL; connections open on first use.
pub fn connect(url: &str, max_size: usize) -> Result<Pool, PgError> {
    let mut cfg = Config::new();
    cfg.url = Some(url.to_owned());
    cfg.pool = Some(deadpool_postgres::PoolConfig::new(max_size));
    Ok(cfg.create_pool(Some(Runtime::Tokio1), NoTls)?)
}
