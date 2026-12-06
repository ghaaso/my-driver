// Tests of tools/landing-check.mjs (NEW CODE, 2026-12-05). Run: node --test tools/landing-check.test.mjs [path of the script to test]
// This project has no Rust code yet, so the check cannot run for real. The tests put a fake `cargo` (a node script, named by
// LANDING_CHECK_CARGO) in its place: it records its arguments and the target folder and exits with the code the case sets.
// Core cases: a failing command makes the check fail and a passing one makes it pass; clippy runs first and a failing clippy
// stops the check (the tests never run); the flags are -D warnings, --offline and --locked; the target folder is outside OneDrive.
// Nothing outside a temporary folder is written.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync, execFileSync } from 'node:child_process';
import { mkdtempSync, realpathSync, mkdirSync, writeFileSync, readFileSync, rmSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const SCRIPT = resolve(here, process.argv[2] && !process.argv[2].startsWith('-') ? process.argv[2] : 'landing-check.mjs');
const lib = await import(pathToFileURL(SCRIPT).href);
const made = [];
after(() => { for (const d of made) rmSync(d, { recursive: true, force: true }); });

// ---- the pure parts -------------------------------------------------------------------------------------------------
test('packageName reads [package] name and nothing from a workspace-only manifest', () => {
  assert.equal(lib.packageName('[package]\nname = "driver-core"\nversion = "0.1.0"\n'), 'driver-core');
  assert.equal(lib.packageName('[workspace]\nmembers = ["crates/*"]\n'), null);
  assert.equal(lib.packageName('[workspace]\nmembers = ["a"]\n[workspace.package]\nname = "no"\n'), null);
  assert.equal(lib.packageName('[package]\nversion = "1"\nname = "late"\n'), 'late');
});

const tree = (cargo) => ({ exists: (r) => r in cargo, read: (r) => cargo[r] });
const T = tree({
  'crates/a/Cargo.toml': '[package]\nname = "a"\n', 'crates/b/Cargo.toml': '[package]\nname = "b"\n',
  'crates/a/inner/Cargo.toml': '[package]\nname = "a-inner"\n', 'Cargo.toml': '[workspace]\nmembers = ["crates/*"]\n',
  'app/crates/c/Cargo.toml': '[package]\nname = "c"\n', 'app/Cargo.toml': '[workspace]\n', 'crates/w/Cargo.toml': '[workspace]\n',
});
test('touchedPackages: the nearest crate of each changed file', () => {
  assert.deepEqual(lib.touchedPackages(['crates/a/src/lib.rs'], '', T.exists, T.read), { all: false, packages: ['a'], why: 'crates touched by the merge' });
  assert.deepEqual(lib.touchedPackages(['crates/a/src/lib.rs', 'crates/b/tests/t.rs', 'docs/x.md'], '', T.exists, T.read).packages, ['a', 'b']);
  assert.deepEqual(lib.touchedPackages(['crates/a/inner/src/x.rs'], '', T.exists, T.read).packages, ['a-inner']);
  assert.deepEqual(lib.touchedPackages(['crates\\a\\src\\lib.rs'], '', T.exists, T.read).packages, ['a'], 'backslashes');
});
test('touchedPackages: workspace-level files, a manifest with no package, and non-Rust changes', () => {
  for (const f of ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'rust-toolchain', '.cargo/config.toml', 'clippy.toml']) {
    assert.equal(lib.touchedPackages([f, 'crates/a/src/lib.rs'], '', T.exists, T.read).all, true, f);
  }
  assert.equal(lib.touchedPackages(['crates/w/src/x.rs'], '', T.exists, T.read).all, true, 'a nearest manifest with no [package]');
  assert.deepEqual(lib.touchedPackages(['docs/a.md', 'README.md'], '', T.exists, T.read), { all: false, packages: [], why: 'no Rust crate touched' });
  assert.deepEqual(lib.touchedPackages(['.harness/x.json'], '', T.exists, T.read).packages, []);
});
test('touchedPackages: a root crate (root Cargo.toml with [package]) is checked when its own files change; an unreadable root means all', () => {
  const R = tree({ 'Cargo.toml': '[package]\nname = "rootcrate"\n[workspace]\nmembers = ["crates/*"]\n', 'crates/a/Cargo.toml': '[package]\nname = "a"\n' });
  assert.deepEqual(lib.touchedPackages(['src/lib.rs'], '', R.exists, R.read).packages, ['rootcrate']);
  assert.deepEqual(lib.touchedPackages(['src/lib.rs', 'crates/a/src/x.rs'], '', R.exists, R.read).packages, ['a', 'rootcrate']);
  assert.deepEqual(lib.touchedPackages(['crates/a/src/x.rs'], '', R.exists, R.read).packages, ['a']);
  const U = { exists: (r) => r === 'Cargo.toml', read: () => { throw new Error('unreadable'); } };
  assert.equal(lib.touchedPackages(['src/lib.rs'], '', U.exists, U.read).all, true);
  assert.equal(lib.touchedPackages(['src/lib.rs'], '', T.exists, T.read).packages.length, 0, 'a workspace-only root owns no file');
});
test('whole program: a merge that changes a root crate runs clippy and test on it', () => {
  const fx = repo({ touch: ['src/lib.rs'] });
  writeFileSync(join(fx.r, 'Cargo.toml'), '[package]\nname = "rootcrate"\n[workspace]\nmembers = ["crates/*"]\n');
  g(fx.r, 'add', '-A'); g(fx.r, 'commit', '-q', '-m', 'root is a crate now');
  g(fx.r, 'checkout', '-q', '-b', 'u/z'); mkdirSync(join(fx.r, 'src'), { recursive: true }); writeFileSync(join(fx.r, 'src', 'lib.rs'), '// z\n');
  g(fx.r, 'add', '-A'); g(fx.r, 'commit', '-q', '-m', 'z'); g(fx.r, 'checkout', '-q', 'main'); g(fx.r, 'merge', '--no-ff', '-q', '-m', 'Land u/z', 'u/z');
  const r = check(fx);
  assert.equal(r.code, 0, r.out); assert.deepEqual(r.calls.map((c) => c.args.slice(0, 3)), [['clippy', '-p', 'rootcrate'], ['test', '-p', 'rootcrate']]);
});
test('touchedPackages: a workspace folder below the top counts only its own files', () => {
  assert.deepEqual(lib.touchedPackages(['app/crates/c/src/lib.rs', 'crates/a/src/lib.rs'], 'app', T.exists, T.read).packages, ['c']);
  assert.equal(lib.touchedPackages(['app/Cargo.lock'], 'app', T.exists, T.read).all, true);
  assert.equal(lib.touchedPackages(['Cargo.lock'], 'app', T.exists, T.read).all, false, 'the top lock file is not this workspace');
});
test('buildSteps: clippy first with -D warnings, then test; both offline and locked; nothing for an empty plan', () => {
  const s = lib.buildSteps({ all: false, packages: ['a', 'b'] });
  assert.deepEqual(s.map((x) => x.label), ['clippy', 'test']);
  assert.deepEqual(s[0].args, ['clippy', '-p', 'a', '-p', 'b', '--all-targets', '--offline', '--locked', '--', '-D', 'warnings']);
  assert.deepEqual(s[1].args, ['test', '-p', 'a', '-p', 'b', '--offline', '--locked']);
  assert.deepEqual(lib.buildSteps({ all: true, packages: [] })[0].args.slice(0, 2), ['clippy', '--workspace']);
  assert.deepEqual(lib.buildSteps({ all: false, packages: [] }), []);
});
test('runSteps: a failing command fails, a passing one passes, and a failure stops the later steps', () => {
  const steps = [{ label: 'clippy', args: ['clippy'] }, { label: 'test', args: ['test'] }];
  const seen = [];
  const run = (codes) => (s) => { seen.push(s.label); return { status: codes[s.label], out: 'boom\n'.repeat(50) }; };
  assert.equal(lib.runSteps(steps, run({ clippy: 0, test: 0 })).ok, true);
  seen.length = 0;
  const f = lib.runSteps(steps, run({ clippy: 101, test: 0 }));
  assert.equal(f.ok, false); assert.deepEqual(seen, ['clippy'], 'the tests do not run after a failing clippy');
  seen.length = 0;
  assert.equal(lib.runSteps(steps, run({ clippy: 0, test: 101 })).ok, false); assert.deepEqual(seen, ['clippy', 'test']);
  assert.equal(lib.runSteps(steps, run({ clippy: 0, test: 1 }), () => {}).results.length, 2);
  const lines = []; lib.runSteps(steps, run({ clippy: 1, test: 0 }), (l) => lines.push(l));
  assert.ok(lines.some((l) => l.includes('-> 1')) && lines.some((l) => l.split('\n').length <= 40), 'the failing step is named and its output cut to 40 lines');
});

