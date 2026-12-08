# P51 read-plan: build constraints for a driver-UI design

Facts and wording only. Paths are relative to the repo root. `IP` = `docs\plan\INTEGRATION-PLAN.md`. `OUI` = `prototype\owner-ui`. All items verified-in-file (read in this run) unless marked.

## (1) D3, K1, K2, K9 as written

- D3, `IP:382` — "The owner UI (and the driver UI) shown in a WebView inside the Kotlin app, instead of a Compose rewrite: departs from ADR-001:145 "No WebView" and UI-PLAN:166, :186. Reason: the 43 owner pages exist, are the user's reviewed design and run in a WebView as they are (§8.1); a Compose rewrite is a second UI build of comparable size to P42b's". Gates: "The shell's UI part, ui-bridge's phone branch". Default built meanwhile: "**WebView**, built as the default path and marked at risk".
- K1, `IP:157` — "`POST /api/query` body `{"view":"<id>","params":{...}}` → 200 with the view object in **the shape of `MD_STANDIN.views[<id>]` (documented `stand-in.js:20-98`)**, or `{"notBuilt":true}` for a view outside the slice; 404 `{"error":"unknown_view"}` for an id not in U§2a". Producer md-owner (views), md-owner-host (route); consumers ffi-host.js, ops\vm-test.
- K2, `IP:158` — "`POST /api/handle` body = the command object exactly as the pages send it (name under `cmd`, `type`, `name` or `command`; fields as U§2b) → `{"ok":bool,"error"?:string,"effects":[viewId...],"id"?:string}`; `error:"not_built"` outside the slice; `error:"auth_needed"` reserved".
- K9, `IP:62` — "**K9 — the phone shell's interface to the pages.** The Android shell exposes `window.MDNative` with synchronous `query(viewId: string, paramsJson: string) -> string` and `handle(commandJson: string) -> string`, returning the K1 and K2 answers as JSON text. `ffi-live.js` uses it when present, else synchronous XHR to the test vehicle (K1/K2 routes)."
- K8 (the other contract about the transport), `IP:61` — "the request is UTF-8 JSON `{"method":...,"path":"/v1/...","headers":{...},"body":"<base64 or empty>"}`; the response is `{"status":<int>,"headers":{...},"body":"<base64>"}`. The path is always relative: the base URL is the shell's (built into the phone app as the `mydriver.cc` server ...), so neither the owner nor the driver ever types an address."
- K5 (driver writers, scenario file), `IP:161` — "writers = the driver writers of md-core named as in md-ffi (`terms_accept`, `contract_sign`, `consent_decide`, `duty_start_check`, `write_duty_started`, `write_duty_event`, `write_parked_fix`, `record_fill`, `write_instance_answer`, `write_instance_finished`, `write_errand_transition`)".
- K4 (driver sim CLI, test vehicle only), `IP:160` — "`md-driver-sim enrol --server <url> --data <dir> --invite <code>`; `md-driver-sim play ...`; `md-driver-sim show ... pay-book|workflow|fuel-stations`". Per `IP:57` md-driver-sim moved to md-owner-host (test vehicle).
- K6' (client API), `IP:60` — "`Device::{open, enrol_owner, enrol_driver, upload, pull, outbox, invite, get_json, post_json}`, all synchronous (the core is synchronous; the shell calls it off the main thread, ADR-001:86)".

## (2) Sections 8, 8.1, 8.2 (and 0.0, 16): driver app, pairing, enrolment, permissions, Android shell, what is built

