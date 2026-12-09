//! Tests of `md-x-ops-scripts`: the backup, restore and rebuild scripts under `ops/` (ADR-004 SRV-07, SRV-08, SRV-09, SRV-32).
//! The PostgreSQL tests (`MD_PG_URL`, run with `-- --include-ignored`) work only in throwaway databases of the D2 container
//! `md-driver-pg`, created and dropped here; they use the local `pg_dump`/`psql`/`pg_restore` when these are at least as new as the server.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, SystemTime},
};

const LIBPQ_BIN: &str = "/opt/homebrew/opt/libpq/bin";

/// Held by every test that counts the `md_drill_*` databases of the shared cluster around a run of `weekly-drill.sh`: the drill creates
/// and drops one, so two such tests running in parallel would see each other's database in the count (md-x-int-w4-tests).
pub(crate) fn drill_lock() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn ops(script: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ops").join(script)
}

/// Runs `sh <script>` with only PATH plus the given variables.
pub(crate) fn run(script: &str, vars: &[(&str, &str)]) -> Output {
    let mut c = Command::new("sh");
    c.arg(ops(script)).env_clear().env("PATH", std::env::var("PATH").unwrap_or_default());
    for (k, v) in vars {
        c.env(k, v);
    }
    c.output().expect("start sh")
}

pub(crate) fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// A local tool at least as new as the server (`pg_dump` 18 may dump a 17 server; the reverse fails).
fn tool(name: &str, server_major: u32) -> String {
    for cand in [name.to_string(), format!("{LIBPQ_BIN}/{name}")] {
        if let Ok(o) = Command::new(&cand).arg("--version").output() {
            let major: u32 = text(&o.stdout).split_whitespace().last().and_then(|v| v.split('.').next()).and_then(|m| m.parse().ok()).unwrap_or(0);
            if o.status.success() && major >= server_major {
                return cand;
            }
        }
    }
    panic!("no local {name} of version {server_major} or newer; set the tool path variable and, if needed, use docker exec md-driver-pg")
}

pub(crate) struct Pg {
    pub(crate) admin: String,
    base: String,
    pub(crate) tools: Vec<(&'static str, String)>,
    pub(crate) made: Vec<String>,
    /// libpq password file (mode 0600) holding the password of `MD_PG_URL`; no URL and no command line carries it (md-x-server-metrics).
    pub(crate) passfile: String,
    _pass_dir: Dir,
}

impl Pg {
    pub(crate) fn new() -> Self {
        let full = std::env::var("MD_PG_URL").expect("MD_PG_URL");
        assert!(!full.contains('?'), "MD_PG_URL must have no query string");
        // postgres://user:password@host:port/db -> the URL without the password, and a password file for libpq.
        let (scheme, rest) = full.split_once("://").expect("url scheme");
        let (auth, tail) = rest.split_once('@').expect("url with user and password");
        let (user, password) = auth.split_once(':').expect("url with a password");
        let (hostport, _db) = tail.split_once('/').expect("url with database");
        let (host, port) = hostport.rsplit_once(':').unwrap_or((hostport, "5432"));
        let admin = format!("{scheme}://{user}@{tail}");
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let pass_dir = Dir::new(&format!("pgpass{}", N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let file = pass_dir.0.join("pgpass");
        fs::write(&file, format!("{host}:{port}:*:{user}:{password}\n")).expect("write passfile");
        fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o600)).expect("chmod passfile");
        let passfile = file.to_str().expect("utf-8 path").to_string();
        let base = admin.rsplit_once('/').expect("url with database").0.to_string();
        let psql = tool("psql", 0);
        let out = Command::new(&psql).env("PGPASSFILE", &passfile).args(["-X", "-At", "-c", "SHOW server_version_num", &admin]).output().expect("psql");
        let major = text(&out.stdout).trim().parse::<u32>().expect("server version") / 10000;
        let tools = vec![("MD_PSQL", psql), ("MD_PG_DUMP", tool("pg_dump", major)), ("MD_PG_RESTORE", tool("pg_restore", major))];
        Pg { admin, base, tools, made: Vec::new(), passfile, _pass_dir: pass_dir }
    }
    pub(crate) fn tool(&self, k: &str) -> &str {
        &self.tools.iter().find(|(n, _)| *n == k).expect("tool").1
    }
    pub(crate) fn sql(&self, db_url: &str, sql: &str) -> String {
        let o = Command::new(self.tool("MD_PSQL")).env("PGPASSFILE", &self.passfile).args(["-X", "-At", "-v", "ON_ERROR_STOP=1", "-c", sql, db_url]).output().expect("psql");
        assert!(o.status.success(), "psql failed: {}", text(&o.stderr).lines().next().unwrap_or(""));
        text(&o.stdout).trim().to_string()
    }
    pub(crate) fn url(&self, db: &str) -> String {
        format!("{}/{db}", self.base)
    }
    /// A new throwaway database, dropped when `self` is dropped.
    pub(crate) fn create(&mut self, tag: &str) -> String {
        let nanos = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
        let db = format!("md_ops_{tag}_{}_{nanos}", std::process::id());
        self.sql(&self.admin, &format!("CREATE DATABASE {db}"));
        self.made.push(db.clone());
        db
    }
    pub(crate) fn vars<'a>(&'a self, extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
        let mut v: Vec<(&str, &str)> = self.tools.iter().map(|(k, p)| (*k, p.as_str())).collect();
        v.push(("PGPASSFILE", self.passfile.as_str()));
        v.extend_from_slice(extra);
        v
    }
    pub(crate) fn counts(&self, db: &str) -> String {
        let url = self.url(db);
        ["ops_a", "ops_b"].iter().map(|t| format!("{t}={}", self.sql(&url, &format!("SELECT count(*) FROM {t}")))).collect::<Vec<_>>().join(",")
    }
    fn drill_dbs(&self) -> String {
        self.sql(&self.admin, "SELECT count(*) FROM pg_database WHERE datname LIKE 'md\\_drill\\_%'")
    }
}

