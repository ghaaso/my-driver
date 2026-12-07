//! Owner unit: md-store-pg
//! Tests of the PostgreSQL adapter. They need a server: set `MD_PG_URL` and run `-- --include-ignored`.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use deadpool_postgres::{Pool, Transaction};
use md_store_pg::pool::{PgError, connect};
use md_store_pg::rls::{MIGRATIONS, TxFuture, migrate};
use md_store_pg::store::{Appended, PgStore};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};

/// A household id no other test (or earlier run) uses.
fn fresh_household() -> HouseholdId {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    HouseholdId::from_u128((nanos << 16) | u128::from(N.fetch_add(1, Ordering::Relaxed)) | (1 << 127))
}

async fn setup() -> (Pool, PgStore) {
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    let pool = connect(&url, 16).expect("pool");
    migrate(&pool).await.expect("migrate");
    (pool.clone(), PgStore::new(pool))
}

/// One decision: read the value, pause, write value + 1. The return type pins the closure's higher-ranked signature.
fn probe_work(who: usize, log: Arc<Mutex<Vec<(usize, bool)>>>, hh: String) -> impl for<'a, 'b> FnOnce(&'a Transaction<'b>) -> TxFuture<'a, ()> + Send + 'static {
    move |tx| {
        Box::pin(async move {
            log.lock().unwrap_or_else(PoisonError::into_inner).push((who, true));
            let v: i64 = tx.query_one("SELECT v FROM md_g16_probe WHERE household_id = $1::text::uuid", &[&hh]).await?.get(0);
            tokio::time::sleep(Duration::from_millis(15)).await;
            tx.execute("UPDATE md_g16_probe SET v = $2 WHERE household_id = $1::text::uuid", &[&hh, &(v + 1)]).await?;
            log.lock().unwrap_or_else(PoisonError::into_inner).push((who, false));
            Ok(())
        })
    }
}

/// Eight read-modify-write decisions on one household, each pausing between its read and its write;
/// returns the final value and the order in which decisions started and ended (`(who, true=start)`).
async fn race(store: &PgStore, pool: &Pool, household: HouseholdId, locked: bool) -> (i64, Vec<(usize, bool)>) {
    let db = pool.get().await.expect("conn");
    db.batch_execute(
        "CREATE TABLE IF NOT EXISTS md_g16_probe (household_id uuid PRIMARY KEY, v bigint NOT NULL); GRANT ALL ON md_g16_probe TO md_app;",
    )
    .await
    .ok(); // two tests may create it at once; the loser's error is harmless because the table then exists
    let hh = format!("{:032x}", household.as_u128());
    db.execute("INSERT INTO md_g16_probe VALUES ($1::text::uuid, 0)", &[&hh]).await.expect("seed");
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut tasks = Vec::new();
    for who in 0..8usize {
        let (store, log, hh) = (store.clone(), Arc::clone(&log), hh.clone());
        tasks.push(tokio::spawn(async move {
            let work = probe_work(who, log, hh);
            if locked { store.serialized(household, work).await } else { store.scoped(household, work).await }
        }));
    }
    for t in tasks {
        t.await.expect("task").expect("decision");
    }
    let v: i64 = db.query_one("SELECT v FROM md_g16_probe WHERE household_id = $1::text::uuid", &[&hh]).await.expect("read").get(0);
    let log = log.lock().unwrap_or_else(PoisonError::into_inner).clone();
    (v, log)
}

fn interleaved(log: &[(usize, bool)]) -> bool {
    log.chunks(2).any(|pair| pair.len() != 2 || pair[0].0 != pair[1].0 || !pair[0].1 || pair[1].1)
}

/// Two concurrent money decisions on one household are applied one after the other, never interleaved.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs MD_PG_URL"]
async fn g_16() {
    let (pool, store) = setup().await;
    let (v, log) = race(&store, &pool, fresh_household(), true).await;
    assert_eq!(v, 8, "no decision lost its update");
    assert!(!interleaved(&log), "decisions overlapped: {log:?}");
}

/// The check above can fail: with only the RLS scope (no writer lock) the same race loses updates and interleaves.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs MD_PG_URL"]
async fn g_16_without_the_writer_lock_interleaves() {
    let (pool, store) = setup().await;
    let (v, log) = race(&store, &pool, fresh_household(), false).await;
    assert!(v < 8 && interleaved(&log), "expected a lost update; got v={v}");
}

