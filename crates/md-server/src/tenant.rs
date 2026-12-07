//! Owner unit: md-server-edge
//! Module `tenant` of md-server: the SQL text of ADR-004 D5. The tenant id is set per transaction from the authenticated
//! session and every tenant table carries ENABLE and FORCE row level security with USING and WITH CHECK on its own column.
//! Statements only: the connection and the transaction belong to `md-store-pg`.

use md_types::ids::HouseholdId;

/// Run first in every transaction, with [`tenant_value`] as `$1`. `true` makes it transaction-local, like `SET LOCAL`.
pub const SET_TENANT_SQL: &str = "SELECT set_config('app.household_id', $1, true)";

/// The household as the canonical hyphenated lowercase UUID text.
pub fn tenant_value(household: HouseholdId) -> String {
    let h = format!("{:032x}", household.as_u128());
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum TenantError {
    #[error("not a plain table name: {0:?}")]
    BadTable(String),
}

/// The three statements that make `table` a tenant table (it must have a `household_id uuid` column). An unset or empty
/// setting matches no row, so a missing tenant reads nothing and writes nothing.
pub fn rls_sql(table: &str) -> Result<[String; 3], TenantError> {
    let plain = !table.is_empty() && table.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if !plain {
        return Err(TenantError::BadTable(table.to_owned()));
    }
    let own = "household_id = NULLIF(current_setting('app.household_id', true), '')::uuid";
    Ok([
        format!("ALTER TABLE {table} ENABLE ROW LEVEL SECURITY"),
        format!("ALTER TABLE {table} FORCE ROW LEVEL SECURITY"),
        format!("CREATE POLICY tenant_isolation ON {table} USING ({own}) WITH CHECK ({own})"),
    ])
}