Requirements and wording
- Product shape, `IP:15` — "**one Android app for both roles**, the user picks driver or owner at sign-up (ADR-001:138)"; "No WebView" (ADR-001:145); "driver joins by an invite code or QR shown on the owner's phone (ADR-007:93-97)". `IP:17` — "**Android only (the user, 2026-12-08 22:50):** ... The iPhone app is parked". `IP:269` item 19 — iPhone "parked by the user, 2026-12-08".
- User ruling, `IP:13` — "No extra load or setup nonsense technical stuff on the owner or the driver. You have to automate it to that extent."
- Driver UI status, `IP:258` (§8 item 8) — "Driver UI: **not designed** ("the driver side is not designed yet", `docs\design\showcase\STORYBOARD.md:19`; DS§3). Material: features DR-01..DR-34 (`docs\learning\P42-ui-learning-record.md`), `P44-driver-scenarios.md`, about 25 sketch screens `d-*` in `prototype\showcase\js\screens.js`"; needed "for the driver's side of the pairing and of a working day"; route: "one Opus design lead (`analyse: driver UI design`) that learns first and writes `docs\design\DRIVER-UI.md` plus its build rows; then its build"; depends on DEMO-VIDEO-FLOW (P48). `IP:113` (§2.3) — "No driver UI exists in the repo".
- Android app row, `IP:257` (§8 item 7) — "one app, two roles ... Kotlin shell, role choice, the owner UI and later the driver UI in a WebView from the app's assets, the `MDNative` bridge (K9), `SecureKeyStore` in the Android Keystore, `NetTransport` over `HttpURLConnection` with the server address built in, passkey sign-up through Credential Manager, invite code and QR entry, sync on open and every 15 minutes"; unit `md-x-int-android-shell`, wave D.
- §8.1, `IP:273` — "package `cc.mydriver.app`, two roles. First screen: "I employ a driver" / "I am a driver"; the other role's screens are unreachable in that install (PROF-007)."
- §8.1 WebView-readiness, `IP:274` — "classic scripts, no network resources or web fonts, no storage APIs, `history.replaceState` in try/catch, a viewport meta, a 360x780 frame going full width at 420 px or less with `100dvh` and safe-area insets, click-only touch (DS§4: `shell.js:3, :314`, `tokens.css:22-23`, `index.html:5`, `base.css:89`). Loaded through `WebViewAssetLoader` at `https://appassets.androidplatform.net/` (no `file://`). The one Blob download (`household.js:1086`, export) is handed to the shell."
- Bridge, `IP:275` — "`addJavascriptInterface(..., "MDNative")` with synchronous `query`/`handle` (K9) ... They call the UniFFI `OwnerApp`/`DriverApp` objects on a worker thread".
- Keys, `IP:277` — "`SecureKeyStoreFfi` over the Android Keystore, P-256, non-exportable, StrongBox when present (ADR-007:101); `require_user_auth = true` signs through `BiometricPrompt` with a `CryptoObject` (ADR-007:136)."
- Network, `IP:278` — "`NetTransportFfi` over `HttpURLConnection` ... release `https://api.mydriver.cc`; debug build `http://10.0.2.2:18080` ... cleartext allowed in the debug build only".
- Sign-up, `IP:279` — "the owner creates a passkey through Credential Manager for relying party `mydriver.cc`; the debug build also has a software passkey".
- Background, `IP:280` — "sync on open, after each local write and every 15 minutes through WorkManager; no push".
- Versions, `IP:281` — "`minSdk 28` ..., `targetSdk` and `compileSdk 35`, AGP 8.5.1 or later and NDK r28 or later, Java 17".
- Pairing order, `IP:285` (§8.2) — "the role is picked first; the owner signs up with a passkey (PROF-008); the owner's phone shows an invite code and a QR (PROF-009); the driver installs the same app, picks "I am a driver" and scans the QR or types the code (single use, 10 minutes, at least 8 characters, refused after 5 wrong tries, D-48); the phone key is enrolled (INT-01); the driver sends the profile with NIC, licence and selfie (PROF-001, needs md-storage); the owner accepts (PROF-002); permissions (DR-03), consent and the monitoring contract (PRV-005, PRV-006, PRV-024); face enrolment (FACE-02/03, after `md-face-litert`). Neither person types a server address or sets anything up."
- Code format, `IP:285` — "the server issues `mdinv1.` codes of at least 8 characters (D-48, `routes.rs:1731`); the storyboard's 4 digits (`STORYBOARD.md:64`) and the stub's 3+3 digits (`ffi-stub.js:151`) are presentation only and follow `FLOW-P48`; the QR carries the full code."
- Placeholder rule, `IP:285` — shell and driver-UI units "build the order below with a named placeholder `FLOW-P48` for screen texts and code presentation, and **do not land before it is filled**". Note: `docs\design\DEMO-VIDEO-FLOW.md` now exists (333 lines, last line `DONE 2026-12-08 23:13 +05:00`; not read in this run).
- Getting the app, `IP:289` (§8.3) — release APK "offered for download at `https://mydriver.cc/app/`"; "allows the one system prompt Android shows for apps installed outside a store; the driver does the same from a link or QR the owner shares"; updates via `GET /v1/min-version`.
- Media for the profile, `IP:253` (§8 item 3) — "the driver's profile carries NIC, licence and selfie (PROF-001, DS§2), which are media, and media upload answers 503 without [md-storage]".
- Face: `IP:263` item 13 — `md-face-litert` "yes for the driver's face checks (FACE-02/03)", after D5, wave E; `IP:384` D5 default "face checks off; pairing goes on without them".
- Passkey signature, `IP:396` — "md-server's `PasskeyPolicy` ... expects a raw 64-byte r||s signature: the Android shell converts the DER signature and implements `PasskeyFfi`".
- Decisions touching the driver app: D6 `IP:385` APK download now, Play later; D7 `IP:386` release key at `C:\my-driver-secrets\`; D4 `IP:383` Android toolchain installs.
- Server-side invite facts: `crates\md-wire\src\dto.rs:64-69` — "`invite_code` is the text of the QR code ... (`mdinv1.<household hex>.<code>`), never the bare code ... A household has one live invite at a time: a new one replaces the old."; `crates\md-client\src\device.rs:46` — `MAX_INVITE_CHARS: usize = 256`; `device.rs:363` — `enrol_driver(&mut self, invite_code: &str)` refuses "this device is already enrolled" and a code over 256 chars, checks the household named by the code equals the household the server returns.

What is built (names of rows) — from `IP:19-30` and `IP:399-400`, `IP:16`, landed state from the git log in the start context (`d4028f9` "land: merge u/md-x-int-client into build", `7cc7b93` "md-x-int-owner-core") and `IP:391` ("waves 1 and B landed, `build` = `d4028f9`"):
- `md-x-int-client` — touches the driver: `Device` with `enrol_driver`, `upload`, `pull`, `outbox`, `invite`; driver writers play via K5 scenario parser; `ordinary-day.json`; tests int_client_001-005 (`crates\md-client\tests\it\int_client.rs:372-528`). Files in `crates\md-client\src\`: device.rs, envelope.rs, error.rs, folder.rs, lib.rs, scenario.rs. Landed (git log).
- `md-x-int-owner-core` — owner side, `invite_driver` and `accept_profile` are among its 29 command names (`crates\md-owner\src\lib.rs:64-66`); `views\home.rs:306` maps setup step `"invite"` to `("setup-invite", json!({}))`. Landed (git log).
- `md-x-int-skel`, `-views-day`, `-views-money`, `-ui-bridge` (amended, `IP:55`), `md-x-int-wingate`: wave 1 / B (`IP:391`).
- Not yet landed, driver-relevant: `md-x-int-ffi-app` (wave C; `.harness\build-plan\md-x-int-ffi-app.json:20` — "OwnerApp::{new, sign_up, invite, query(view_id, params_json) -> String, handle(command_json) -> String, sync() -> String}; DriverApp::{new, enrol(code), query, handle, sync}"; `IP:255`); `md-x-int-storage` and `md-x-int-storage-fix` (media, `IP:253`, `IP:393`); `md-x-int-public` (assetlinks, `/app/` page, `IP:254`); `md-x-android-lib` (`IP:256`); `md-x-int-android-shell` (wave D, `IP:257`; row text `.harness\build-plan\md-x-int-android-shell.json:15` includes "invite code entry and QR scan for the driver"); `md-x-int-android-checks` (`IP:262`); `md-face-litert` (`IP:263`). No `x_app.rs` exists yet in `crates\md-ffi\src\` (listing: bindings.rs, bridge.rs, errors.rs, lib.rs, x_consent.rs, x_fuel.rs, x_location.rs, x_pay.rs, x_workflow.rs) — verified-by-command.
- Test vehicle only: `md-x-int-host` (`IP:29`, `IP:261`), `md-x-int-vm-scripts` (`IP:30`); they hold `md-driver-sim`, `md-loadsim`.

## (3) View ids and command names the driver side can call

- No driver view ids or driver commands exist. `IP:113` — "No driver UI exists in the repo ... a driver UI that is not designed yet". The `query`/`handle` contract K1/K2/K9 is defined only over the owner's 34 view ids and 29 commands (`crates\md-owner\src\lib.rs:24-100`; `IP:157`). `DriverApp::{new, enrol(code), query, handle, sync}` is specified in the ffi-app row (`.harness\build-plan\md-x-int-ffi-app.json:20`) as calling "md_owner::{query, handle}" with the K1/K2 JSON; its own view set is not defined in any file read here.
- The 34 owner view ids (`crates\md-owner\src\lib.rs:25-59`; ids seen at `:30-59`: evidence, decision, find, errand, day, month, trip, live, driving, face-checks, checklist-run, money, payrun, payments, payment, record-payment, balances, loan, rewards, ledger, household, hh-driver, hh-places, hh-car, vehicle, hh-rules, delegates, export, end-employment, spot-check; the first ids home, setup, inbox, flag and setup-signup/-invite/-face/-all are in lines 25-29 per `OUI\data\stand-in.js:23-45`).
- Owner commands touching enrolment/pairing (all in `COMMAND_NAMES`, `lib.rs:62-92`): `sign_up` (`:64`), `invite_driver` (`:65`), `accept_profile` (`:66`), `invite_delegate`. Extra prototype-only stub commands (not in the 29): `driver_joins` (`OUI\data\ffi-stub.js:159` — "extra, prototype-only: the driver redeems the code"), `start_face_enrol` (`:171`), `simulate_driver_answer` (`:228`), `simulate_driver_step` (`:312`).
- Driver-side Rust surface that exists today (not view/command names): `Device::enrol_driver(invite_code)` (`crates\md-client\src\device.rs:363`), `upload` (`:407`), `pull` (`:448`), `outbox` (`:528`); driver writers named in K5 (`IP:161`).
- Driver UI source material (named, not read): `docs\design\DRIVER-UI.md` (6 lines), `docs\design\DEMO-VIDEO-FLOW.md` (333 lines), `docs\learning\P42-ui-learning-record.md`, `P44-driver-scenarios.md`, `prototype\showcase\js\screens.js` (`IP:258`).

## (4) Owner-UI technique

File layout (`OUI`, verified-by-command): `index.html` (43 lines); `css\base.css` (406), `css\tokens.css` (66); `js\shell.js` (617), `js\components.js` (332), `js\pages\{home 895, setup 621, day 992, money 937, household 1219}.js`; `data\{ffi-live.js 88, ffi-stub.js 381, stand-in.js 906}`; `test\bridge.test.mjs` (191). No modules, no npm: `shell.js:3` — "Classic script, no modules, so it opens from file://."

Load order and bridge choice, `index.html:25-41`:
```html
var live = !/(^|[?&])standin([=&]|$)/.test(location.search || '') &&
  (typeof window.MDNative !== 'undefined' || /^https?:$/.test(location.protocol));