/// The writer lock is per household: a decision on another household is not held up.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs MD_PG_URL"]
async fn g_16_other_household_is_not_blocked() {
    let (_pool, store) = setup().await;
    let (a, b) = (fresh_household(), fresh_household());
    let (hold, release) = tokio::sync::oneshot::channel::<()>();
    let (held, is_held) = tokio::sync::oneshot::channel::<()>();
    let s2 = store.clone();
    let holder = tokio::spawn(async move {
        s2.serialized(a, move |_tx| {
            Box::pin(async move {
                let _ = held.send(());
                let _ = release.await;
                Ok(())
            })
        })
        .await
    });
    is_held.await.expect("holder took the lock");
    tokio::time::timeout(Duration::from_secs(5), store.serialized(b, |_tx| Box::pin(async { Ok(()) })))
        .await
        .expect("household b waited on household a")
        .expect("b ran");
    let _ = hold.send(());
    holder.await.expect("holder").expect("a ran");
}

/// RLS is ENABLE and FORCE on every adapter table, and a transaction with no household sees nothing.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn rls_enabled_forced_and_default_deny() {
    let (pool, store) = setup().await;
    let mut db = pool.get().await.expect("conn");
    for table in ["md_records"] {
        let row = db.query_one("SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = $1", &[&table]).await.expect("pg_class");
        assert!(row.get::<_, bool>(0) && row.get::<_, bool>(1), "{table}: enable and force");
    }
    let h = fresh_household();
    let id = RecordId::new(DeviceId::from_u128(9), Seq::FIRST);
    store.append(h, id, b"x").await.expect("append");
    // As the non-owner role with no household set: zero rows, no error.
    let tx = db.build_transaction().start().await.expect("tx");
    tx.batch_execute("SET LOCAL ROLE md_app").await.expect("role");
    let n: i64 = tx.query_one("SELECT count(*) FROM md_records", &[]).await.expect("count").get(0);
    assert_eq!(n, 0);
}

/// One household never sees or overwrites another's records, even for the same device id and sequence number.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn rls_isolates_households() {
    let (_pool, store) = setup().await;
    let (a, b) = (fresh_household(), fresh_household());
    let id = RecordId::new(DeviceId::from_u128(5), Seq::FIRST);
    assert_eq!(store.append(a, id, b"a-bytes").await.expect("a"), Appended::New);
    assert_eq!(store.get(b, id).await.expect("b get"), None);
    assert_eq!(store.last_seq(b, id.device()).await.expect("b last"), None);
    assert_eq!(store.append(b, id, b"b-bytes").await.expect("b"), Appended::New);
    assert_eq!(store.get(a, id).await.expect("a get"), Some(b"a-bytes".to_vec()));
}

/// The store behaves as the `Store` port contract says (mirrors `md_records::testkit::contract_store`, which needs a manifest line).
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn store_follows_the_port_contract() {
    let (_pool, store) = setup().await;
    let h = fresh_household();
    let dev = DeviceId::from_u128(1);
    let (id1, id2) = (RecordId::new(dev, Seq::FIRST), RecordId::new(dev, Seq::new(2)));
    assert_eq!(store.last_seq(h, dev).await.expect("last"), None);
    assert_eq!(store.get(h, id1).await.expect("get"), None);
    assert_eq!(store.append(h, id1, b"a").await.expect("a"), Appended::New);
    assert_eq!(store.append(h, id1, b"a").await.expect("a again"), Appended::Duplicate);
    assert!(matches!(store.append(h, id1, b"b").await, Err(PgError::Conflict(c)) if c == id1));
    assert_eq!(store.get(h, id1).await.expect("get"), Some(b"a".to_vec()));
    assert_eq!(store.append(h, id2, b"c").await.expect("c"), Appended::New);
    assert_eq!(store.last_seq(h, dev).await.expect("last"), Some(Seq::new(2)));
    assert_eq!(store.last_seq(h, DeviceId::from_u128(2)).await.expect("other"), None);
}

/// Migrating twice applies nothing the second time, and the numbers stay inside the area's range 1000..=1999.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn migrations_are_idempotent_and_in_range() {
    let (pool, _store) = setup().await;
    assert_eq!(migrate(&pool).await.expect("again"), 0);
    assert!(MIGRATIONS.windows(2).all(|w| w[1].number == w[0].number + 1));
    assert!(MIGRATIONS.iter().all(|m| (1000..=1999).contains(&m.number)));
}
