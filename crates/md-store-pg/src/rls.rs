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
    // row, which tells it the household. Reads only. Replaced by the function of 1015 (the policy is dropped there).
    Migration {
        number: 1014,
        sql: "
CREATE POLICY device_lookup ON md_devices FOR SELECT
  USING (device_id = nullif(current_setting('app.device_id', true), '')::uuid);",
    },
    // 1015 to 1017 (md-x-server-harden). The server's cross-household reads are SECURITY DEFINER functions of the table owner
    // with a fixed search_path; each returns one household id and the app role gets EXECUTE only. The owner's own policies
    // (they name the migrating role, never `md_app`) let the functions read past FORCE; a superuser owner bypasses them anyway.
    // 1015: the read-only `device_lookup` policy of 1014 is gone; a device's household comes from `md_device_household`.
    Migration {
        number: 1015,
        sql: "
DROP POLICY IF EXISTS device_lookup ON md_devices;
DO $$ BEGIN
  EXECUTE format('CREATE POLICY owner_read ON md_devices FOR SELECT TO %I USING (true)', current_user);
END $$;
CREATE FUNCTION md_device_household(p_device uuid) RETURNS uuid
  LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp
  AS $f$ SELECT household_id FROM public.md_devices WHERE device_id = p_device AND NOT revoked LIMIT 1 $f$;
REVOKE ALL ON FUNCTION md_device_household(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION md_device_household(uuid) TO md_app;",
    },
    // 1016: a device id belongs to one household, enforced by the database.
    Migration { number: 1016, sql: "CREATE UNIQUE INDEX md_devices_device_id_key ON md_devices (device_id);" },
    // 1017: access tokens carry their expiry (NULL = an operator-provisioned token that never expires); the household of a
    // token is found from its hash (`md_token_household`); expired tokens and used or expired refresh tokens are deleted by
    // `md_purge_expired_tokens`, so the app role needs no DELETE grant and no cross-household access.
    Migration {
        number: 1017,
        sql: "
ALTER TABLE md_tokens ADD COLUMN expires_ms bigint;
CREATE INDEX md_tokens_hash ON md_tokens (token_hash);
DO $$ BEGIN
  EXECUTE format('CREATE POLICY owner_read ON md_tokens FOR SELECT TO %I USING (true)', current_user);
  EXECUTE format('CREATE POLICY owner_purge ON md_tokens FOR DELETE TO %I USING (true)', current_user);
  EXECUTE format('CREATE POLICY owner_purge ON md_refresh_tokens FOR DELETE TO %I USING (true)', current_user);
  EXECUTE format('CREATE POLICY owner_read ON md_refresh_tokens FOR SELECT TO %I USING (true)', current_user);
END $$;
CREATE FUNCTION md_token_household(p_hash bytea, p_now bigint) RETURNS uuid
  LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp
  AS $f$ SELECT t.household_id FROM public.md_tokens t
         JOIN public.md_devices d ON d.household_id = t.household_id AND d.device_id = t.device_id
         WHERE t.token_hash = p_hash AND NOT d.revoked AND (t.expires_ms IS NULL OR t.expires_ms > p_now) LIMIT 1 $f$;
CREATE FUNCTION md_purge_expired_tokens(p_now bigint, OUT access_deleted bigint, OUT refresh_deleted bigint)
  LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp
  AS $f$ BEGIN
    DELETE FROM public.md_tokens WHERE expires_ms IS NOT NULL AND expires_ms <= p_now;
    GET DIAGNOSTICS access_deleted = ROW_COUNT;
    DELETE FROM public.md_refresh_tokens WHERE used OR expires_ms <= p_now;
    GET DIAGNOSTICS refresh_deleted = ROW_COUNT;
  END $f$;
REVOKE ALL ON FUNCTION md_token_household(bytea, bigint), md_purge_expired_tokens(bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION md_token_household(bytea, bigint), md_purge_expired_tokens(bigint) TO md_app;",
    },
    // 1018 (md-x-int-srv-invite): typed-code pairing. A typed 8-digit code names no household, so the invite also stores a keyed
    // hash of its bare code (`lookup_hash`, keyed by the server, never the code); `md_invite_household` finds the household of
    // the live invite with that hash across households (the pattern of 1015 and 1017; it returns the household id and nothing
    // else), and the partial unique index makes the hash unique among invites not yet used, so two live invites never share a code.
    // `md_invite_code_taken` tells the household making an invite that another household already holds that hash.
    Migration {
        number: 1018,
        sql: "
ALTER TABLE md_invites ADD COLUMN lookup_hash bytea CHECK (lookup_hash IS NULL OR length(lookup_hash) = 32);
CREATE UNIQUE INDEX md_invites_live_lookup ON md_invites (lookup_hash) WHERE NOT used AND lookup_hash IS NOT NULL;
DO $$ BEGIN
  EXECUTE format('CREATE POLICY owner_read ON md_invites FOR SELECT TO %I USING (true)', current_user);
END $$;
CREATE FUNCTION md_invite_household(p_lookup bytea, p_now bigint, p_ttl_ms bigint) RETURNS uuid
  LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp
  AS $f$ SELECT household_id FROM public.md_invites
         WHERE lookup_hash = p_lookup AND NOT used AND created_ms + p_ttl_ms >= p_now LIMIT 1 $f$;
CREATE FUNCTION md_invite_code_taken(p_lookup bytea, p_household uuid) RETURNS boolean
  LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp
  AS $f$ SELECT EXISTS (SELECT 1 FROM public.md_invites
                        WHERE lookup_hash = p_lookup AND NOT used AND household_id <> p_household) $f$;
REVOKE ALL ON FUNCTION md_invite_household(bytea, bigint, bigint), md_invite_code_taken(bytea, uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION md_invite_household(bytea, bigint, bigint), md_invite_code_taken(bytea, uuid) TO md_app;",
    },
];

/// A transaction as the non-owner role with no household set: it sees no tenant row, and reaches across households only
/// through the SECURITY DEFINER functions of migrations 1015 and 1017.
pub(crate) async fn begin_unscoped(client: &mut deadpool_postgres::Object) -> Result<Transaction<'_>, PgError> {
    let tx = client.transaction().await?;
    tx.batch_execute(&format!("SET LOCAL ROLE {APP_ROLE}")).await?;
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
