//! Tests of `md-x-server-rls`: PRV-001 against a live PostgreSQL (`MD_PG_URL`; run with `-- --include-ignored`).

use md_server::tenant::{SET_TENANT_SQL, rls_sql, tenant_value};
use md_types::ids::HouseholdId;
use tokio_postgres::{NoTls, Transaction, error::SqlState};

const A: HouseholdId = HouseholdId::from_u128(0xa);
const B: HouseholdId = HouseholdId::from_u128(0xb);

/// Runs as the non-owner role with `household` set, the way an adapter transaction does.
async fn as_household(tx: &Transaction<'_>, household: HouseholdId) {
    tx.batch_execute("RESET ROLE; SET LOCAL ROLE x_rls_app")
        .await
        .expect("role");
    tx.query_one(SET_TENANT_SQL, &[&tenant_value(household)])
        .await
        .expect("set tenant");
}

async fn visible(tx: &Transaction<'_>) -> Vec<String> {
    let rows = tx
        .query("SELECT note FROM x_rls_probe ORDER BY note", &[])
        .await
        .expect("select");
    rows.iter().map(|r| r.get::<_, String>(0)).collect()
}

/// No read crosses households: a query with household A's credentials for household B's data fails.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn prv_001() {
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    let (mut client, conn) = tokio_postgres::connect(&url, NoTls).await.expect("connect");
    let driver = tokio::spawn(conn);

    // Everything below is one transaction that is rolled back: the scratch table and role never persist.
    let tx = client.transaction().await.expect("begin");
    tx.batch_execute(
        "CREATE ROLE x_rls_app NOLOGIN;
         CREATE TABLE x_rls_probe (household_id uuid NOT NULL, note text NOT NULL);
         GRANT SELECT, INSERT, UPDATE, DELETE ON x_rls_probe TO x_rls_app;
         GRANT x_rls_app TO CURRENT_USER",
    )
    .await
    .expect("scratch schema");
    for sql in rls_sql("x_rls_probe").expect("plain name") {
        tx.batch_execute(&sql).await.expect("rls");
    }
    // The scratch role must be bound by RLS, or this test proves nothing.
    let bypass: bool = tx
        .query_one(
            "SELECT rolbypassrls OR rolsuper FROM pg_roles WHERE rolname = 'x_rls_app'",
            &[],
        )
        .await
        .expect("role")
        .get(0);
    assert!(!bypass);

    for (h, note) in [(A, "a1"), (A, "a2"), (B, "b1")] {
        as_household(&tx, h).await;
        let n = tx
            .execute(
                "INSERT INTO x_rls_probe VALUES ($1::text::uuid, $2)",
                &[&tenant_value(h), &note],
            )
            .await
            .expect("own insert");
        assert_eq!(n, 1);
    }

    // Each session sees only its own rows.
    as_household(&tx, A).await;
    assert_eq!(visible(&tx).await, ["a1", "a2"]);
    as_household(&tx, B).await;
    assert_eq!(visible(&tx).await, ["b1"]);

    // A cross-household read finds nothing, even when it names the other household's id.
    let n = tx
        .query(
            "SELECT 1 FROM x_rls_probe WHERE household_id = $1::text::uuid",
            &[&tenant_value(A)],
        )
        .await
        .expect("read");
    assert!(n.is_empty());

    // A cross-household write is refused (WITH CHECK), and an update or delete of the other household's rows touches none.
    tx.batch_execute("SAVEPOINT w").await.expect("savepoint");
    let err = tx
        .execute(
            "INSERT INTO x_rls_probe VALUES ($1::text::uuid, 'evil')",
            &[&tenant_value(A)],
        )
        .await
        .expect_err("cross write");
    assert_eq!(err.code(), Some(&SqlState::INSUFFICIENT_PRIVILEGE));
    tx.batch_execute("ROLLBACK TO w")
        .await
        .expect("rollback to");
    assert_eq!(
        tx.execute(
            "UPDATE x_rls_probe SET note = 'evil' WHERE household_id = $1::text::uuid",
            &[&tenant_value(A)]
        )
        .await
        .expect("update"),
        0
    );
    assert_eq!(
        tx.execute(
            "DELETE FROM x_rls_probe WHERE household_id = $1::text::uuid",
            &[&tenant_value(A)]
        )
        .await
        .expect("delete"),
        0
    );
    // An update that would move B's own row into A is refused too.
    tx.batch_execute("SAVEPOINT m").await.expect("savepoint");
    let err = tx
        .execute(
            "UPDATE x_rls_probe SET household_id = $1::text::uuid",
            &[&tenant_value(A)],
        )
        .await
        .expect_err("move row");
    assert_eq!(err.code(), Some(&SqlState::INSUFFICIENT_PRIVILEGE));
    tx.batch_execute("ROLLBACK TO m")
        .await
        .expect("rollback to");

    // A's rows are untouched, and with no tenant set nothing is visible or writable.
    as_household(&tx, A).await;
    assert_eq!(visible(&tx).await, ["a1", "a2"]);
    tx.batch_execute("RESET ROLE; SET LOCAL ROLE x_rls_app")
        .await
        .expect("role");
    tx.query_one("SELECT set_config('app.household_id', '', true)", &[])
        .await
        .expect("clear");
    assert!(visible(&tx).await.is_empty());
    assert!(
        tx.execute(
            "INSERT INTO x_rls_probe VALUES ($1::text::uuid, 'x')",
            &[&tenant_value(A)]
        )
        .await
        .is_err()
    );

    tx.rollback().await.expect("rollback");
    drop(client);
    driver.await.expect("join").expect("connection");
}