impl Drop for Pg {
    fn drop(&mut self) {
        for db in &self.made {
            let _ = Command::new(self.tool("MD_PSQL")).env("PGPASSFILE", &self.passfile).args(["-X", "-c", &format!("DROP DATABASE IF EXISTS {db} WITH (FORCE)"), &self.admin]).output();
        }
    }
}

pub(crate) struct Dir(pub(crate) PathBuf);
impl Dir {
    pub(crate) fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("md-ops-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).expect("temp dir");
        Dir(p)
    }
    pub(crate) fn s(&self) -> &str {
        self.0.to_str().expect("utf-8 path")
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A source database with two tables, one under forced row-level security, and some rows.
pub(crate) fn seed(pg: &mut Pg, tag: &str) -> (String, String) {
    let db = pg.create(tag);
    let url = pg.url(&db);
    pg.sql(
        &url,
        "CREATE TABLE ops_a (id int PRIMARY KEY, v text); INSERT INTO ops_a SELECT g, 'row ' || g FROM generate_series(1, 37) g;
         CREATE TABLE ops_b (id int PRIMARY KEY, note text); INSERT INTO ops_b SELECT g, repeat('x', 50) FROM generate_series(1, 5) g;
         ALTER TABLE ops_b ENABLE ROW LEVEL SECURITY; ALTER TABLE ops_b FORCE ROW LEVEL SECURITY;
         CREATE POLICY ops_b_all ON ops_b USING (id > 0)",
    );
    (db, url)
}

pub(crate) fn dump(pg: &Pg, url: &str, dir: &Dir) -> PathBuf {
    let o = run("backup/nightly-dump.sh", &pg.vars(&[("MD_DUMP_URL", url), ("MD_BACKUP_DIR", dir.s())]));
    assert!(o.status.success(), "dump failed: {}", text(&o.stderr));
    PathBuf::from(text(&o.stdout).trim())
}

/// ops_scripts_inv_001: a nightly dump restored into a throwaway database in md-driver-pg gives the same row count for every table.
#[test]
#[ignore = "needs MD_PG_URL (the D2 container md-driver-pg)"]
fn ops_scripts_inv_001() {
    let mut pg = Pg::new();
    let (src, url) = seed(&mut pg, "src");
    let dir = Dir::new("inv001");
    let file = dump(&pg, &url, &dir);
    assert!(file.is_file() && fs::metadata(&file).expect("dump").len() > 0);
    let target = format!("{src}_restored");
    pg.made.push(target.clone()); // dropped with the others, even when the restore fails
    let o = run("restore/restore.sh", &pg.vars(&[("MD_RESTORE_ADMIN_URL", &pg.admin), ("MD_RESTORE_DB", &target), ("MD_DUMP_FILE", file.to_str().expect("path"))]));
    assert!(o.status.success(), "restore failed: {}", text(&o.stderr));
    assert_eq!(pg.counts(&target), "ops_a=37,ops_b=5");
    assert_eq!(pg.counts(&src), pg.counts(&target));
    // an existing database is never overwritten
    let again = run("restore/restore.sh", &pg.vars(&[("MD_RESTORE_ADMIN_URL", &pg.admin), ("MD_RESTORE_DB", &target), ("MD_DUMP_FILE", file.to_str().expect("path"))]));
    assert!(!again.status.success());
}

/// ops_scripts_inv_002: the drill touches the heartbeat on success and leaves it untouched when the dump is broken.
#[test]
#[ignore = "needs MD_PG_URL (the D2 container md-driver-pg)"]
fn ops_scripts_inv_002() {
    let mut pg = Pg::new();
    let (_src, url) = seed(&mut pg, "drill");
    let _drills = drill_lock();
    let before = pg.drill_dbs();
    let good = Dir::new("inv002-good");
    let file = dump(&pg, &url, &good);
    let hb_dir = Dir::new("inv002-hb");
    let hb = hb_dir.0.join("heartbeat");
    let hb_s = hb.to_str().expect("path");
    let drill = |dir: &Dir, hb: &str| run("restore/weekly-drill.sh", &pg.vars(&[("MD_BACKUP_DIR", dir.s()), ("MD_RESTORE_ADMIN_URL", &pg.admin), ("MD_HEARTBEAT_FILE", hb)]));

    let o = drill(&good, hb_s);
    assert!(o.status.success(), "drill failed: {}", text(&o.stderr));
    assert!(hb.is_file(), "heartbeat must exist after a good drill");

    // broken dump: the file is cut in half; the heartbeat keeps its old time
    let bad = Dir::new("inv002-bad");
    let bytes = fs::read(&file).expect("dump");
    let name = file.file_name().expect("name");
    fs::write(bad.0.join(name), &bytes[..bytes.len() / 2]).expect("write");
    fs::copy(format!("{}.counts", file.display()), bad.0.join(format!("{}.counts", name.to_str().expect("name")))).expect("counts");
    let old = SystemTime::UNIX_EPOCH + Duration::from_secs(946_684_800);
    fs::File::options().write(true).open(&hb).expect("open").set_modified(old).expect("set mtime");
    let o = drill(&bad, hb_s);
    assert!(!o.status.success(), "a broken dump must fail the drill");
    assert_eq!(fs::metadata(&hb).expect("hb").modified().expect("mtime"), old);

    // a sidecar that disagrees also fails, and with no heartbeat file it stays absent
    let tampered = Dir::new("inv002-tamper");
    fs::copy(&file, tampered.0.join(name)).expect("copy");
    fs::write(tampered.0.join(format!("{}.counts", name.to_str().expect("name"))), "public.ops_a|1\npublic.ops_b|5\n").expect("write");
    let hb2 = hb_dir.0.join("heartbeat2");
    assert!(!drill(&tampered, hb2.to_str().expect("path")).status.success());
    assert!(!hb2.exists());
    assert_eq!(pg.drill_dbs(), before, "the drill must drop its throwaway database");
}

/// Each script with its required variables.
const REQUIRED: &[(&str, &[&str])] = &[
    ("backup/nightly-dump.sh", &["MD_DUMP_URL", "MD_BACKUP_DIR"]),
    ("backup/base-backup.sh", &["MD_BASEBACKUP_URL", "MD_BACKUP_DIR"]),
    ("backup/prune.sh", &["MD_BACKUP_DIR"]),
    ("backup/archive-files.sh", &["MD_ARCHIVE_DIR", "MD_MEDIA_DIR", "MD_BACKUP_DIR", "MD_STORAGE_TARGET"]),
    ("restore/restore.sh", &["MD_RESTORE_ADMIN_URL", "MD_RESTORE_DB", "MD_DUMP_FILE"]),
    ("restore/weekly-drill.sh", &["MD_BACKUP_DIR", "MD_RESTORE_ADMIN_URL", "MD_HEARTBEAT_FILE"]),
    (
        "host/rebuild.sh",
        &["MD_HOST_ADMIN_URL", "MD_DB_NAME", "MD_OWNER_ROLE", "MD_OWNER_PASSWORD_FILE", "MD_SERVER_BINARY", "MD_ENV_FILE", "MD_STORAGE_TARGET"],
    ),
];

/// What a literal secret or host looks like in a script line; `None` when the line is clean.
fn leak(line: &str) -> Option<&'static str> {
    let low = line.to_ascii_lowercase();
    if low.contains("password=") || low.contains("passwd=") {
        return Some("password");
    }
    if low.contains("private key") || low.contains("secret_key") {
        return Some("key");
    }
    if line.split_whitespace().any(|w| w.find("://").is_some_and(|i| w[i + 3..].contains('@'))) {
        return Some("url with credentials");
    }
    for tok in line.split(|c: char| !(c.is_ascii_digit() || c == '.')) {
        let p: Vec<&str> = tok.split('.').collect();
        if p.len() == 4 && p.iter().all(|x| x.parse::<u8>().is_ok()) && tok != "127.0.0.1" && tok != "0.0.0.0" {
            return Some("ip address");
        }
    }
    // user@host.tld
    for (i, _) in line.match_indices('@') {
        let host: String = line[i + 1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-').collect();
        if i > 0 && line[..i].ends_with(|c: char| c.is_ascii_alphanumeric()) && host.contains('.') && !host.ends_with('.') {
            return Some("host name");
        }
    }
    None
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("read_dir") {
        let p = e.expect("entry").path();
        if p.is_dir() { files(&p, out) } else { out.push(p) }
    }
}

/// ops_scripts_inv_003: each script exits non-zero naming the missing variable when a required one is unset, and no file under ops/ contains a literal password, key or host name.
#[test]
fn ops_scripts_inv_003() {
    for (script, vars) in REQUIRED {
        for missing in *vars {
            let set: Vec<(&str, &str)> = vars.iter().filter(|v| *v != missing).map(|v| (*v, "x")).collect();
            let o = run(script, &set);
            let err = text(&o.stderr);
            assert_eq!(o.status.code(), Some(64), "{script} without {missing}: {err}");
            assert!(err.contains(missing) && err.contains("not set"), "{script} must name {missing}: {err}");
        }
    }
    // the scanner itself catches planted leaks (shown failing once)
    for bad in ["PGPASSWORD=hunter2 psql", "postgres://u:pw@db1/x", "rsync a 10.1.2.3:/b", "rsync a backup@store.example.com:/b", "-----BEGIN PRIVATE KEY-----"] {
        assert!(leak(bad).is_some(), "scanner missed: {bad}");
    }
    assert!(leak("MD_STORAGE_TARGET=@MD_STORAGE_TARGET@/wal # user@host:/path 127.0.0.1").is_none());
    let mut all = Vec::new();
    files(&ops(""), &mut all);
    // only a guard that the walker found the tree (a fixed count goes stale as files are added); every file found is scanned below
    assert!(all.len() >= 12, "the walk found only {} files under ops/, expected at least 12", all.len());
    for f in all {
        for (n, line) in fs::read_to_string(&f).expect("utf-8 file").lines().enumerate() {
            assert!(leak(line).is_none(), "{}:{}: literal {}", f.display(), n + 1, leak(line).unwrap_or(""));
        }
    }
}

