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

/// One tenant table: the columns, then ENABLE and FORCE row level security and the `household_isolation` policy of `md_records`.
macro_rules! tenant_table {
    ($table:literal, $columns:literal, $grants:literal) => {
        concat!(
            "CREATE TABLE ", $table, " (", $columns, ");
ALTER TABLE ", $table, " ENABLE ROW LEVEL SECURITY;
ALTER TABLE ", $table, " FORCE ROW LEVEL SECURITY;
CREATE POLICY household_isolation ON ", $table, "
  USING (household_id = nullif(current_setting('app.household_id', true), '')::uuid)
  WITH CHECK (household_id = nullif(current_setting('app.household_id', true), '')::uuid);
GRANT ", $grants, " ON ", $table, " TO md_app;"
        )
    };
}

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
    Migration {
        number: 1002,
        sql: tenant_table!(
            "md_acceptance",
            "household_id uuid NOT NULL, position bigint NOT NULL CHECK (position >= 1), device_id uuid NOT NULL, seq bigint NOT NULL,
  PRIMARY KEY (household_id, position), UNIQUE (household_id, device_id, seq)",
            "SELECT, INSERT"
        ),
    },
    Migration {
        number: 1003,
        sql: tenant_table!(
            "md_devices",
            "household_id uuid NOT NULL, device_id uuid NOT NULL, role text NOT NULL CHECK (role IN ('owner', 'delegate', 'driver')),
  public_key bytea NOT NULL, revoked boolean NOT NULL DEFAULT false, PRIMARY KEY (household_id, device_id)",
            "SELECT, INSERT, UPDATE"
        ),
    },
    Migration {
        number: 1004,
        sql: tenant_table!("md_cars", "household_id uuid NOT NULL, car_id uuid NOT NULL, PRIMARY KEY (household_id, car_id)", "SELECT, INSERT"),
    },
    Migration {
        number: 1005,
        sql: tenant_table!(
            "md_tokens",
            "household_id uuid NOT NULL, token_hash bytea NOT NULL CHECK (length(token_hash) = 32), device_id uuid NOT NULL,
  PRIMARY KEY (household_id, token_hash)",
            "SELECT, INSERT"
        ),
    },
    Migration {
        number: 1006,
        sql: tenant_table!(
            "md_upload_times",
            "household_id uuid NOT NULL, device_id uuid NOT NULL, last_upload_ms bigint NOT NULL, PRIMARY KEY (household_id, device_id)",
            "SELECT, INSERT, UPDATE"
        ),
    },
    Migration {
        number: 1007,
        sql: tenant_table!(
            "md_push_tokens",
            "household_id uuid NOT NULL, device_id uuid NOT NULL, channel text NOT NULL, token text NOT NULL, PRIMARY KEY (household_id, device_id)",
            "SELECT, INSERT, UPDATE, DELETE"
        ),
    },
    Migration {
        number: 1008,
        sql: tenant_table!(
            "md_notices",
            "household_id uuid NOT NULL, recipient uuid NOT NULL, seq bigint NOT NULL CHECK (seq >= 1), tier text NOT NULL, body text NOT NULL,
  PRIMARY KEY (household_id, recipient, seq)",
            "SELECT, INSERT"
        ),
    },
    Migration {
        number: 1009,
        sql: tenant_table!(
            "md_acks",
            "household_id uuid NOT NULL, device_id uuid NOT NULL, up_to bigint NOT NULL, PRIMARY KEY (household_id, device_id)",
            "SELECT, INSERT, UPDATE"
        ),
    },
    // 1010 to 1014: sign-in (md-x-server-signin). Single-use refresh tokens (hashes only), the one live invite per
    // household (hash of the code only), the owner's passkey, attestation evidence, and the device lookup.
    Migration {
        number: 1010,
        sql: tenant_table!(
            "md_refresh_tokens",
            "household_id uuid NOT NULL, token_hash bytea NOT NULL CHECK (length(token_hash) = 32), device_id uuid NOT NULL,
  expires_ms bigint NOT NULL, used boolean NOT NULL DEFAULT false, PRIMARY KEY (household_id, token_hash)",
            "SELECT, INSERT, UPDATE"
        ),
    },
    Migration {
        number: 1011,
        sql: tenant_table!(
            "md_invites",
            "household_id uuid NOT NULL PRIMARY KEY, code_hash bytea NOT NULL CHECK (length(code_hash) = 32), created_ms bigint NOT NULL,
  wrong_tries integer NOT NULL DEFAULT 0, used boolean NOT NULL DEFAULT false",
            "SELECT, INSERT, UPDATE"
        ),
    },
    Migration {
        number: 1012,
        sql: tenant_table!(
            "md_owner_passkeys",
            "household_id uuid NOT NULL, credential_id bytea NOT NULL, public_key bytea NOT NULL, PRIMARY KEY (household_id, credential_id)",
            "SELECT, INSERT"
        ),
    },
    Migration {
        number: 1013,
        sql: tenant_table!(
            "md_attestations",
            "household_id uuid NOT NULL, device_id uuid NOT NULL, outcome text NOT NULL, level text NOT NULL, detail text NOT NULL,
  at_ms bigint NOT NULL, PRIMARY KEY (household_id, device_id)",
            "SELECT, INSERT, UPDATE"
        ),
    },
    // A refresh names only the device: a transaction that set `app.device_id` (and no household) may read that device's
    // row, which tells it the household. Reads only; every other statement still needs the household.
    Migration {
        number: 1014,
        sql: "
CREATE POLICY device_lookup ON md_devices FOR SELECT
  USING (device_id = nullif(current_setting('app.device_id', true), '')::uuid);",
    },
];

/// The transaction setting the `device_lookup` policy reads.
pub const DEVICE_SETTING: &str = "app.device_id";

/// A transaction as the non-owner role with no household, only `app.device_id` set: it can read that device's row (and no
/// other row of any table) to learn the household.
pub(crate) async fn begin_device_lookup(client: &mut deadpool_postgres::Object, device: u128) -> Result<Transaction<'_>, PgError> {
    let tx = client.transaction().await?;
    tx.batch_execute(&format!("SET LOCAL ROLE {APP_ROLE}")).await?;
    tx.query_one("SELECT set_config($1, $2, true)", &[&DEVICE_SETTING, &uuid_text(device)]).await?;
    Ok(tx)
}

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
