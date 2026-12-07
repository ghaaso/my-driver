//! Owner unit: md-store-pg
//! Module `rls` of md-store-pg: migrations 1000.. (md-wire `pg_migrations`, area `md-store-pg`), the non-owner role,
//! and the per-transaction household setting. Every table has RLS ENABLE and FORCE; with no household set a query sees nothing.

use std::future::Future;
use std::pin::Pin;

use deadpool_postgres::{Pool, Transaction};
use md_types::ids::HouseholdId;

use crate::pool::PgError;

/// A numbered migration. Numbers come from this area's range in `md_wire::pg_migrations` and only grow.
pub struct Migration {
    pub number: u32,
    pub sql: &'static str,
}

/// The role every adapter transaction runs as (`SET LOCAL ROLE`): it owns nothing, so FORCE and the policies bind it.
pub const APP_ROLE: &str = "md_app";

/// The transaction setting the policies read.
pub const HOUSEHOLD_SETTING: &str = "app.household_id";

pub const MIGRATIONS: &[Migration] = &[
    Migration {
        number: 1000,
        sql: "
DO $$ BEGIN
  IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'md_app') THEN CREATE ROLE md_app NOLOGIN; END IF;
END $$;
GRANT md_app TO CURRENT_USER;
GRANT USAGE ON SCHEMA public TO md_app;",
    },
    Migration {
        number: 1001,
        sql: "
CREATE TABLE md_records (
  household_id uuid NOT NULL,
  device_id uuid NOT NULL,
  seq bigint NOT NULL CHECK (seq >= 1),
  bytes bytea NOT NULL,
  PRIMARY KEY (household_id, device_id, seq)
);
ALTER TABLE md_records ENABLE ROW LEVEL SECURITY;
ALTER TABLE md_records FORCE ROW LEVEL SECURITY;
CREATE POLICY household_isolation ON md_records
  USING (household_id = nullif(current_setting('app.household_id', true), '')::uuid)
  WITH CHECK (household_id = nullif(current_setting('app.household_id', true), '')::uuid);
GRANT SELECT, INSERT ON md_records TO md_app;",
    },
];

/// A transaction body: borrows the open transaction and returns a boxed future (std only, no extra crate).
pub type TxFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, PgError>> + Send + 'a>>;

/// A household id as the 32 hex digits PostgreSQL reads as a `uuid`.
pub(crate) fn uuid_text(id: u128) -> String {
    format!("{id:032x}")
}

/// Applies the migrations not yet applied, in order, in one transaction under an advisory lock. Returns how many ran.
pub async fn migrate(pool: &Pool) -> Result<usize, PgError> {
    let mut client = pool.get().await?;
    let tx = client.transaction().await?;
    // Same key every caller uses, so two processes migrating at once queue instead of racing.
    tx.execute("SELECT pg_advisory_xact_lock(7001000)", &[]).await?;
    tx.batch_execute("CREATE TABLE IF NOT EXISTS md_schema_migrations (number integer PRIMARY KEY)").await?;
    let mut ran = 0;
    for m in MIGRATIONS {
        let number = i32::try_from(m.number).map_err(|_| PgError::Refused(format!("migration number {}", m.number)))?;
        let done = tx.query_opt("SELECT 1 FROM md_schema_migrations WHERE number = $1", &[&number]).await?;
        if done.is_none() {
            tx.batch_execute(m.sql).await?;
            tx.execute("INSERT INTO md_schema_migrations (number) VALUES ($1)", &[&number]).await?;
            ran += 1;
        }
    }
    tx.commit().await?;
    Ok(ran)
}

/// Opens a transaction scoped to one household: runs as the non-owner role and sets the household with
/// `set_config(.., true)`, the parameterised form of `SET LOCAL`, so it ends with the transaction.
pub(crate) async fn begin(client: &mut deadpool_postgres::Object, household: HouseholdId) -> Result<Transaction<'_>, PgError> {
    let tx = client.transaction().await?;
    tx.batch_execute(&format!("SET LOCAL ROLE {APP_ROLE}")).await?;
    tx.query_one("SELECT set_config($1, $2, true)", &[&HOUSEHOLD_SETTING, &uuid_text(household.as_u128())]).await?;
    Ok(tx)
}
