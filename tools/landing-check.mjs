// landing-check.mjs: the landing check of My Driver's parallel Rust build (kit-unit's `check_all`).
// NEW CODE, written 2026-12-05 for this project; NOT a port of harness-engineering. HE's own check
// (research-tree/build/tools/lander.mjs) was read as a model only (its inventory entry says: write a new project's own check).
//
//   node tools/landing-check.mjs [--workspace DIR] [--all] [--for-file F] [--print-plan]
//
// kit-unit runs it in the landing copy (a git worktree outside OneDrive) right after `git merge --no-ff` of a unit, through the
// project's queue. Exit 0 = the landing stands; any other exit = kit-unit undoes the merge.
// What it runs (ORCHESTRATION.md section 14, "Rust" row: clippy `-D warnings`, one target directory per unit outside OneDrive,
// `--offline --locked`, no download):
//   1. cargo clippy [-p crate ... | --workspace] --all-targets --offline --locked -- -D warnings
//   2. cargo test   [-p crate ... | --workspace] --offline --locked
// Which crates: the ones the merge touched (`git diff --name-only HEAD^1 HEAD`: files under a crate's folder, the nearest
// Cargo.toml up to the workspace). A changed workspace Cargo.toml, Cargo.lock, rust-toolchain(.toml) or .cargo/ file, `--all`,
// or a diff that cannot be read means the whole workspace. A diff with no Rust crate in it runs nothing and passes.
// No Cargo.toml in the workspace folder fails (a check that cannot find the code cannot pass it).
// The workspace folder is `--workspace` (relative to the copy; default `.`).
// `--for-file F`: kit-unit's check_one form; the file name is ignored and the same check runs.
// `--print-plan`: prints the steps as JSON and runs nothing.
// Environment: LANDING_TARGET (target folder, default <home>/my-driver-work/target-landing; refused inside OneDrive or inside the
// copy), LANDING_JOBS (default 4), LANDING_CHECK_CARGO (JSON list of words that stand for `cargo`; the test uses it to put a fake
// program in its place; default ["cargo"]).
// Output: one `# step -> exit` line per step, the last 40 lines of a failing step, and `# landing check: pass|FAIL`.
// A step that fails stops the check (the later steps would only cost time).
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve, relative, sep } from 'node:path';
import { homedir } from 'node:os';
import { fileURLToPath } from 'node:url';

const DEFAULT_TARGET = homedir().replace(/\\/g, '/') + '/my-driver-work/target-landing';
const ROOT_FILES = /^(Cargo\.toml|Cargo\.lock|rust-toolchain(\.toml)?|\.cargo\/.*|clippy\.toml|\.clippy\.toml)$/;

const norm = (p) => String(p).replace(/\\/g, '/');
const tail = (s, n) => String(s).split(/\r?\n/).filter((l) => l.length).slice(-n).join('\n');

// The package name of a Cargo.toml text ("[package]" table's name), or null (a workspace-only manifest).
export function packageName(toml) {
  const m = /^\[package\][^[]*?^\s*name\s*=\s*"([^"]+)"/ms.exec(String(toml));
  return m ? m[1] : null;
}

// files: paths relative to the repository top (forward slashes). ws: the workspace folder relative to the top ('' = the top).
// exists(rel) -> bool and read(rel) -> text, both relative to the top. Returns { all, packages, why }.
export function touchedPackages(files, ws, exists, read) {
  const wsRel = norm(ws).replace(/^\.\/?|\/+$/g, '');
  const pre = wsRel ? wsRel + '/' : '';
  const pkgs = new Set();
  for (const f0 of files) {
    const f = norm(f0);
    if (pre && !f.startsWith(pre)) continue; // outside the workspace folder
    const inWs = f.slice(pre.length);
    if (ROOT_FILES.test(inWs)) return { all: true, packages: [], why: `${f} is a workspace-level file` };
    // the nearest Cargo.toml above the file, from its folder up to (not including) the workspace root
    let dir = inWs.includes('/') ? inWs.slice(0, inWs.lastIndexOf('/')) : '';
    let found = false;
    while (dir) {
      if (exists(pre + dir + '/Cargo.toml')) {
        const name = packageName(read(pre + dir + '/Cargo.toml'));
        if (name) pkgs.add(name);
        else return { all: true, packages: [], why: `${dir}/Cargo.toml has no [package] name` };
        found = true;
        break;
      }
      dir = dir.includes('/') ? dir.slice(0, dir.lastIndexOf('/')) : '';
    }
    // No crate manifest below the root: the file belongs to the root manifest's own [package], if it has one (a root crate).
    // A root manifest that cannot be read means the whole workspace; a workspace-only root owns no file.
    if (!found && exists(pre + 'Cargo.toml')) {
      let name;
      try { name = packageName(read(pre + 'Cargo.toml')); } catch { return { all: true, packages: [], why: 'the root Cargo.toml cannot be read' }; }
      if (name) pkgs.add(name);
    }
  }
  return { all: false, packages: [...pkgs].sort(), why: pkgs.size ? 'crates touched by the merge' : 'no Rust crate touched' };
}