// ---- the whole program, with a fake cargo -----------------------------------------------------------------------------
const FAKE = `import { appendFileSync } from 'node:fs';
const [a0, ...rest] = process.argv.slice(2);
appendFileSync(process.env.FAKE_CARGO_LOG, JSON.stringify({ args: process.argv.slice(2), target: process.env.CARGO_TARGET_DIR, offline: process.env.CARGO_NET_OFFLINE, cwd: process.cwd() }) + '\\n');
const code = a0 === 'clippy' ? process.env.FAKE_CLIPPY_EXIT : a0 === 'test' ? process.env.FAKE_TEST_EXIT : '0';
console.log('fake cargo ' + a0 + ' exits ' + (code || 0));
process.exit(Number(code || 0));
`;
const g = (cwd, ...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', '-c', 'commit.gpgsign=false', ...a], { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
// A repository with a workspace (crates/a, crates/b) on main and a unit branch merged with --no-ff, as kit-unit leaves it.
function repo({ touch = ['crates/a/src/lib.rs'], workspace = true } = {}) {
  const d = realpathSync(mkdtempSync(join(tmpdir(), 'landing-check-'))) /* real path: macOS tmpdir is a symlink */; made.push(d);
  const r = join(d, 'copy'); mkdirSync(r);
  g(r, 'init', '-q', '-b', 'main');
  const put = (rel, text) => { mkdirSync(dirname(join(r, rel)), { recursive: true }); writeFileSync(join(r, rel), text); };
  if (workspace) {
    put('Cargo.toml', '[workspace]\nmembers = ["crates/*"]\n');
    put('crates/a/Cargo.toml', '[package]\nname = "a"\n'); put('crates/a/src/lib.rs', '// a\n');
    put('crates/b/Cargo.toml', '[package]\nname = "b"\n'); put('crates/b/src/lib.rs', '// b\n');
  }
  put('docs/n.md', 'n\n');
  g(r, 'add', '-A'); g(r, 'commit', '-q', '-m', 'base');
  g(r, 'checkout', '-q', '-b', 'u/x');
  for (const f of touch) put(f, `// changed ${f}\n`);
  g(r, 'add', '-A'); g(r, 'commit', '-q', '-m', 'unit x');
  g(r, 'checkout', '-q', 'main'); put('docs/main-only.md', 'm\n'); g(r, 'add', '-A'); g(r, 'commit', '-q', '-m', 'main moves');
  g(r, 'merge', '--no-ff', '-q', '-m', 'Land u/x', 'u/x');
  const fake = join(d, 'fake-cargo.mjs'); writeFileSync(fake, FAKE);
  return { d, r, fake, log: join(d, 'cargo.log') };
}
function check(fx, { env = {}, args = [], cwd = fx.r } = {}) {
  const p = spawnSync(process.execPath, [SCRIPT, ...args], { cwd, encoding: 'utf8', timeout: 60000,
    env: { ...process.env, LANDING_TARGET: join(fx.d, 'target'), LANDING_CHECK_CARGO: JSON.stringify([process.execPath, fx.fake]), FAKE_CARGO_LOG: fx.log, FAKE_CLIPPY_EXIT: '', FAKE_TEST_EXIT: '', ...env } });
  const calls = existsSync(fx.log) ? readFileSync(fx.log, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)) : [];
  return { code: p.status, out: p.stdout + p.stderr, calls };
}