document.write('<script src="' + (live ? 'data/ffi-live.js' : 'data/ffi-stub.js') + '"><\/script>');
document.write('<script src="data/stand-in.js"><\/script>');
...
<script src="js/shell.js"></script> <script src="js/components.js"></script>
<script src="js/pages/home.js"></script> ... <script>MD.start();</script>
```
Frame (`index.html:11-21`): ids `md-switcher`, `md-frame`, `md-push`, `md-topbar`, `md-status`, `md-draft`, `md-main`, `md-tabbar`, `md-overlay`.

Shell and router (`js\shell.js`): `window.MD` (`:7`); `MD.h(tag, attrs, kids)` element builder (`:33`); `MD.t(dict)` picks `{en, ur}` by `MD.lang` (`:18`); `MD.icon` (`:66`); `MD.registerPage(id, def)` (`:147`) with `def.render(params, ctx)`, `def.tab`, `def.title`; `MD.go(id, params)` (`:227`); `MD.back()` (`:229`); `MD.tab(tab)` (`:241`); `MD.rerender()` (`:250`); `MD.confirm(o)` sheet with optional PIN step when `o.money` (`:369`); `MD.notice(o)` (`:463`); `MD.toast` (`:493`); `MD.push` (`:511`); `MD.setLang` (`:531`); `MD.start()` (`:603`). Page context, `:136` — `function ctx() { return { data: window.MD_FFI, lang: MD.lang, state: MD.stateName }; }`. Tabs `['home','day','money','household']` (`:123`). Back tree `PAR` (`:153-163`), e.g. `'setup-invite': ['home']`. Render failure shows placeholder `S.failed` (`:214-216`). Status line uses `safeQuery('home')` (`:266`, `:303`). `history.replaceState(null, '', '#/' + cur.id)` in try/catch (`:314`). Switcher hidden when live (`:561` — `if (!(window.MD_FFI && window.MD_FFI.live)) sw.appendChild(g1);`).

How a page is defined, `js\pages\setup.js:612-619` (page ids are the only link between router and view ids):
```js
MD.registerPage('setup-signup', { tab: null, title: S.signupTitle, render: renderSignup });
MD.registerPage('setup-invite', { tab: null, title: S.inviteTitle, render: renderInvite });
```
`tab: null` hides the tab bar (`shell.js:284-286`). Strings are `{en, ur}` pairs (`setup.js:8-`; "Urdu is a draft", `shell.js:87`; RTL by `dir` on the frame, `:535`). CSS is injected per page with prefix, e.g. `style[data-piece="setup"]`, classes `setup-*` (`setup.js:158-163`); tokens in `css\tokens.css` (`--c-bg`, `--c-text`, `--sp-*`, `--fs-*`, `--radius-*`).

How pages call the bridge (every call synchronous, errors swallowed):
```js
// setup.js:107-118
function q(view, params) { try { if (window.MD_FFI && MD_FFI.query) return MD_FFI.query(view, params) || null; } catch (e) {} return null; }
function cmd(name, extra) { var c = { type: name, cmd: name, name: name }; ... return MD_FFI.handle(c); }
// home.js:203-209 carries the name under command, cmd, type, name
```
`MD_FFI` shape: stub `window.MD_FFI` at `ffi-stub.js:367` (adds `setState`); live at `ffi-live.js:81-87` — `{ live: true, query, handle, ingest, calls: [] }`. Live query returns null for `notBuilt`/`unknown_view`/non-2xx (`ffi-live.js:55-58`); live handle returns `{ok:false,error:'bridge_error'|'bad_answer'|'http_<status>',effects:[]}` on failure (`:44`, `:73-78`). Transport choice per call (`ffi-live.js:23-26`, `:50-55`, `:67-71`): `MDNative.query(String(viewId), JSON.stringify(p))` / `MDNative.handle(JSON.stringify(c))` else synchronous `XMLHttpRequest` POST `/api/query` and `/api/handle`.

Stand-in data, `data\stand-in.js`: `window.MD_STANDIN`, "global `MD_STANDIN`. Loaded after data/ffi-stub.js" (`:7`); view shapes documented in the header `:22-98`; conventions `:9-20` (`t = {en, ur}`; "Money = integer PKR"; "Any field may be null = "not known yet": render neutral, never 0"; snapshots fresh, midSetup, ordinaryDay, urgentFlag, payday); builder form `VIEWS['setup-invite'] = function (W) {...}` (`:674-677`); snapshot state `W.invite = { state, code, expiresMs }` (`:319`). Stub command form `CMD.invite_driver = function () {...; return ['setup-invite','setup','home']; }` (`ffi-stub.js:150-158`), returned array is the `effects` list. `query` stub throws for unknown view (`ffi-stub.js:128-134`).

Tests: `test\bridge.test.mjs`, ids `int_ui_bridge_001-005`, header `:1-3` — "No network, no npm. Run: node prototype/owner-ui/test/bridge.test.mjs". Pattern: read source files as text, run in `vm.createContext` with a fake `window`/`XMLHttpRequest`/DOM; helpers `check(id, name, fn)` and `eq(a, b, what)` (`:15-23`); exit code 1 on failure (`:191`). Excerpt (`:56-58`):
```js
check('int_ui_bridge_001', 'XHR query posts the K1 body to /api/query and returns the parsed view', () => {
  const ffi = loadLive({ XMLHttpRequest: makeXhr(vehicleRoutes, log) });
  eq(ffi.query('home', { day: '2026-12-08' }), VIEW, 'view');
```
Test 004 runs the `md-bridge-choice` script from `index.html` against fake locations (`:132-169`); test 005 checks the `MDNative` path equals the XHR path and sends no XHR (`:171-188`).

## (5) The owner's invite/pairing page (`setup-invite`, `js\pages\setup.js`)

What the owner sees (strings `setup.js:25-47`):
- Title "Invite your driver"; heading "Your driver's code"; text `inviteHow` — "Your driver opens the app, taps "I am the driver" and types this code or scans it." (`:27`).
- A card (`countdownBlock`, `:247-283`, `opts {label, total: 600, qr: true}` at `:370`) with a QR-like grid, the code in large letters, a progress bar (warn under 40 percent, bad under 15 percent, `:270`), "Valid for mm:ss" (`liveFor`, `:273`) and the total `10:00`.
- Buttons (`:373-387`): "Send by WhatsApp" (primary) and "New code" (secondary).
- Status area (`draw`, `:393-`): after the driver arrives, "Code used. Your driver has joined.", "Ahmed Raza sent their profile", "Photo, ID card, licence. Check them, then accept." and an "Accept profile" button (`:395-401`); before that "Waiting for your driver's profile" / "Nothing to do. We'll tell you when it arrives." (`:36-37`); after sharing "Ready to send. Waiting for your driver." (`:35`).

What the owner does:
- Share: `MD.notice` titled "Before you send" — "The app will open WhatsApp so you can pick your driver. It reads no contacts and sends nothing by itself." then marks `inv.sent` and toasts (`:374-381`); refused with the expired text when `inv.left <= 0` (`:375`).
- New code: `ensureInvite(true)` -> new code, `left = 600`, `sent = false`, `cmd('invite_driver')` (`:355-361`, `:382-387`).
- Accept: `MD.confirm({title: 'Accept this profile?', body: 'Ahmed Raza joins your household. You can still end employment later.', money: false})` then `cmd('accept_profile')`, toast "Profile accepted", `MD.go('home')` (`:401-406`).
- Page opened from setup chain steps `signup, invite, profile, contract, places, shifts, vehicle, pay, face` (`stand-in.js:31`, `:133`); Home maps step `invite` to `setup-invite` (`md-owner\src\views\home.rs:306`); parent in back tree is `home` (`shell.js:155`). Sign-up before it: owner/driver role buttons, passkey button with "Creating..." for 700 ms, then `cmd('sign_up', {role:'owner'})` and `MD.go('home')` (`setup.js:286-352`); choosing "Driver" shows only `driverOnly` — "The driver app is a separate app. This prototype shows the owner side." (`:17`, `:319-322`).

Code format and expiry as built in the prototype:
- `newCode()` makes 6 random digits (`setup.js:131-135`), shown as `spaced(c)` = 3+3 with a space (`:136`, `:266`); the QR grid is "Decorative QR-like grid; derived from the code" (`:231-244`). The code is generated in the page, not read from a view (page never calls `q('setup-invite')`; its only `q` use is `q('setup')` at `:539`).
- Stub `invite_driver`: code `String(100..998) + ' ' + String(100..998)`, `expiresMs: Date.now() + 600000` (`ffi-stub.js:151`); stand-in sample `'482 917'` (`stand-in.js:319`).
- Expiry 10 minutes: `left = 600` (`setup.js:358`), `total: 600` (`:370`), `expiredBody` — "Codes work for 10 minutes. Make a new one." (`:30`). Face-enrolment code is a separate 4-digit code, also 600 s (`setup.js:451`; `stand-in.js:332` sample `'7316'`).
- Server rule for the real code: see section (2) `IP:285` and `dto.rs:64-69` ("one live invite at a time: a new one replaces the old").

States
- View `setup-invite` shape, `stand-in.js:44` — `{code, secondsLeft, state:'live'|'expired'|'used', driverJoined:bool}`; builder `:674-677` returns `state: s === 'none' ? 'expired' : s`, `hasCode`, `code: null` when none.
- Page-local `mem.invite` = `{ code, left, sent, arrived }` (`setup.js:152`); states visible: live (counting down), expired (dimmed code with line-through class `setup-code-dim`, text "Code expired", `:29`, `:180`, `:273-276`), sent, driver arrived (profile card), accepted.
- Setup step states `'done'|'available'|'waiting'|'blocked'` (`stand-in.js:30`); step `invite` shows sub "Code live. Waiting for the driver to join." when live (`stand-in.js:506`).
- Prototype-only driver arrival: a "Show the driver's profile (demo)" button text exists (`setup.js:38`); stub auto-joins the driver 6 s after `invite_driver` (`ffi-stub.js:153-156`, `CMD.driver_joins` `:159-166`, sample driver "Imran Hussain").
- Live-bridge note: the live path has the page's `cmd('invite_driver')` answered by md-owner `invite_driver` (command name in `crates\md-owner\src\lib.rs:65`); the code string the server returns (`Device::invite` -> `mdinv1.<household>.<code>`, `device.rs:550-565`) is not displayed by this page as read (the page generates its own 6 digits).

DONE