// The steps for a plan: [{ label, args }] where args follow `cargo`.
export function buildSteps({ all, packages }) {
  if (!all && !packages.length) return [];
  const scope = all ? ['--workspace'] : packages.flatMap((p) => ['-p', p]);
  return [
    { label: 'clippy', args: ['clippy', ...scope, '--all-targets', '--offline', '--locked', '--', '-D', 'warnings'] },
    { label: 'test', args: ['test', ...scope, '--offline', '--locked'] },
  ];
}

// Runs the steps in order; stops at the first failure. Returns { ok, results }. `run(step)` -> { status, out }.
export function runSteps(steps, run, say = () => {}) {
  const results = [];
  for (const s of steps) {
    const r = run(s);
    results.push({ label: s.label, status: r.status });
    say(`# ${s.label}: cargo ${s.args.join(' ')} -> ${r.status}`);
    if (r.status !== 0) { say(tail(r.out, 40)); return { ok: false, results }; }
  }
  return { ok: true, results };
}

function main(argv) {
  const opt = (k) => { const i = argv.indexOf('--' + k); return i < 0 ? null : (argv[i + 1] && !argv[i + 1].startsWith('--') ? argv[i + 1] : true); };
  const known = new Set(['--workspace', '--all', '--for-file', '--print-plan']);
  for (const a of argv) if (a.startsWith('--') && !known.has(a)) { console.error(`landing-check: unknown option ${a}`); return 64; }
  const cwd = process.cwd();
  const wsArg = typeof opt('workspace') === 'string' ? opt('workspace') : '.';
  const wsAbs = resolve(cwd, wsArg);
  const target = norm(process.env.LANDING_TARGET || DEFAULT_TARGET);
  if (/\/onedrive(\/|$)/i.test(target) || norm(resolve(target)).toLowerCase().startsWith(norm(cwd).toLowerCase() + '/')) {
    console.error(`landing-check: the target folder ${target} is inside OneDrive or inside the copy; use one outside (ORCHESTRATION.md section 14)`);
    return 64;
  }
  let cargo = ['cargo'];
  if (process.env.LANDING_CHECK_CARGO) {
    try { cargo = JSON.parse(process.env.LANDING_CHECK_CARGO); } catch { cargo = null; }
    if (!Array.isArray(cargo) || !cargo.length || cargo.some((w) => typeof w !== 'string')) { console.error('landing-check: LANDING_CHECK_CARGO is not a JSON list of words'); return 64; }
  }
  if (!existsSync(join(wsAbs, 'Cargo.toml'))) {
    console.log(`# no Cargo.toml in ${norm(wsAbs)}: the check cannot find the code`);
    console.log('# landing check: FAIL');
    return 1;
  }
  // The repository top (the copy is a worktree: its top is cwd or above).
  const git = (a) => spawnSync('git', a, { cwd, encoding: 'utf8', maxBuffer: 1 << 26 });
  const topR = git(['rev-parse', '--show-toplevel']);
  const top = topR.status === 0 ? resolve(topR.stdout.trim()) : cwd;
  const wsRel = norm(relative(top, wsAbs));
  let plan;
  if (opt('all')) plan = { all: true, packages: [], why: '--all' };
  else {
    const d = git(['diff', '--name-only', 'HEAD^1', 'HEAD']);
    if (d.status !== 0) plan = { all: true, packages: [], why: 'the merge diff cannot be read (git diff HEAD^1 HEAD failed)' };
    else plan = touchedPackages(d.stdout.split(/\r?\n/).filter(Boolean), wsRel, (r) => existsSync(join(top, r)), (r) => readFileSync(join(top, r), 'utf8'));
  }
  const steps = buildSteps(plan);
  if (opt('print-plan')) { console.log(JSON.stringify({ workspace: norm(wsAbs), target, ...plan, steps }, null, 1)); return 0; }
  console.log(`# landing check: ${plan.why}${plan.all ? ' (whole workspace)' : plan.packages.length ? ': ' + plan.packages.join(', ') : ''}`);
  if (!steps.length) { console.log('# landing check: pass (nothing to check)'); return 0; }
  const env = { ...process.env, CARGO_TARGET_DIR: target, CARGO_BUILD_JOBS: String(process.env.LANDING_JOBS || 4), CARGO_NET_OFFLINE: 'true' };
  const r = runSteps(steps, (s) => {
    const p = spawnSync(cargo[0], [...cargo.slice(1), ...s.args], { cwd: wsAbs, env, encoding: 'utf8', maxBuffer: 1 << 26 });
    return { status: p.error ? 127 : p.status ?? 1, out: (p.stdout || '') + (p.stderr || '') + (p.error ? `\n${p.error.message}` : '') };
  }, (l) => console.log(l));
  console.log(r.ok ? '# landing check: pass' : '# landing check: FAIL');
  return r.ok ? 0 : 1;
}

if (process.argv[1] && resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url))) process.exit(main(process.argv.slice(2)));