test('whole program: passing commands pass; clippy then test, only the touched crate, the flags and the target folder as ruled', () => {
  const fx = repo(); const r = check(fx);
  assert.equal(r.code, 0, r.out); assert.match(r.out, /# landing check: pass/);
  assert.equal(r.calls.length, 2);
  assert.deepEqual(r.calls[0].args, ['clippy', '-p', 'a', '--all-targets', '--offline', '--locked', '--', '-D', 'warnings']);
  assert.deepEqual(r.calls[1].args, ['test', '-p', 'a', '--offline', '--locked']);
  assert.equal(r.calls[0].target.replace(/\\/g, '/'), join(fx.d, 'target').replace(/\\/g, '/'));
  assert.equal(r.calls[0].offline, 'true');
  assert.ok(!/onedrive/i.test(r.calls[0].target));
});
test('whole program: a failing clippy fails the check and the tests never run', () => {
  const fx = repo(); const r = check(fx, { env: { FAKE_CLIPPY_EXIT: '101' } });
  assert.equal(r.code, 1, r.out); assert.match(r.out, /# landing check: FAIL/); assert.match(r.out, /clippy.*-> 101/);
  assert.deepEqual(r.calls.map((c) => c.args[0]), ['clippy']);
});
test('whole program: a failing cargo test fails the check after a passing clippy', () => {
  const fx = repo(); const r = check(fx, { env: { FAKE_TEST_EXIT: '101' } });
  assert.equal(r.code, 1, r.out); assert.match(r.out, /# landing check: FAIL/);
  assert.deepEqual(r.calls.map((c) => c.args[0]), ['clippy', 'test']);
});
test('whole program: two crates, and a workspace-level file means the whole workspace', () => {
  let fx = repo({ touch: ['crates/a/src/lib.rs', 'crates/b/src/lib.rs'] });
  assert.deepEqual(check(fx).calls[0].args.slice(0, 5), ['clippy', '-p', 'a', '-p', 'b']);
  fx = repo({ touch: ['Cargo.lock'] }); const r = check(fx);
  assert.deepEqual(r.calls.map((c) => c.args.slice(0, 2)), [['clippy', '--workspace'], ['test', '--workspace']]);
  fx = repo({ touch: ['crates/a/src/lib.rs'] }); assert.deepEqual(check(fx, { args: ['--all'] }).calls[0].args.slice(0, 2), ['clippy', '--workspace']);
});
test('whole program: a merge that touches no crate runs nothing and passes; --print-plan runs nothing', () => {
  let fx = repo({ touch: ['docs/only.md'] }); let r = check(fx);
  assert.equal(r.code, 0, r.out); assert.equal(r.calls.length, 0); assert.match(r.out, /nothing to check/);
  fx = repo(); r = check(fx, { args: ['--print-plan'] });
  assert.equal(r.code, 0); assert.equal(r.calls.length, 0); assert.equal(JSON.parse(r.out).steps.length, 2);
});
test('whole program: --for-file is the check_one form and runs the same check', () => {
  const fx = repo(); const r = check(fx, { args: ['--for-file', 'crates/a/tests/t.rs'] });
  assert.equal(r.code, 0, r.out); assert.equal(r.calls.length, 2);
});
test('whole program: no Cargo.toml fails; a bad option, a bad cargo spec and a target inside OneDrive are refused (64)', () => {
  let fx = repo({ workspace: false, touch: ['docs/x.md'] }); let r = check(fx);
  assert.equal(r.code, 1, r.out); assert.match(r.out, /no Cargo\.toml/); assert.equal(r.calls.length, 0);
  fx = repo(); assert.equal(check(fx, { args: ['--nope'] }).code, 64);
  assert.equal(check(fx, { env: { LANDING_CHECK_CARGO: 'not json' } }).code, 64);
  r = check(fx, { env: { LANDING_TARGET: 'C:/Users/x/OneDrive/target' } });
  assert.equal(r.code, 64, r.out); assert.match(r.out, /OneDrive/); assert.equal(r.calls.length, 0);
  r = check(fx, { env: { LANDING_TARGET: join(fx.r, 'target') } });
  assert.equal(r.code, 64, r.out);
});
test('whole program: a cargo that cannot be started fails the check', () => {
  const fx = repo(); const r = check(fx, { env: { LANDING_CHECK_CARGO: JSON.stringify(['definitely-not-a-program-xyz']) } });
  assert.equal(r.code, 1, r.out); assert.match(r.out, /# landing check: FAIL/);
});
test('whole program: --workspace names a folder below the top', () => {
  const fx = repo({ workspace: false, touch: ['docs/x.md'] });
  const put = (rel, text) => { mkdirSync(dirname(join(fx.r, rel)), { recursive: true }); writeFileSync(join(fx.r, rel), text); };
  put('app/Cargo.toml', '[workspace]\n'); put('app/crates/c/Cargo.toml', '[package]\nname = "c"\n'); put('app/crates/c/src/lib.rs', '//c\n');
  g(fx.r, 'add', '-A'); g(fx.r, 'commit', '-q', '-m', 'app');
  g(fx.r, 'checkout', '-q', '-b', 'u/y'); put('app/crates/c/src/lib.rs', '// c2\n'); g(fx.r, 'add', '-A'); g(fx.r, 'commit', '-q', '-m', 'y');
  g(fx.r, 'checkout', '-q', 'main'); g(fx.r, 'merge', '--no-ff', '-q', '-m', 'Land u/y', 'u/y');
  const r = check(fx, { args: ['--workspace', 'app'] });
  assert.equal(r.code, 0, r.out); assert.deepEqual(r.calls[0].args.slice(0, 3), ['clippy', '-p', 'c']);
  assert.ok(r.calls[0].cwd.replace(/\\/g, '/').endsWith('/app'));
});
