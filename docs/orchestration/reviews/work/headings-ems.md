# Headings, rules and table-row labels of two EMS source files, matched to the ledger

Ledger: docs\orchestration\ORCHESTRATION-LEDGER.md. "ledger row(s) naming it" gives the ledger row id, the ledger file line number (ledger L...), the source line range that row carries, and its first words. "folded into:" marks an item that no ledger row names itself but whose line lies inside another row's range. "no row" means no ledger row range touches the item's lines. Item prefixes: heading / rule N / row (table data-row first cell) are the requested classes; "bullet", "bullet lead-in", "paragraph lead-in" are added for completeness. SHIP-PLAN full-read ranges: L1-116 and L1561-2120; headings-only ranges L117-1559 and L2122-2354 (headings plus flagged process-rule lines).

## Part 1: ORCHESTRATION-DESIGN-2026-10.md (read in full)

| source file | line range | item (heading text / rule number + first ~8 words / table row label) | ledger row(s) naming it | ledger status word on that row |
|---|---|---|---|---|
| ORCHESTRATION-DESIGN-2026-10.md | L1 | heading # Orchestration design — the ship-to-client program (v2, 2026-10-31) | E1 (ledger L421, L1) "heading H1: # Orchestration design — the ship-t…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L3-7 | paragraph lead-in: What this is. | E2 (ledger L422, L3-7) "item preamble: What this is. The role assignmen…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L9-14 | paragraph lead-in: Status: v3 — v2 (three Opus critics + one external review) revised after a seco… | E3 (ledger L423, L9-14) "item preamble: Status: v3 — v2 (three Opus crit…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L16-19 | paragraph lead-in: Who decides what. | E4 (ledger L424, L16-19) "item preamble: Who decides what. The main sessi…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L23 | heading ## 1. Ground truth the design is built on (verified 2026-10-31) | E5 (ledger L425, L23) "heading §1: ## 1. Ground truth the design is bu…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L27 | row: Both documented Railway URLs return Railway's edge fallback `404 {"message":"Application … | E6 (ledger L426, L27) "row §1: Both documented Railway URLs return Rai…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L28 | row: **The phones have been losing field data since the backend died, and can lose more.** `DE… | E7 (ledger L427, L28) "row §1: The phones have been losing field data …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L29 | row: The API hostname is **baked into the APK at build time** (`config.ts:14`, `eas.json` prev… | E8 (ledger L428, L29) "row §1: The API hostname is baked into the APK …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L30 | row: Last commit on `main` is `a31924a` (2026-08-03); 10 commits since the handoff (`906b990`) | E9 (ledger L429, L30) "row §1: Last commit on main is a31924a (2026-08…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L31 | row: Supabase Free projects pause after 7 idle days. The current docs state a **one-year** res… | E10 (ledger L430, L31) "row §1: Supabase Free projects pause after 7 id…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L32 | row: This machine: Node 24 (CI pins 22), **Docker CLI present but the engine is down** (`docke… | E11 (ledger L431, L32) "row §1: This machine: Node 24 (CI pins 22), Doc…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L33 | row: The pinned Expo packages ship their Android sources, now cached at `C:\Users\User\.fixflo… | E12 (ledger L432, L33) "row §1: The pinned Expo packages ship their And…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L34 | row: The migration seed is an **inactive (0,0) placeholder fence** (`backend/alembic/versions/… | E13 (ledger L433, L34) "row §1: The migration seed is an inactive (0,0)…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L35 | row: ADR-0001 A1.2: `attendance_event` had **9 rows lifetime** | E14 (ledger L434, L35) "row §1: ADR-0001 A1.2: attendance_event had 9 r…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L36 | row: Fleet is Xiaomi/Oppo/Vivo-class Android (`onboarding/battery.ts`); the app asks for batte… | E15 (ledger L435, L36) "row §1: Fleet is Xiaomi/Oppo/Vivo-class Android…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L40 | heading ## 2. The questions the program must answer | E16 (ledger L436, L40) "heading §2: ## 2. The questions the program mus…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L44 | row: Q1 | E17 (ledger L437, L44) "row §2: Q1 Why do geofencing, on-duty pings, tr…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L45 | row: Q2 | E18 (ledger L438, L45) "row §2: Q2 What is the production state and the…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L46 | row: Q3 | E19 (ledger L439, L46) "row §2: Q3 Which register items are fixed on ma…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L47 | row: Q4 | E20 (ledger L440, L47) "row §2: Q4 What are the real security holes for…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L48 | row: Q5 | E21 (ledger L441, L48) "row §2: Q5 Latency: region move, straight to a …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L49 | row: Q6 | E22 (ledger L442, L49) "row §2: Q6 How does the manager-approved "pakka…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L50 | row: Q7 | E23 (ledger L443, L50) "row §2: Q7 What does the self-hosted stack look…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L51 | row: Q8 | E24 (ledger L444, L51) "row §2: Q8 What can be verified where (local ga…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L53 | heading ### 2.1 Hypotheses for Q1 (v2 — consolidated; status set by the orchestrator) | E25 (ledger L445, L53) "heading §2.1: ### 2.1 Hypotheses for Q1 (v2 — c…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L61 | row: H1 | E27 (ledger L447, L61) "row §2.1: H1 OEM background kill (MIUI/HyperOS,…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L62 | row: H2 | E28 (ledger L448, L62) "row §2.1: H2 The headless geofence handler over…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L63 | row: H3 | E29 (ledger L449, L63) "row §2.1: H3 Radius vs accuracy: the fence is 8…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L64 | row: H4 | E30 (ledger L450, L64) "row §2.1: H4 The fence row is wrong or gone: th…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L65 | row: H5 | E31 (ledger L451, L65) "row §2.1: H5 Session expiry: 30-day JWT, no ref…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L66 | row: H6 | E32 (ledger L452, L66) "row §2.1: H6 Backend unreachable (DNS/timeout/5…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L67 | row: H7 | E33 (ledger L453, L67) "row §2.1: H7 Backend answers the edge 404 → cla…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L68 | row: H8 | E34 (ledger L454, L68) "row §2.1: H8 Notification suppression at OEM le…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L69 | row: H9 | E35 (ledger L455, L69) "row §2.1: H9 Background permission decay: only …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L70 | row: H10 | E36 (ledger L456, L70) "row §2.1: H10 The foreground-service family: (a…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L71 | row: H11 | E37 (ledger L457, L71) "row §2.1: H11 Expo SDK 52 / expo-location 18 / …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L72 | row: H12 | E38 (ledger L458, L72) "row §2.1: H12 Trust windows (24 h punch backdat…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L73 | row: H13 | E39 (ledger L459, L73) "row §2.1: H13 The drains have no ordering primi…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L74 | row: H14 | E40 (ledger L460, L74) "row §2.1: H14 The field APK does not match main…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L75 | row: H15 | E41 (ledger L461, L75) "row §2.1: H15 The baked API URL is dead (previe…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L76 | row: H16 | E42 (ledger L462, L76) "row §2.1: H16 Location services / Google Locati…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L77 | row: H17 | E43 (ledger L463, L77) "row §2.1: H17 OEM "restrict background data" / …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L78 | row: H18 | E44 (ledger L464, L78) "row §2.1: H18 Nothing detects a silent kill: no…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L86 | heading ## 3. Tier guide for this repository | E46 (ledger L466, L86) "heading §3: ## 3. Tier guide for this repository" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L95 | row: **Haiku** (`low` for literal dumps, `medium` when names vary) | E48 (ledger L468, L95) "row §3: Haiku (low for literal dumps, medium wh…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L96 | row: **Sonnet** (`medium`; `high` for cross-referencing) | E49 (ledger L469, L96) "row §3: Sonnet (medium; high for cross-referenc…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L97 | row: **Opus** (`high`; `xhigh` for the geofence analyst and P0 skeptics) | E50 (ledger L470, L97) "row §3: Opus (high; xhigh for the geofence anal…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L98 | row: **Fable** (main session) | E51 (ledger L471, L98) "row §3: Fable (main session)" | superseded by harness-engineering (B1, A8; OS C1) |
| ORCHESTRATION-DESIGN-2026-10.md | L99 | row: **`fixflow-explorer`** (project agent, `.claude/agents/fixflow-explorer.md`, model pinned… | E52 (ledger L472, L99) "row §3: fixflow-explorer (project agent, .claud…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L103 | heading ## 4. The orchestration | E53 (ledger L473, L103) "heading §4: ## 4. The orchestration" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L119 | heading ### 4.0 W0 — owner pre-flight (before any agent spends a token) | E62 (ledger L482, L119) "heading §4.0: ### 4.0 W0 — owner pre-flight (be…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L121-125 | rule 1: Fleet data-preservation procedure (today). Technicians: do not open | E63 (ledger L483, L121-126) "item §4.0 item 1: Fleet data-preservation proce…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L126-134 | rule 2: Old hostname control. In the Railway dashboard: does | E64 (ledger L484, L127-134) "item §4.0 item 2: Old hostname control. In the …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L135-141 | rule 3: APK update compatibility. From EAS: the keystore fingerprint | E65 (ledger L485, L135-141) "item §4.0 item 3: APK update compatibility. Fro…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L142-144 | rule 4: Supabase: project status, the pause date, and the | E66 (ledger L486, L142-144) "item §4.0 item 4: Supabase: project status, the…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L145-147 | rule 5: Cloudflare R2: list `backups/db/` in the `job-media` bucket; | E67 (ledger L487, L145-147) "item §4.0 item 5: Cloudflare R2: list backups/d…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L148-149 | rule 6: Railway: project and billing state (deleted / lapsed | E68 (ledger L488, L148-149) "item §4.0 item 6: Railway: project and billing …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L150-151 | rule 7: Sentry (backend project, ingesting since 2026-08-03): last event | E69 (ledger L489, L150-151) "item §4.0 item 7: Sentry (backend project, inge…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L152 | rule 8: EAS: build list — commit hash, profile and | E70 (ledger L490, L152) "item §4.0 item 8: EAS: build list — commit hash…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L153-154 | rule 9: The workshop's actual coordinates and whether the manager | E71 (ledger L491, L153-154) "item §4.0 item 9: The workshop's actual coordin…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L155 | rule 10: Docker Desktop started on this machine (§8). | E72 (ledger L492, L155) "item §4.0 item 10: Docker Desktop started on th…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L160 | heading ### 4.1 Fable inline pre-flight (no agents) | E74 (ledger L494, L160) "heading §4.1: ### 4.1 Fable inline pre-flight (…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L174 | heading ### 4.2 W1 — `fixflow-discover` | E84 (ledger L504, L174) "heading §4.2: ### 4.2 W1 — fixflow-discover" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L178 | row: H-01 `extract-endpoints` | E85 (ledger L505, L178) "row §4.2: H-01 extract-endpoints haiku / medium" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L179 | row: H-02 `extract-config` | E86 (ledger L506, L179) "row §4.2: H-02 extract-config haiku / low" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L180 | row: H-03 `extract-mobile-constants` | E87 (ledger L507, L180) "row §4.2: H-03 extract-mobile-constants haiku /…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L181 | row: S-01a `map-mobile-background-js` | E88 (ledger L508, L181) "row §4.2: S-01a map-mobile-background-js sonnet…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L182 | row: S-01b `map-expo-native` | E89 (ledger L509, L182) "row §4.2: S-01b map-expo-native sonnet / medium" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L183 | row: S-03 `map-backend-location-truth` | E90 (ledger L510, L183) "row §4.2: S-03 map-backend-location-truth sonne…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L184 | row: S-04 `map-money-and-outbox` | E91 (ledger L511, L184) "row §4.2: S-04 map-money-and-outbox sonnet / me…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L185 | row: S-05 `map-web-and-ops` | E92 (ledger L512, L185) "row §4.2: S-05 map-web-and-ops sonnet / medium" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L186 | row: S-06 `reconcile-register` | E93 (ledger L513, L186) "row §4.2: S-06 reconcile-register sonnet / high" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L187 | row: S-07a `node-gates` | E94 (ledger L514, L187) "row §4.2: S-07a node-gates sonnet / medium (run…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L188 | row: S-07b `backend-gates` | E95 (ledger L515, L188) "row §4.2: S-07b backend-gates sonnet / medium (…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L189 | row: S-08 `dependency-and-secret-scan` | E96 (ledger L516, L189) "row §4.2: S-08 dependency-and-secret-scan haiku…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L190 | row: S-09 `latency-facts` | E97 (ledger L517, L190) "row §4.2: S-09 latency-facts sonnet / high" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L191 | row: R-01 `research-android-oem-background` | E98 (ledger L518, L191) "row §4.2: R-01 research-android-oem-background …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L192 | row: R-02 `research-odoo-api` | E99 (ledger L519, L192) "row §4.2: R-02 research-odoo-api sonnet / mediu…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L193 | row: R-03 `research-selfhost-stack` | E100 (ledger L520, L193) "row §4.2: R-03 research-selfhost-stack sonnet /…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L198 | heading ### 4.3 W1 script contract | E102 (ledger L522, L198) "heading §4.3: ### 4.3 W1 script contract" | superseded by harness-engineering (B9) |
| ORCHESTRATION-DESIGN-2026-10.md | L200-201 | bullet: Deterministic issue order and **stable, unique labels** (`H-01`, | E103 (ledger L523, L200-201) "item §4.3 bullet 1: Deterministic issue order a…" | superseded by harness-engineering (B9) |
| ORCHESTRATION-DESIGN-2026-10.md | L202-204 | bullet: Long agents (S-07a, S-07b, S-08) are issued first | E104 (ledger L524, L202-204) "item §4.3 bullet 2: Long agents (S-07a, S-07b, …" | superseded by harness-engineering (B9) |
| ORCHESTRATION-DESIGN-2026-10.md | L205-210 | bullet: Readers run in slices of **five** with a | E105 (ledger L525, L205-210) "item §4.3 bullet 3: Readers run in slices of fi…" | superseded by harness-engineering (B9) |
| ORCHESTRATION-DESIGN-2026-10.md | L211-212 | bullet: Every `run()` resolves to a value or `null` | E106 (ledger L526, L211-212) "item §4.3 bullet 4: Every run() resolves to a v…" | superseded by harness-engineering (B9) |
| ORCHESTRATION-DESIGN-2026-10.md | L213-216 | bullet: Return contract: `{ results: {id → object}, missing: | E107 (ledger L527, L213-216) "item §4.3 bullet 5: Return contract: { results:…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L217-219 | bullet: Output discipline: command agents redirect `npm`/`pytest`/`docker` output to | E108 (ledger L528, L217-219) "item §4.3 bullet 6: Output discipline: command …" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L254 | heading ### 4.4 G1 — the first Fable gate | E116 (ledger L536, L254) "heading §4.4: ### 4.4 G1 — the first Fable gate" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L256-262 | rule 1: Branch on the recovery case from W0: (a) | E117 (ledger L537, L256-262) "item §4.4 item 1: Branch on the recovery case f…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L263-264 | rule 2: Each hypothesis moved to SETTLED / weakened / | E118 (ledger L538, L263-264) "item §4.4 item 2: Each hypothesis moved to SETT…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L265-266 | rule 3: Demote, never delete: a `FIXED` from S-06 rewrites | E119 (ledger L539, L265-266) "item §4.4 item 3: Demote, never delete: a FIXED…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L267-268 | rule 4: The W2 briefs, one paragraph each, naming files, | E120 (ledger L540, L267-268) "item §4.4 item 4: The W2 briefs, one paragraph …" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L269-270 | rule 5: The owner-decision form that gates O-07 and O-08 | E121 (ledger L541, L269-270) "item §4.4 item 5: The owner-decision form that …" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L271-272 | rule 6: Reading budget: G1 reads results by id from | E122 (ledger L542, L271-272) "item §4.4 item 6: Reading budget: G1 reads resu…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L274 | paragraph lead-in: Owner-decision form (issued at G1): | E123 (ledger L543, L274) "heading §4.4: Owner-decision form (issued at G1…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L278 | row: Odoo (O-07) | E124 (ledger L544, L278) "row §4.4 form: Odoo (O-07) Does the org exist; …" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L279 | row: Self-host (O-08) | E125 (ledger L545, L279) "row §4.4 form: Self-host (O-08) Where the box p…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L287 | heading ### 4.5 W2 — `fixflow-deep-dive` | E127 (ledger L547, L287) "heading §4.5: ### 4.5 W2 — fixflow-deep-dive" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L299 | row: O-01 `geofence-end-to-end` | E129 (ledger L549, L299) "row §4.5: O-01 geofence-end-to-end opus / xhigh" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L300 | row: O-03 `offline-sync-correctness` | E130 (ledger L550, L300) "row §4.5: O-03 offline-sync-correctness opus / …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L301 | row: O-04 `backend-location-truth` | E131 (ledger L551, L301) "row §4.5: O-04 backend-location-truth opus / hi…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L302 | row: O-05 `security-external-attacker` | E132 (ledger L552, L302) "row §4.5: O-05 security-external-attacker opus …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L303 | row: O-06 `security-insider-and-operator` | E133 (ledger L553, L303) "row §4.5: O-06 security-insider-and-operator op…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L304 | row: O-07 `odoo-pakka-khata-design` | E134 (ledger L554, L304) "row §4.5: O-07 odoo-pakka-khata-design opus / h…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L305 | row: O-08 `selfhost-architecture-draft` | E135 (ledger L555, L305) "row §4.5: O-08 selfhost-architecture-draft sonn…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L306 | row: O-10 `fleet-drain-protocol` | E136 (ledger L556, L306) "row §4.5: O-10 fleet-drain-protocol opus / high…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L313 | heading ### 4.6 Verification policy | E138 (ledger L558, L313) "heading §4.6: ### 4.6 Verification policy" | superseded by harness-engineering (B2; OS C2) |
| ORCHESTRATION-DESIGN-2026-10.md | L315-320 | rule 1: Citation check — Sonnet / high, one per | E139 (ledger L559, L315-320) "item §4.6 item 1: Citation check — Sonnet / hig…" | superseded by harness-engineering (B2; OS C2) |
| ORCHESTRATION-DESIGN-2026-10.md | L321-331 | rule 2: Fresh-context skeptic — Opus / xhigh, one per | E140 (ledger L560, L321-331) "item §4.6 item 2: Fresh-context skeptic — Opus …" | superseded by harness-engineering (B2, B4; OS C2, C4) |
| ORCHESTRATION-DESIGN-2026-10.md | L332-334 | rule 3: Web re-check — Sonnet / medium, one agent: | E141 (ledger L561, L332-334) "item §4.6 item 3: Web re-check — Sonnet / mediu…" | superseded by harness-engineering (B2; OS C2) |
| ORCHESTRATION-DESIGN-2026-10.md | L335 | rule 4: No materiality skeptic: severity is re-set by Fable | E142 (ledger L562, L335) "item §4.6 item 4: No materiality skeptic: sever…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L336-339 | rule 5: Three buckets at G2, derived in the script | E143 (ledger L563, L336-339) "item §4.6 item 5: Three buckets at G2, derived …" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L340-341 | rule 6: The W2 script uses the same breaker/retry shape | E144 (ledger L564, L340-341) "item §4.6 item 6: The W2 script uses the same b…" | superseded by harness-engineering (B9) |
| ORCHESTRATION-DESIGN-2026-10.md | L343 | heading ### 4.7 G2 — the second Fable gate | E145 (ledger L565, L343) "heading §4.7: ### 4.7 G2 — the second Fable gate" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L345-346 | rule 1: The verified register: every surviving claim with its | E146 (ledger L566, L345-346) "item §4.7 item 1: The verified register: every …" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L347-349 | rule 1b: The open-risks list: every `UNVERIFIABLE`, over-cap or dead-citation | E147 (ledger L567, L347-349) "item §4.7 item 1b: The open-risks list: every U…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L350-353 | rule 2: Three decisions, each with the evidence that forced | E148 (ledger L568, L350-353) "item §4.7 item 2: Three decisions, each with th…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L354-355 | rule 3: The conflicts the orchestrator adjudicated and why, written | E149 (ledger L569, L354-355) "item §4.7 item 3: The conflicts the orchestrato…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L361 | heading ## 5. Shared contracts every brief uses | E151 (ledger L571, L361) "heading §5: ## 5. Shared contracts every brief …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L363 | heading ### 5.1 The CONTEXT block (prepended verbatim to every subagent prompt) | E152 (ledger L572, L363) "heading §5.1: ### 5.1 The CONTEXT block (prepen…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L388 | heading ### 5.2 Output schemas (JSON Schema; object root, required ⊆ properties) | E161 (ledger L581, L388) "heading §5.2: ### 5.2 Output schemas (JSON Sche…" | superseded by harness-engineering (B5; OS C5) |
| ORCHESTRATION-DESIGN-2026-10.md | L526 | heading ### 5.3 Briefing and reading rules | E175 (ledger L595, L526) "heading §5.3: ### 5.3 Briefing and reading rules" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L528-530 | bullet: A brief names the **goal, the files, the | E176 (ledger L596, L528-530) "item §5.3 bullet 1: A brief names the goal, the…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L531-539 | bullet: Analysts: (a) **start** from the files named in | E177 (ledger L597, L531-539) "item §5.3 bullet 2: Analysts: (a) (b) (c) (d) (…"; E178 (ledger L598, L531-534) "item §5.3 bullet 2(a): (a) start from the files…"; E179 (ledger L599, L534-535) "item §5.3 bullet 2(b): (b) never read a file ov…"; E180 (ledger L600, L535-538) "item §5.3 bullet 2(c): (c) a map fact with sour…"; E181 (ledger L601, L538-539) "item §5.3 bullet 2(d): (d) take args.settled as…"; E182 (ledger L602, L539) "item §5.3 bullet 2(e): (e) no npm, docker or gi…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L540-542 | bullet lead-in: Code on `main` yields candidates; device evidence yields conclusions. | E183 (ledger L603, L540-542) "item §5.3 bullet 3: Code on main yields candida…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L543 | bullet: Skeptics get the claim, its evidence and its | E184 (ledger L604, L543) "item §5.3 bullet 4: Skeptics get the claim, its…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L544 | bullet: Mappers return constants, lines and names; the `hypotheses` | E185 (ledger L605, L544) "item §5.3 bullet 5: Mappers return constants, l…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L545 | bullet: Every agent is told the *scope* and the | E186 (ledger L606, L545) "item §5.3 bullet 6: Every agent is told the sco…" | superseded by harness-engineering (B10) |
| ORCHESTRATION-DESIGN-2026-10.md | L549 | heading ## 6. Why this shape and not a fixed pipeline | E187 (ledger L607, L549) "heading §6: ## 6. Why this shape and not a fixe…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L551-555 | bullet lead-in: The expensive thinking goes where evidence is thin. | E188 (ledger L608, L551-555) "item §6 bullet 1: The expensive thinking goes w…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L556-558 | bullet lead-in: Discovery is cheap because it is judgement-free and schema-bounded. | E189 (ledger L609, L556-558) "item §6 bullet 2: Discovery is cheap because it…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L559-561 | bullet lead-in: Verification is bought where it moves the plan | E190 (ledger L610, L559-561) "item §6 bullet 3: Verification is bought where …" | superseded by harness-engineering (B2; OS C2) |
| ORCHESTRATION-DESIGN-2026-10.md | L562-563 | bullet lead-in: Two Fable gates instead of a synthesis agent | E191 (ledger L611, L562-563) "item §6 bullet 4: Two Fable gates instead of a …" | superseded by harness-engineering (B1; OS C1) |
| ORCHESTRATION-DESIGN-2026-10.md | L564-566 | bullet lead-in: Owner decisions gate the design agents. | E192 (ledger L612, L564-566) "item §6 bullet 5: Owner decisions gate the desi…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L567-570 | bullet lead-in: Verification is skeptical about promotion, not about existence. | E193 (ledger L613, L567-570) "item §6 bullet 6: Verification is skeptical abo…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L574 | heading ## 7. Cost envelope (order of magnitude, before skills) | E194 (ledger L614, L574) "heading §7: ## 7. Cost envelope (order of magni…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L578 | row: W1 | E195 (ledger L615, L578) "row §7: W1 16 agents 4 haiku · 9 sonnet-medium/…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L579 | row: W2 analysts | E196 (ledger L616, L579) "row §7: W2 analysts 8 agents 1 opus-xhigh (O-01…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L580 | row: W2 verification | E197 (ledger L617, L580) "row §7: W2 verification ≤ 8 Sonnet citation che…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L581 | row: Fable gates | E198 (ledger L618, L581) "row §7: Fable gates 0 agents main session" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L591 | heading ## 8. Harness and machine constraints the scripts must respect | E200 (ledger L620, L591) "heading §8: ## 8. Harness and machine constrain…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L593-595 | bullet lead-in: Docker engine must be up before W1 launches | E201 (ledger L621, L593-595) "item §8 bullet 1: Docker engine must be up befo…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L596-597 | bullet lead-in: Node parity: | E202 (ledger L622, L596-597) "item §8 bullet 2: Node parity: CI pins Node 22,…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L598-602 | bullet lead-in: Never run `expo prebuild` or `expo run:android` in `technician-app/`. | E203 (ledger L623, L598-602) "item §8 bullet 3: Never run expo prebuild or ex…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L603-607 | bullet lead-in: Expo sources | E204 (ledger L624, L603-607) "item §8 bullet 4: Expo sources live at C:\Users…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L608-613 | bullet lead-in: Web research: | E205 (ledger L625, L608-613) "item §8 bullet 5: Web research: load WebSearch/…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L614-617 | bullet lead-in: Postgres majors: | E206 (ledger L626, L614-617) "item §8 bullet 6: Postgres majors: prod is 17 (…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L618-623 | bullet lead-in: Command agents: | E207 (ledger L627, L618-623) "item §8 bullet 7: Command agents: per-command t…" | superseded by harness-engineering (B3; OS C3) |
| ORCHESTRATION-DESIGN-2026-10.md | L624-625 | bullet lead-in: Open ranges, no lockfile | E208 (ledger L628, L624-625) "item §8 bullet 8: Open ranges, no lockfile in b…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L626-627 | bullet lead-in: `.claude/agents/` | E209 (ledger L629, L626-627) "item §8 bullet 9: .claude/agents/ holds only fi…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L628 | bullet: Nothing here touches production. Q2 is W0. | E210 (ledger L630, L628) "item §8 bullet 10: Nothing here touches product…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L630 | heading ### Appendix A — backend gates recipe (S-07b, Git Bash; pass the script inline, never a mounted `.sh`) | E211 (ledger L631, L630) "heading App A: ### Appendix A — backend gates r…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L675 | heading ### Appendix B — fixed read-only query set for a restored dump (S-07b, run with `psql` inside the Appendix C container) | E229 (ledger L649, L675) "heading App B: ### Appendix B — fixed read-only…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L695 | heading ### Appendix C — restore stack for a prod dump (S-07b; separate from the test DB; Postgres 17) | E240 (ledger L660, L695) "heading App C: ### Appendix C — restore stack f…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L722 | heading ## 9. Skills that would make these agents materially better (for the owner to source) | E252 (ledger L672, L722) "heading §9: ## 9. Skills that would make these …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L731 | row: **1** | E254 (ledger L674, L731) "row §9: 1 Android background execution for Expo…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L732 | row: **1** | E255 (ledger L675, L732) "row §9: 1 Android field debugging protocol" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L733 | row: **1** | E256 (ledger L676, L733) "row §9: 1 Supabase / Railway / Cloudflare R2 re…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L734 | row: **1** | E257 (ledger L677, L734) "row §9: 1 Odoo external API and accounting impo…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L735 | row: **2** | E258 (ledger L678, L735) "row §9: 2 Offline-first sync review" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L736 | row: **2** | E259 (ledger L679, L736) "row §9: 2 FastAPI + async SQLAlchemy + Alembic …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L737 | row: **2** | E260 (ledger L680, L737) "row §9: 2 Application security review (ASVS-sty…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L738 | row: **2** | E261 (ledger L681, L738) "row §9: 2 Self-hosting / homelab operations" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L739 | row: **3** | E262 (ledger L682, L739) "row §9: 3 EAS / Expo build and release" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L740 | row: **3** | E263 (ledger L683, L740) "row §9: 3 Device-level E2E for React Native (Ma…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L741 | row: **3** | E264 (ledger L684, L741) "row §9: 3 Pakistan small-business accounting co…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L742 | row: **project** | E265 (ledger L685, L742) "row §9: project FixFlow orchestration skill (wr…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L743 | row: **project** | E266 (ledger L686, L743) "row §9: project FixFlow repo conventions" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L750 | heading ## 10. Deliberately not in this document | E268 (ledger L688, L750) "heading §10: ## 10. Deliberately not in this do…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L752-755 | bullet: The phased plan and its one-session-per-phase sizing (designed | E269 (ledger L689, L752-755) "item §10 bullet 1: The phased plan and its one-…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L756-757 | bullet: Per-phase implementation recipes (Sonnet implements well-specified fixes; Opus | E270 (ledger L690, L756-757) "item §10 bullet 2: Per-phase implementation rec…" | adapted |
| ORCHESTRATION-DESIGN-2026-10.md | L758 | bullet: Any production action. | E271 (ledger L691, L758) "item §10 bullet 3: Any production action." | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L762 | heading ## 11. Change log | E272 (ledger L692, L762) "heading §11: ## 11. Change log" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L764 | heading ### v3 (2026-10-31) — after the second external review | E273 (ledger L693, L764) "heading §11 v3: ### v3 (2026-10-31) — after the…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L766 | paragraph lead-in: Accepted, with the code facts that confirmed them: | E274 (ledger L694, L766) "item §11 v3: Accepted, with the code facts that…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L768-775 | bullet lead-in: Data preservation is a procedure, not a notice. | E275 (ledger L695, L768-775) "item §11 v3 accepted 1: Data preservation is a …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L776-778 | bullet lead-in: Phone-recovery compatibility | E276 (ledger L696, L776-778) "item §11 v3 accepted 2: Phone-recovery compatib…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L779-783 | bullet lead-in: Verification buckets. | E277 (ledger L697, L779-783) "item §11 v3 accepted 3: Verification buckets. U…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L784-786 | bullet lead-in: Script bookkeeping: | E278 (ledger L698, L784-786) "item §11 v3 accepted 4: Script bookkeeping: not…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L787-789 | bullet lead-in: Gate recipe: | E279 (ledger L699, L787-789) "item §11 v3 accepted 5: Gate recipe: per-gate l…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L790-791 | bullet lead-in: Dump inspection: | E280 (ledger L700, L790-792) "item §11 v3 accepted 6: Dump inspection: a sepa…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L792-796 | bullet lead-in: Evidence rules: | E281 (ledger L701, L793-796) "item §11 v3 accepted 7: Evidence rules: one-hop…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L797-798 | bullet lead-in: Secret handling: | E282 (ledger L702, L797-798) "item §11 v3 accepted 8: Secret handling: the sc…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L799-802 | bullet: Reporting caps removed from analysts (a `backlog` field | E283 (ledger L703, L799-802) "item §11 v3 accepted 9: Reporting caps removed …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L804 | paragraph lead-in: Narrowed or rejected, with reasons: | E284 (ledger L704, L804) "item §11 v3: Narrowed or rejected, with reasons…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L806-810 | bullet: "Background tasks keep syncing, so not opening the | E285 (ledger L705, L806-810) "item §11 v3 narrowed 1: "Background tasks keep …" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L811-813 | bullet: "Default-refute creates false negatives" — *accepted in mechanism, | E286 (ledger L706, L811-813) "item §11 v3 narrowed 2: "Default-refute creates…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L814-815 | bullet: "Six findings per analyst hides omissions" — *accepted*, | E287 (ledger L707, L814-815) "item §11 v3 narrowed 3: "Six findings per analy…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L817 | heading ### v2 (2026-10-31) — after three Opus critics and the first external review | E288 (ledger L708, L817) "heading §11 v2: ### v2 (2026-10-31) — after thr…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L819 | bullet lead-in: W0 added | E289 (ledger L709, L819) "item §11 v2 bullet 1: W0 added (owner pre-fligh…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L820 | bullet: H7 corrected: the edge 404 is a *definitive* | E290 (ledger L710, L820) "item §11 v2 bullet 2: H7 corrected: the edge 40…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L821 | bullet: O-01/O-02 merged into one `xhigh` analyst with the | E291 (ledger L711, L821) "item §11 v2 bullet 3: O-01/O-02 merged into one…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L822 | bullet: Verification restructured: Sonnet citation check over all claims | E292 (ledger L712, L822) "item §11 v2 bullet 4: Verification restructured…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L823 | bullet: Haiku extractors got typed schemas (`additionalProperties:false`) and medium | E293 (ledger L713, L823) "item §11 v2 bullet 5: Haiku extractors got type…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L824 | bullet: Script contract added (stable labels, slices of five, | E294 (ledger L714, L824) "item §11 v2 bullet 6: Script contract added (st…" | omitted |
| ORCHESTRATION-DESIGN-2026-10.md | L825 | bullet: Machine facts corrected: Docker engine down; Expo sources | E295 (ledger L715, L825) "item §11 v2 bullet 7: Machine facts corrected: …" | omitted |

## Part 2: SHIP-PLAN-2026-11.md (L1-116 full; L117-1559 headings and flagged lines; L1561-2120 full)

| source file | line range | item (heading text / rule number + first ~8 words / table row label) | ledger row(s) naming it | ledger status word on that row |
|---|---|---|---|---|
| SHIP-PLAN-2026-11.md | L1 | heading # FixFlow ship plan — phases sized to one session each (v9, 2026-11-13: v8 + §7 parallel lanes) | S1 (ledger L721, L1) "heading FixFlow: H1 FixFlow ship plan — phases …" | omitted |
| SHIP-PLAN-2026-11.md | L3-13 | paragraph lead-in: Status: v9 — v8 plus the parallel-execution amendment (§7); P0a is still owed. | S2 (ledger L722, L3-22) "item FixFlow: lead **Status: v9 — v8 plus the p…" | omitted |
| SHIP-PLAN-2026-11.md | L24 | heading ## 0. How to read and run this plan | S3 (ledger L723, L24) "heading §0: H2 0. How to read and run this plan" | adapted |
| SHIP-PLAN-2026-11.md | L26-30 | bullet lead-in: Sessions. | S4 (ledger L724, L26-30) "item §0: **Sessions.** One phase per session. A…" | adapted |
| SHIP-PLAN-2026-11.md | L31-46 | bullet lead-in: Resume. | S5 (ledger L725, L31-46) "item §0: **Resume.** A code phase opens a **dra…" | superseded by harness-engineering (B11) |
| SHIP-PLAN-2026-11.md | L47-56 | bullet lead-in: Routing (design doc §3). | S6 (ledger L726, L47-56) "item §0: **Routing (design doc §3).** Opus owns…" | adapted |
| SHIP-PLAN-2026-11.md | L57-60 | bullet lead-in: Gates. | S7 (ledger L727, L57-60) "item §0: **Gates.** Backend gates run in Docker…" | adapted |
| SHIP-PLAN-2026-11.md | L61-84 | bullet lead-in: Merge is not deploy — the drain image and the deploy train. | S8 (ledger L728, L61-84) "item §0: **Merge is not deploy — the drain image" | omitted |
| SHIP-PLAN-2026-11.md | L85-88 | bullet lead-in: Migrations | S9 (ledger L729, L85-88) "item §0: **Migrations** take the next free slot…" | omitted |
| SHIP-PLAN-2026-11.md | L89-91 | bullet lead-in: Retired phones. | S10 (ledger L730, L89-91) "item §0: **Retired phones.** A roster phone tha…" | omitted |
| SHIP-PLAN-2026-11.md | L93 | paragraph lead-in: Standing rules: | S11 (ledger L731, L93) "item §0: lead **Standing rules:**" | omitted |
| SHIP-PLAN-2026-11.md | L95-98 | rule 1: Nothing ships to a phone before the drain | S12 (ledger L732, L95-98) "item §0: #1 Nothing ships to a phone before the…" | omitted |
| SHIP-PLAN-2026-11.md | L99 | rule 2: No field-reliability claim without device evidence from the | S13 (ledger L733, L99) "item §0: #2 No field-reliability claim without …" | adapted |
| SHIP-PLAN-2026-11.md | L100-101 | rule 3: The drain image is the `drain-image` tag (or | S14 (ledger L734, L100-101) "item §0: #3 The **drain image** is the `drain-i…" | omitted |
| SHIP-PLAN-2026-11.md | L102-104 | rule 4: The dispatcher stays OFF. The cursor is re-seeded | S15 (ledger L735, L102-104) "item §0: #4 The dispatcher stays OFF. The curso…" | omitted |
| SHIP-PLAN-2026-11.md | L105-110 | rule 5: The old Railway hostname: K=yes → it may | S16 (ledger L736, L105-110) "item §0: #5 The old Railway hostname: K=yes → i…" | omitted |
| SHIP-PLAN-2026-11.md | L111-113 | rule 6: Technicians are "released" only by the written release | S17 (ledger L737, L111-113) "item §0: #6 Technicians are "released" only by …" | omitted |
| SHIP-PLAN-2026-11.md | L114-115 | rule 7: Money stays in integer minor units; no money | S18 (ledger L738, L114-115) "item §0: #7 Money stays in integer minor units;…" | omitted |
| SHIP-PLAN-2026-11.md | L117 | heading (headings-only range) ## 1. Milestones against the five goals | S284 (ledger L1004, L117-126) "heading §1: H2 1. Milestones against the five g…" | omitted |
| SHIP-PLAN-2026-11.md | L128 | heading (headings-only range) ## 2. Dependency order | S285 (ledger L1005, L128-166) "heading §2: H2 2. Dependency order" | omitted |
| SHIP-PLAN-2026-11.md | L168 | heading (headings-only range) ## 3. Phase checklist | S286 (ledger L1006, L168-217) "heading §3: H2 3. Phase checklist" | omitted |
| SHIP-PLAN-2026-11.md | L219 | heading (headings-only range) ## P0a — Owner pre-flight (owner session, today) | S287 (ledger L1007, L219-293) "heading P0a: H2 P0a — Owner pre-flight (owner s…" | omitted |
| SHIP-PLAN-2026-11.md | L293 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** None; a Sonnet chat can help read a dashboard. **Resume.** The file." | flag (ledger L1067, L293) "P0a: **Workflow.** None; a Sonnet chat can help…" | omitted |
| SHIP-PLAN-2026-11.md | L295 | heading (headings-only range) ## P0b — Procurement: domain, box or VPS, ISP, UPS (owner-run, dated) | S288 (ledger L1008, L295-315) "heading P0b: H2 P0b — Procurement: domain, box …" | omitted |
| SHIP-PLAN-2026-11.md | L317 | heading (headings-only range) ## P1 — Backend first-boot gate, PIN policy, origin marker, deep-health exposure, legacy verifier (backend; one PR; migration-free) | S289 (ledger L1009, L317-382) "heading P1: H2 P1 — Backend first-boot gate, PI…" | omitted |
| SHIP-PLAN-2026-11.md | L324-327 | PROCESS-RULE LINE (session rule: first-act cold-resume trial by a fresh Sonnet agent): "`docs/program/evidence/resume-trial-P1/expected.json` and commits it, then dispatches a fresh" | flag (ledger L1068, L324) "P1: `docs/program/evidence/resume-trial-P1/expe…"; flag (ledger L1069, L325) "P1: Sonnet agent given only the repository and …" | omitted |
| SHIP-PLAN-2026-11.md | L373 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Backend gates green in Docker and CI; `curl -i` on an unknown path shows the" | flag (ledger L1070, L373) "P1: **Done when.** Backend gates green in Docke…" | omitted |
| SHIP-PLAN-2026-11.md | L376-377 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus implements; Sonnet writes tests from this list; Opus reviewer with the G2 §1.1" | flag (ledger L1071, L376) "P1: **Workflow.** Opus implements; Sonnet write…" | adapted |
| SHIP-PLAN-2026-11.md | L384 | heading (headings-only range) ## P2a — Offline engine honesty (mobile code; one PR; no build) | S290 (ledger L1010, L384-419) "heading P2a: H2 P2a — Offline engine honesty (m…" | omitted |
| SHIP-PLAN-2026-11.md | L413 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** `npm run typecheck && npm test` green; CI green." | folded into: S290 (ledger L1010, L384-419) "heading P2a: H2 P2a — Offline engine honesty (m…" | omitted |
| SHIP-PLAN-2026-11.md | L414 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus implements; Sonnet tests from the design's list; Opus reviewer briefed with" | flag (ledger L1073, L414) "P2a: **Workflow.** Opus implements; Sonnet test…" | adapted |
| SHIP-PLAN-2026-11.md | L418 | PROCESS-RULE LINE (session rule: draft PR checklist resume): "**Resume.** Branch `fix/mobile-engine-honesty`; draft PR checklist." | flag (ledger L1075, L418) "P2a: **Resume.** Branch `fix/mobile-engine-hone…" | omitted |
| SHIP-PLAN-2026-11.md | L421 | heading (headings-only range) ## P2b-1 — Drain tooling and fleet profile (mobile code; one PR; no build) | S291 (ledger L1011, L421-456) "heading P2b-1: H2 P2b-1 — Drain tooling and fle…" | omitted |
| SHIP-PLAN-2026-11.md | L450 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Mobile gates green; `expo export --platform android` + `grep -a` of the bundle" | flag (ledger L1076, L450) "P2b-1: **Done when.** Mobile gates green; `expo…" | omitted |
| SHIP-PLAN-2026-11.md | L453-454 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus for the manifest gate, un-park ordering, retry advice, pending-media; Sonnet" | flag (ledger L1077, L453) "P2b-1: **Workflow.** Opus for the manifest gate…"; flag (ledger L1078, L454) "P2b-1: for screens and banner; Opus reviewer br…" | adapted |
| SHIP-PLAN-2026-11.md | L458 | heading (headings-only range) ## P2b-2 — Drain audit script (backend code; one PR; migration-free) | S292 (ledger L1012, L458-479) "heading P2b-2: H2 P2b-2 — Drain audit script (b…" | omitted |
| SHIP-PLAN-2026-11.md | L475 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Backend gates green (pytest against a fixture manifest and a seeded DB, incl. the" | flag (ledger L1079, L475) "P2b-2: **Done when.** Backend gates green (pyte…" | omitted |
| SHIP-PLAN-2026-11.md | L478 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus (matching rules halt the fleet on a mismatch); Opus reviewer. **Size.** Medium." | flag (ledger L1080, L478) "P2b-2: **Workflow.** Opus (matching rules halt …" | adapted |
| SHIP-PLAN-2026-11.md | L481 | heading (headings-only range) ## P2c — Fleet APK v1: build, signature, install proof (EAS + one spare phone; both K branches) | S293 (ledger L1013, L481-497) "heading P2c: H2 P2c — Fleet APK v1: build, sign…" | omitted |
| SHIP-PLAN-2026-11.md | L499 | heading (headings-only range) ## P3a — Self-host repository changes (code; one PR; migration-free) | S294 (ledger L1014, L499-582) "heading P3a: H2 P3a — Self-host repository chan…" | omitted |
| SHIP-PLAN-2026-11.md | L574 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Gates and CI green; local smoke green; runbook steps numbered." | flag (ledger L1081, L574) "P3a: **Done when.** Gates and CI green; local s…" | omitted |
| SHIP-PLAN-2026-11.md | L575 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Sonnet drafts configs and runbook from O-08; Opus reviews compose, restore order," | flag (ledger L1082, L575) "P3a: **Workflow.** Sonnet drafts configs and ru…" | adapted |
| SHIP-PLAN-2026-11.md | L578 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**P3a-2** (Entry: P3a merged; Done: stub tests + CI green). P3a-2 does **not** affect the" | folded into: S294 (ledger L1014, L499-582) "heading P3a: H2 P3a — Self-host repository chan…" | omitted |
| SHIP-PLAN-2026-11.md | L584 | heading (headings-only range) ## P3b — Host ready, restore, PIN rotation (owner session at the host: VPS by default, HR-A3) | S295 (ledger L1015, L584-613) "heading P3b: H2 P3b — Host ready, restore, PIN …" | omitted |
| SHIP-PLAN-2026-11.md | L615 | heading (headings-only range) ## P3c — Pre-cutover verification (owner session + session; route stays closed) | S296 (ledger L1016, L615-656) "heading P3c: H2 P3c — Pre-cutover verification …" | omitted |
| SHIP-PLAN-2026-11.md | L655 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** The session guides; Opus reviews the XFF/stopped-tunnel results against P7b-1." | flag (ledger L1084, L655) "P3c: **Workflow.** The session guides; Opus rev…" | adapted |
| SHIP-PLAN-2026-11.md | L658 | heading (headings-only range) ## P12a — Web payment idempotency fix (web; one small PR; before P4a) | S297 (ledger L1017, L658-667) "heading P12a: H2 P12a — Web payment idempotency…" | omitted |
| SHIP-PLAN-2026-11.md | L666 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "on `release/drain-web` (= `release/drain` + this commit) and deployed (web-only). **Workflow.**" | folded into: S297 (ledger L1017, L658-667) "heading P12a: H2 P12a — Web payment idempotency…" | omitted |
| SHIP-PLAN-2026-11.md | L669 | heading (headings-only range) ## P4a (×n until passed) — Pilot drain (operations; one session; one phone) | S298 (ledger L1018, L669-710) "heading P4a (×n until passed): H2 P4a (×n until…" | omitted |
| SHIP-PLAN-2026-11.md | L704 | PROCESS-RULE LINE (commit rule: server-side fix cherry-picked onto release/drain): "R7); a server-side fix is cherry-picked onto `release/drain` and re-tagged (rule 3); an APK-side" | flag (ledger L1085, L704) "P4a: R7); a server-side fix is cherry-picked on…" | omitted |
| SHIP-PLAN-2026-11.md | L710 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** The session guides; Sonnet tabulates logcat. **Resume.** The Pilot table." | flag (ledger L1086, L710) "P4a: **Workflow.** The session guides; Sonnet t…" | adapted |
| SHIP-PLAN-2026-11.md | L712 | heading (headings-only range) ## P4b (×n) — Fleet drain, one session per workshop visit | S299 (ledger L1019, L712-723) "heading P4b (×n): H2 P4b (×n) — Fleet drain, on…" | omitted |
| SHIP-PLAN-2026-11.md | L725 | heading (headings-only range) ## P4c — Window close, ceilings, re-seed, deploy train (owner + session; one session) | S300 (ledger L1020, L725-747) "heading P4c: H2 P4c — Window close, ceilings, r…" | omitted |
| SHIP-PLAN-2026-11.md | L749 | heading (headings-only range) ## P4r (×n) — Late re-open, one session per late phone | S301 (ledger L1021, L749-765) "heading P4r (×n): H2 P4r (×n) — Late re-open, o…" | omitted |
| SHIP-PLAN-2026-11.md | L767 | heading (headings-only range) ## P5-spike — Commercial background-location SDK spike (spare phone; debug build; one session) — or "declined" in §4 | S302 (ledger L1022, L767-785) "heading P5-spike: H2 P5-spike — Commercial back…" | omitted |
| SHIP-PLAN-2026-11.md | L784 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Owner inputs.** The spare phone; the licence quote. **Workflow.** Opus builds; the session" | flag (ledger L1087, L784) "P5-spike: **Owner inputs.** The spare phone; th…" | adapted |
| SHIP-PLAN-2026-11.md | L787 | heading (headings-only range) ## P5a — Geofence and sampler fixes (mobile code; one PR) + compile gate | S303 (ledger L1023, L787-835) "heading P5a: H2 P5a — Geofence and sampler fixe…" | omitted |
| SHIP-PLAN-2026-11.md | L831 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Mobile gates and CI green; **`eas build --profile fleet` compiles** (id recorded," | folded into: S303 (ledger L1023, L787-835) "heading P5a: H2 P5a — Geofence and sampler fixe…" | omitted |
| SHIP-PLAN-2026-11.md | L833 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus implements; Sonnet tests; Opus reviewer with CLAUDE.md's location invariants." | flag (ledger L1088, L833) "P5a: **Workflow.** Opus implements; Sonnet test…" | adapted |
| SHIP-PLAN-2026-11.md | L837 | heading (headings-only range) ## P5b-1 — Permissions, OEM onboarding, remaining patches, typed-id login (mobile code; one PR) | S304 (ledger L1024, L837-854) "heading P5b-1: H2 P5b-1 — Permissions, OEM onbo…" | omitted |
| SHIP-PLAN-2026-11.md | L850 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Mobile gates and CI green; **`eas build --profile fleet` compiles** (id recorded," | folded into: S304 (ledger L1024, L837-854) "heading P5b-1: H2 P5b-1 — Permissions, OEM onbo…" | omitted |
| SHIP-PLAN-2026-11.md | L853 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus for native patches and login; Sonnet for screens; Opus reviewer." | flag (ledger L1089, L853) "P5b-1: **Workflow.** Opus for native patches an…" | adapted |
| SHIP-PLAN-2026-11.md | L856 | heading (headings-only range) ## P5b-2 — Shift reminder, boundary rules, APK-side fields (mobile code; one PR) + v2 build | S305 (ledger L1025, L856-876) "heading P5b-2: H2 P5b-2 — Shift reminder, bound…" | omitted |
| SHIP-PLAN-2026-11.md | L873 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Mobile gates and CI green; **fleet v2 build submitted and finished green**" | folded into: S305 (ledger L1025, L856-876) "heading P5b-2: H2 P5b-2 — Shift reminder, bound…" | omitted |
| SHIP-PLAN-2026-11.md | L875 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus for the reminder and the rules; Sonnet for screens; Opus reviewer." | flag (ledger L1090, L875) "P5b-2: **Workflow.** Opus for the reminder and …" | adapted |
| SHIP-PLAN-2026-11.md | L878 | heading (headings-only range) ## P5c — Pilot validation of v2 (pilot phone; one session) | S306 (ledger L1026, L878-895) "heading P5c: H2 P5c — Pilot validation of v2 (p…" | omitted |
| SHIP-PLAN-2026-11.md | L897 | heading (headings-only range) ## P5d-1a (×n) — Fleet install of v2, one session per workshop visit | S307 (ledger L1027, L897-906) "heading P5d-1a (×n): H2 P5d-1a (×n) — Fleet ins…" | omitted |
| SHIP-PLAN-2026-11.md | L908 | heading (headings-only range) ## P5d-1b (×n) — Per-OEM protocol runs (one session per one or two OEMs, within T0 + 48 h) | S308 (ledger L1028, L908-914) "heading P5d-1b (×n): H2 P5d-1b (×n) — Per-OEM p…" | omitted |
| SHIP-PLAN-2026-11.md | L916 | heading (headings-only range) ## P5d-2 — 48 h review (one session, at T0 + 48 h with every OEM row present) | S309 (ledger L1029, L916-929) "heading P5d-2: H2 P5d-2 — 48 h review (one sess…" | omitted |
| SHIP-PLAN-2026-11.md | L929 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Sonnet tabulates; the session judges." | flag (ledger L1091, L929) "P5d-2: **Workflow.** Sonnet tabulates; the sess…" | adapted |
| SHIP-PLAN-2026-11.md | L931 | heading (headings-only range) ## P6a — Attendance truth, migration-free (backend + small web; one PR) | S310 (ledger L1030, L931-956) "heading P6a: H2 P6a — Attendance truth, migrati…" | omitted |
| SHIP-PLAN-2026-11.md | L953 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Gates and CI green; the board shows `sampler_state` for a stopped sampler in a" | folded into: S310 (ledger L1030, L931-956) "heading P6a: H2 P6a — Attendance truth, migrati…" | omitted |
| SHIP-PLAN-2026-11.md | L955 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus for the rule and derivation; Sonnet web + tests; Opus reviewer." | flag (ledger L1092, L955) "P6a: **Workflow.** Opus for the rule and deriva…" | adapted |
| SHIP-PLAN-2026-11.md | L958 | heading (headings-only range) ## P6b-1 — Attendance migration: late flags, adjustments, payroll version and regeneration (backend; one PR; one migration) | S311 (ledger L1031, L958-977) "heading P6b-1: H2 P6b-1 — Attendance migration:…" | omitted |
| SHIP-PLAN-2026-11.md | L974 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Gates incl. `alembic check` and CI green; deployed per runbook R5; env/default" | folded into: S311 (ledger L1031, L958-977) "heading P6b-1: H2 P6b-1 — Attendance migration:…" | omitted |
| SHIP-PLAN-2026-11.md | L976 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus throughout. **Size.** Large. **Resume.** Branch `feat/attendance-truth-2`." | flag (ledger L1093, L976) "P6b-1: **Workflow.** Opus throughout. **Size.**…" | adapted |
| SHIP-PLAN-2026-11.md | L979 | heading (headings-only range) ## P6b-2 — Heartbeat index, sampler-health read, dispatcher guard, audit script (backend; one PR; one migration) | S312 (ledger L1032, L979-990) "heading P6b-2: H2 P6b-2 — Heartbeat index, samp…" | omitted |
| SHIP-PLAN-2026-11.md | L989 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Gates and CI green; deployed per runbook R5; the audit script run on the box and" | folded into: S312 (ledger L1032, L979-990) "heading P6b-2: H2 P6b-2 — Heartbeat index, samp…" | omitted |
| SHIP-PLAN-2026-11.md | L990 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "its output recorded. **Workflow.** Opus. **Size.** Medium. **Resume.** Branch `feat/attendance-trut…" | flag (ledger L1094, L990) "P6b-2: its output recorded. **Workflow.** Opus.…" | adapted |
| SHIP-PLAN-2026-11.md | L992 | heading (headings-only range) ## P7a — Authorization model and money guards (backend; one PR; migration-free) | S313 (ledger L1033, L992-1023) "heading P7a: H2 P7a — Authorization model and m…" | omitted |
| SHIP-PLAN-2026-11.md | L1021 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Gates and CI green; merged; deploy-train row added (or deployed, after `T_close`)." | folded into: S313 (ledger L1033, L992-1023) "heading P7a: H2 P7a — Authorization model and m…" | omitted |
| SHIP-PLAN-2026-11.md | L1022 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus; Sonnet tests; Opus reviewer hunting field flows the checks would break." | flag (ledger L1095, L1022) "P7a: **Workflow.** Opus; Sonnet tests; Opus rev…" | adapted |
| SHIP-PLAN-2026-11.md | L1025 | heading (headings-only range) ## P7b-1 — Login, lock and session hardening (backend + web login; one PR) | S314 (ledger L1034, L1025-1043) "heading P7b-1: H2 P7b-1 — Login, lock and sessi…" | omitted |
| SHIP-PLAN-2026-11.md | L1041 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Gates and CI green; deployed per runbook R5; setting on." | folded into: S314 (ledger L1034, L1025-1043) "heading P7b-1: H2 P7b-1 — Login, lock and sessi…" | omitted |
| SHIP-PLAN-2026-11.md | L1042 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus; Sonnet for the web login; Opus reviewer. **Size.** Medium." | flag (ledger L1096, L1042) "P7b-1: **Workflow.** Opus; Sonnet for the web l…" | adapted |
| SHIP-PLAN-2026-11.md | L1045 | heading (headings-only range) ## P7b-2 — Ops console, media, web dependencies, Cloudflare rules (ops-server + backend + web; one PR) | S315 (ledger L1035, L1045-1055) "heading P7b-2: H2 P7b-2 — Ops console, media, w…" | omitted |
| SHIP-PLAN-2026-11.md | L1052 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "Gates and CI green; backend part: merged; deploy-train row added (or deployed after `T_close`);" | folded into: S315 (ledger L1035, L1045-1055) "heading P7b-2: H2 P7b-2 — Ops console, media, w…" | omitted |
| SHIP-PLAN-2026-11.md | L1053 | PROCESS-RULE LINE (commit rule: web part cherry-picked as web-only): "the **web part rides the train** before `T_close` (or is cherry-picked as web-only onto" | flag (ledger L1097, L1053) "P7b-2: the **web part rides the train** before …" | omitted |
| SHIP-PLAN-2026-11.md | L1054 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "`release/drain-web`); the ops part may deploy any time. **Workflow.** Sonnet; Opus reviews media." | flag (ledger L1098, L1054) "P7b-2: `release/drain-web`); the ops part may d…" | adapted |
| SHIP-PLAN-2026-11.md | L1057 | heading (headings-only range) ## P8a — Money integrity 1 (backend; one PR; one migration) | S316 (ledger L1036, L1057-1070) "heading P8a: H2 P8a — Money integrity 1 (backen…" | omitted |
| SHIP-PLAN-2026-11.md | L1066 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Gates incl. `alembic check`, CI green (a test proves a void stamps `voided_by/at`" | folded into: S316 (ledger L1036, L1057-1070) "heading P8a: H2 P8a — Money integrity 1 (backen…" | omitted |
| SHIP-PLAN-2026-11.md | L1070 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus. **Resume.** Branch `feat/money-integrity-1`." | flag (ledger L1099, L1070) "P8a: **Workflow.** Opus. **Resume.** Branch `fe…" | adapted |
| SHIP-PLAN-2026-11.md | L1072 | heading (headings-only range) ## P8b — Money integrity 2 (backend; one PR; one migration) | S317 (ledger L1037, L1072-1097) "heading P8b: H2 P8b — Money integrity 2 (backen…" | omitted |
| SHIP-PLAN-2026-11.md | L1089 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Gates and CI green; merged; deploy-train row added (or deployed after `T_close`);" | folded into: S317 (ledger L1037, L1072-1097) "heading P8b: H2 P8b — Money integrity 2 (backen…" | omitted |
| SHIP-PLAN-2026-11.md | L1093 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus. **Size.** Large. If long, land revisions + chain first and open **P8b-2**" | flag (ledger L1100, L1093) "P8b: **Workflow.** Opus. **Size.** Large. If lo…" | adapted |
| SHIP-PLAN-2026-11.md | L1099 | heading (headings-only range) ## P9-0a — Week-export script (backend; one small PR; no deploy needed) | S318 (ledger L1038, L1099-1110) "heading P9-0a: H2 P9-0a — Week-export script (b…" | omitted |
| SHIP-PLAN-2026-11.md | L1108 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "CI green; a test proves the double-import keys are stable; merged (no deploy-train row: it is not" | folded into: S318 (ledger L1038, L1099-1110) "heading P9-0a: H2 P9-0a — Week-export script (b…" | omitted |
| SHIP-PLAN-2026-11.md | L1109 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "part of the image). **Workflow.** Opus (money-adjacent code, §0 routing); Opus reviewer." | flag (ledger L1101, L1109) "P9-0a: part of the image). **Workflow.** Opus (…" | adapted |
| SHIP-PLAN-2026-11.md | L1112 | heading (headings-only range) ## P9-0b — Odoo and books rehearsal (owner + accountant session; the decide-before-build gate) | S319 (ledger L1039, L1112-1136) "heading P9-0b: H2 P9-0b — Odoo and books rehear…" | omitted |
| SHIP-PLAN-2026-11.md | L1135 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Owner inputs.** Odoo access, the accountant's time. **Workflow.** The session guides." | folded into: S319 (ledger L1039, L1112-1136) "heading P9-0b: H2 P9-0b — Odoo and books rehear…" | omitted |
| SHIP-PLAN-2026-11.md | L1138 | heading (headings-only range) ## P9a-1 — Accounting slice 1: posting tables, triggers, decision API (backend; one PR; one migration) | S320 (ledger L1040, L1138-1156) "heading P9a-1: H2 P9a-1 — Accounting slice 1: p…" | omitted |
| SHIP-PLAN-2026-11.md | L1141 | PROCESS-RULE LINE (session rule: no fleet install session in flight (HR-A4)): "pass or P5e scoped) and no fleet install session in flight (HR-A4: the accounting chain never" | folded into: S320 (ledger L1040, L1138-1156) "heading P9a-1: H2 P9a-1 — Accounting slice 1: p…" | omitted |
| SHIP-PLAN-2026-11.md | L1153 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Gates and CI green; fixture postings approve/reject; `UPDATE posting` refused in" | flag (ledger L1102, L1153) "P9a-1: **Done when.** Gates and CI green; fixtu…" | omitted |
| SHIP-PLAN-2026-11.md | L1154-1155 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "real Postgres; merged; deploy-train row added (or deployed after `T_close`). **Workflow.** Opus;" | flag (ledger L1103, L1154) "P9a-1: real Postgres; merged; deploy-train row …" | adapted |
| SHIP-PLAN-2026-11.md | L1158 | heading (headings-only range) ## P9a-2 — Accounting slice 2: stager (backend; one PR) | S321 (ledger L1041, L1158-1168) "heading P9a-2: H2 P9a-2 — Accounting slice 2: s…" | omitted |
| SHIP-PLAN-2026-11.md | L1165 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "on an accrual decision only: accrual close stages an invoice. **Done when.** Gates and CI green; in…" | folded into: S321 (ledger L1041, L1158-1168) "heading P9a-2: H2 P9a-2 — Accounting slice 2: s…" | omitted |
| SHIP-PLAN-2026-11.md | L1167 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "merged; deploy-train row added (or deployed after `T_close`). **Workflow.** Opus." | flag (ledger L1104, L1167) "P9a-2: merged; deploy-train row added (or deplo…" | adapted |
| SHIP-PLAN-2026-11.md | L1170 | heading (headings-only range) ## P9b — Approval and reconciliation UI (web + backend read API; one PR) | S322 (ledger L1042, L1170-1179) "heading P9b: H2 P9b — Approval and reconciliati…" | omitted |
| SHIP-PLAN-2026-11.md | L1176 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "Gates green (a test approves a staged posting and the delta moves); merged; deploy-train row" | flag (ledger L1105, L1176) "P9b: Gates green (a test approves a staged post…" | omitted |
| SHIP-PLAN-2026-11.md | L1179 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "P10b's). **Workflow.** Opus endpoint; Sonnet pages. **Resume.** Branch `feat/accounting-ui`." | flag (ledger L1106, L1179) "P9b: P10b's). **Workflow.** Opus endpoint; Sonn…" | adapted |
| SHIP-PLAN-2026-11.md | L1181 | heading (headings-only range) ## P10a — CSV export, transport seam, exports page (backend + web; one PR) | S323 (ledger L1043, L1181-1192) "heading P10a: H2 P10a — CSV export, transport s…" | omitted |
| SHIP-PLAN-2026-11.md | L1190 | PROCESS-RULE LINE (gate rule: done only when gates and CI green): "**Done when.** Gates and CI green; golden-file test proves deterministic bytes; merged;" | folded into: S323 (ledger L1043, L1181-1192) "heading P10a: H2 P10a — CSV export, transport s…" | omitted |
| SHIP-PLAN-2026-11.md | L1192 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Opus; Sonnet runbook + page. **Resume.** Branch `feat/accounting-csv-export`." | flag (ledger L1107, L1192) "P10a: **Workflow.** Opus; Sonnet runbook + page…" | adapted |
| SHIP-PLAN-2026-11.md | L1194 | heading (headings-only range) ## P10b — Odoo import rehearsal (owner session) | S324 (ledger L1044, L1194-1200) "heading P10b: H2 P10b — Odoo import rehearsal (…" | omitted |
| SHIP-PLAN-2026-11.md | L1202 | heading (headings-only range) ## P11 — JSON-2 push adapter (optional; Custom plan only) | S325 (ledger L1045, L1202-1208) "heading P11: H2 P11 — JSON-2 push adapter (opti…" | omitted |
| SHIP-PLAN-2026-11.md | L1208 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "after `T_close`). **Workflow.** Opus." | flag (ledger L1108, L1208) "P11: after `T_close`). **Workflow.** Opus." | adapted |
| SHIP-PLAN-2026-11.md | L1210 | heading (headings-only range) ## P12 — Web manager defects (web; one PR) | S326 (ledger L1046, L1210-1217) "heading P12: H2 P12 — Web manager defects (web;…" | omitted |
| SHIP-PLAN-2026-11.md | L1217 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "**Workflow.** Sonnet. **Resume.** Branch `fix/web-manager-defects`." | flag (ledger L1109, L1217) "P12: **Workflow.** Sonnet. **Resume.** Branch `…" | adapted |
| SHIP-PLAN-2026-11.md | L1219 | heading (headings-only range) ## P13a — DB role split (backend + ops; one PR; one migration) | S327 (ledger L1047, L1219-1225) "heading P13a: H2 P13a — DB role split (backend …" | omitted |
| SHIP-PLAN-2026-11.md | L1224 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "cannot `UPDATE job_event` in a test; deployed per runbook R5. **Workflow.** Opus. **Resume.**" | flag (ledger L1110, L1224) "P13a: cannot `UPDATE job_event` in a test; depl…" | omitted |
| SHIP-PLAN-2026-11.md | L1227 | heading (headings-only range) ## P13b — Backup encryption, put-only token, retention, first drill (backend + ops; one PR + owner steps) | S328 (ledger L1048, L1227-1235) "heading P13b: H2 P13b — Backup encryption, put-…" | omitted |
| SHIP-PLAN-2026-11.md | L1237 | heading (headings-only range) ## P13c — Monitoring upgrade, node:22 images, lock file (ops; one PR) — then P13d as a second PR | S329 (ledger L1049, L1237-1249) "heading P13c: H2 P13c — Monitoring upgrade, nod…" | omitted |
| SHIP-PLAN-2026-11.md | L1248 | PROCESS-RULE LINE (workflow/model/review routing for the phase): "green and deployed with the audit output attached. **Workflow.** Sonnet (P13c), Opus (P13d)." | flag (ledger L1111, L1248) "P13c: green and deployed with the audit output …" | omitted |
| SHIP-PLAN-2026-11.md | L1251 | heading (headings-only range) ## P13e — Primary host move: VPS → home box (owner session; runbook R9) — skipped when W0-results records "no home box" | S330 (ledger L1050, L1251-1264) "heading P13e: H2 P13e — Primary host move: VPS …" | omitted |
| SHIP-PLAN-2026-11.md | L1266 | heading (headings-only range) ## P14-n — Expo SDK upgrade, one phase per major; P14-fleet (×n) | S331 (ledger L1051, L1266-1283) "heading P14-n: H2 P14-n — Expo SDK upgrade, one…" | omitted |
| SHIP-PLAN-2026-11.md | L1285 | heading (headings-only range) ## 4. What the owner decides, and when it blocks | S332 (ledger L1052, L1285-1321) "heading §4: H2 4. What the owner decides, and w…" | omitted |
| SHIP-PLAN-2026-11.md | L1323 | heading (headings-only range) ## 5. Register coverage | S333 (ledger L1053, L1323-1361) "heading §5: H2 5. Register coverage" | omitted |
| SHIP-PLAN-2026-11.md | L1363 | heading (headings-only range) ## 6. Adjudication record | S334 (ledger L1054, L1363) "heading §6: H2 6. Adjudication record" | omitted |
| SHIP-PLAN-2026-11.md | L1365 | heading (headings-only range) ### 6.1 The v1 critique (138 findings; `SHIP-PLAN-2026-11-critique.md`) | S335 (ledger L1055, L1365-1378) "heading §6.1: H3 6.1 The v1 critique (138 findi…" | omitted |
| SHIP-PLAN-2026-11.md | L1380 | heading (headings-only range) ### 6.2 The v2 verification (141 findings; `SHIP-PLAN-2026-11-critique-2.md`) | S336 (ledger L1056, L1380-1399) "heading §6.2: H3 6.2 The v2 verification (141 f…" | omitted |
| SHIP-PLAN-2026-11.md | L1401 | heading (headings-only range) ### 6.3 The v3 verification (52 findings; `SHIP-PLAN-2026-11-critique-3.md`) | S337 (ledger L1057, L1401-1429) "heading §6.3: H3 6.3 The v3 verification (52 fi…" | omitted |
| SHIP-PLAN-2026-11.md | L1431 | heading (headings-only range) ### 6.4 The v4 delta check (47 findings; `SHIP-PLAN-2026-11-critique-4.md`) | S338 (ledger L1058, L1431-1457) "heading §6.4: H3 6.4 The v4 delta check (47 fin…" | omitted |
| SHIP-PLAN-2026-11.md | L1433 | PROCESS-RULE LINE (commit rule: release/drain built by cherry-pick only): "**Accepted** (default), with these results: `release/drain` built by cherry-pick only, its log" | flag (ledger L1112, L1433) "§6.4: **Accepted** (default), with these result…" | omitted |
| SHIP-PLAN-2026-11.md | L1459 | heading (headings-only range) ### 6.5 Rulings | S339 (ledger L1059, L1459-1502) "heading §6.5: H3 6.5 Rulings" | omitted |
| SHIP-PLAN-2026-11.md | L1481 | PROCESS-RULE LINE (commit rule: cherry-pick only, re-cut only for drain-tool fixes): "nothing else, applied by cherry-pick only), re-cut only for drain-tool fixes; everything else" | flag (ledger L1113, L1481) "§6.5: nothing else, applied by cherry-pick only…" | omitted |
| SHIP-PLAN-2026-11.md | L1504 | heading (headings-only range) ### 6.6 The harness and architecture review (2026-11-01; `HARNESS-REVIEW-2026-11-01.md`) | S340 (ledger L1060, L1504-1530) "heading §6.6: H3 6.6 The harness and architectu…" | omitted |
| SHIP-PLAN-2026-11.md | L1522-1523 | PROCESS-RULE LINE (harness rules adopted into section 0 (Plan @ sha, decisions list, SHA-bound review, six-question close)): "`Plan @ <sha>` and the resume diff, the in-PR decisions list, SHA-bound reviews with" | flag (ledger L1114, L1522) "§6.6: `Plan @ <sha>` and the resume diff, the i…"; flag (ledger L1115, L1523) "§6.6: fail-before evidence, the six-question ph…" | adapted |
| SHIP-PLAN-2026-11.md | L1530 | PROCESS-RULE LINE (session rule: one phase per new session): "phase per new session is the defence (HR-C1–C5)." | flag (ledger L1116, L1530) "§6.6: phase per new session is the defence (HR-…" | adapted |
| SHIP-PLAN-2026-11.md | L1532 | heading (headings-only range) ### 6.7 The v7 final check (critique-5 part 2; 10 major, 12 minor, 1 note) | S341 (ledger L1061, L1532-1559) "heading §6.7: H3 6.7 The v7 final check (critiq…" | omitted |
| SHIP-PLAN-2026-11.md | L1556-1557 | PROCESS-RULE LINE (session rule: P0a starts in a new session; a phase session amends this file in the same PR): "pass is scheduled: the remaining risk is in execution, which P0a starts **in a new session**. A pha…" | flag (ledger L1117, L1556) "§6.7: pass is scheduled: the remaining risk is …"; flag (ledger L1118, L1557) "§6.7: records the finding in its W0-results ste…" | superseded by harness-engineering (internal EMS; SP §7.1 L1607-1611) |
| SHIP-PLAN-2026-11.md | L1561 | heading ## 7. Parallel execution (v9 amendment, 2026-11-13) | S19 (ledger L739, L1561) "heading §7: H2 7. Parallel execution (v9 amendm…" | omitted |
| SHIP-PLAN-2026-11.md | L1563-1569 | paragraph lead-in: Why. | S20 (ledger L740, L1563-1569) "item §7: lead **Why.** v8 runs one phase at a t…" | omitted |
| SHIP-PLAN-2026-11.md | L1571 | heading ### 7.1 Roles | S21 (ledger L741, L1571) "heading §7.1: H3 7.1 Roles" | adapted |
| SHIP-PLAN-2026-11.md | L1573-1574 | bullet lead-in: Coordinator session (Fable). | S22 (ledger L742, L1573-1574) "item §7.1: **Coordinator session (Fable).** Own…" | superseded by harness-engineering (B1; OS C1) |
| SHIP-PLAN-2026-11.md | L1575-1582 | bullet lead-in: Lane session (Opus lead, its own git worktree cut from `origin/main`). | S23 (ledger L743, L1575-1582) "item §7.1: **Lane session (Opus lead, its own g…" | superseded by harness-engineering (B7, B8; OS C7, C10) |
| SHIP-PLAN-2026-11.md | L1583-1589 | bullet lead-in: Reviewer (Opus, fresh context, never the author). | S24 (ledger L744, L1583-1589) "item §7.1: **Reviewer (Opus, fresh context, nev…" | superseded by harness-engineering (B2; OS C2) |
| SHIP-PLAN-2026-11.md | L1590-1599 | bullet lead-in: Where a lane reads the program. | S25 (ledger L745, L1590-1599) "item §7.1: **Where a lane reads the program.** …" | adapted |
| SHIP-PLAN-2026-11.md | L1600-1602 | bullet lead-in: Resume key. | S26 (ledger L746, L1600-1602) "item §7.1: **Resume key.** A lane keeps the bra…" | omitted |
| SHIP-PLAN-2026-11.md | L1603-1606 | bullet lead-in: P1's cold-resume trial | S27 (ledger L747, L1603-1606) "item §7.1: **P1's cold-resume trial** (plan lin…" | omitted |
| SHIP-PLAN-2026-11.md | L1607-1611 | bullet lead-in: Program files are the coordinator's. | S28 (ledger L748, L1607-1611) "item §7.1: **Program files are the coordinator'…" | adapted |
| SHIP-PLAN-2026-11.md | L1613 | heading ### 7.2 Build-ahead | S29 (ledger L749, L1613-1616) "heading §7.2: H3 7.2 Build-ahead" | adapted |
| SHIP-PLAN-2026-11.md | L1620 | row: **code** | S31 (ledger L751, L1620) "row §7.2: **code** \\| "P2a merged" where the ph…" | adapted |
| SHIP-PLAN-2026-11.md | L1621 | row: **value** | S32 (ledger L752, L1621) "row §7.2: **value** \\| the domain name, the fle…" | adapted |
| SHIP-PLAN-2026-11.md | L1622 | row: **operations / deploy** | S33 (ledger L753, L1622) "row §7.2: **operations / deploy** \\| "P3b done"…" | adapted |
| SHIP-PLAN-2026-11.md | L1623 | row: **evidence / decision** | S34 (ledger L754, L1623) "row §7.2: **evidence / decision** \\| P4a's prot…" | adapted |
| SHIP-PLAN-2026-11.md | L1625-1627 | paragraph lead-in: Merge-hold list. | S35 (ledger L755, L1625-1627) "item §7.2: lead **Merge-hold list.** "Merge is …" | adapted |
| SHIP-PLAN-2026-11.md | L1631 | row: P5a, P5b-1, P5b-2, P14-n (every mobile PR after P2b-1) | S37 (ledger L757, L1631) "row §7.2: P5a, P5b-1, P5b-2, P14-n (every mobil…" | omitted |
| SHIP-PLAN-2026-11.md | L1632 | row: P6b-1, P6b-2 | S38 (ledger L758, L1632) "row §7.2: P6b-1, P6b-2 \\| P4c done v8 sequences…" | omitted |
| SHIP-PLAN-2026-11.md | L1633 | row: P7b-1 | S39 (ledger L759, L1633) "row §7.2: P7b-1 \\| every roster phone on v2 or …" | omitted |
| SHIP-PLAN-2026-11.md | L1634 | row: P9a-1, P9a-2, P9b, P10a, P11 | S40 (ledger L760, L1634) "row §7.2: P9a-1, P9a-2, P9b, P10a, P11 \\| **P5d…" | omitted |
| SHIP-PLAN-2026-11.md | L1635 | row: P13a–P13d | S41 (ledger L761, L1635) "row §7.2: P13a–P13d \\| `T_close` `start.sh` wou…" | omitted |
| SHIP-PLAN-2026-11.md | L1637 | paragraph lead-in: The classification, per code phase | S42 (ledger L762, L1637) "item §7.2: lead **The classification, per code …" | omitted |
| SHIP-PLAN-2026-11.md | L1641 | row: P1 | S44 (ledger L764, L1641) "row §7.2: P1 \\| B-core none now its own gates a…" | omitted |
| SHIP-PLAN-2026-11.md | L1642 | row: P2a | S45 (ledger L765, L1642) "row §7.2: P2a \\| M none now its own gates and r…" | omitted |
| SHIP-PLAN-2026-11.md | L1643 | row: P12a → P12 | S46 (ledger L766, L1643) "row §7.2: P12a → P12 \\| W P3a merged, P3b / P3c…" | omitted |
| SHIP-PLAN-2026-11.md | L1644 | row: P9-0a | S47 (ledger L767, L1644) "row §7.2: P9-0a \\| B-tools "P3b done" → operati…" | omitted |
| SHIP-PLAN-2026-11.md | L1645 | row: P7a | S48 (ledger L768, L1645) "row §7.2: P7a \\| B-jobs "P1 merged" → no shared…" | omitted |
| SHIP-PLAN-2026-11.md | L1646 | row: P6a | S49 (ledger L769, L1646) "row §7.2: P6a \\| B-att "P1 merged" → config lin…" | omitted |
| SHIP-PLAN-2026-11.md | L1647 | row: P2b-1 | S50 (ledger L770, L1647) "row §7.2: P2b-1 \\| M P2a → code; domain, versio…" | omitted |
| SHIP-PLAN-2026-11.md | L1648 | row: P3a | S51 (ledger L771, L1648) "row §7.2: P3a \\| O P1 → code (`FIXFLOW_GIT_SHA`…" | omitted |
| SHIP-PLAN-2026-11.md | L1649 | row: P2b-2 | S52 (ledger L772, L1649) "row §7.2: P2b-2 \\| B-tools P2b-1 → code (manife…" | omitted |
| SHIP-PLAN-2026-11.md | L1650 | row: P8a → P8b | S53 (ledger L773, L1650) "row §7.2: P8a → P8b \\| B-jobs P7a / P8a → code;…" | omitted |
| SHIP-PLAN-2026-11.md | L1651 | row: P7b-2 | S54 (ledger L774, L1651) "row §7.2: P7b-2 \\| O + media + web P3c → deploy" | omitted |
| SHIP-PLAN-2026-11.md | L1652 | row: P5a → P5b-1 → P5b-2 | S55 (ledger L775, L1652) "row §7.2: P5a → P5b-1 → P5b-2 \\| M P2b-1, P6a →…" | omitted |
| SHIP-PLAN-2026-11.md | L1653 | row: P6b-1 → P6b-2 | S56 (ledger L776, L1653) "row §7.2: P6b-1 → P6b-2 \\| B-att P6a, P5a → cod…" | omitted |
| SHIP-PLAN-2026-11.md | L1654 | row: P7b-1 | S57 (ledger L777, L1654) "row §7.2: P7b-1 \\| B-core + W P7a → code; P3c X…" | omitted |
| SHIP-PLAN-2026-11.md | L1655 | row: P9a-1 → P9a-2 → P9b → P10a | S58 (ledger L778, L1655) "row §7.2: P9a-1 → P9a-2 → P9b → P10a \\| B-jobs …" | omitted |
| SHIP-PLAN-2026-11.md | L1656 | row: P13a–d | S59 (ledger L779, L1656) "row §7.2: P13a–d \\| O P4c → operations code onl…" | omitted |
| SHIP-PLAN-2026-11.md | L1658-1662 | paragraph lead-in: No undeclared splits. | S60 (ledger L780, L1658-1662) "item §7.2: lead **No undeclared splits.** A pha…" | adapted |
| SHIP-PLAN-2026-11.md | L1664-1668 | paragraph lead-in: P9-0b moves earlier. | S61 (ledger L781, L1664-1668) "item §7.2: lead **P9-0b moves earlier.** Its re…" | omitted |
| SHIP-PLAN-2026-11.md | L1670-1674 | paragraph lead-in: HR-A4's "P5d-2 done" clause stands for merge and deploy. | S62 (ledger L782, L1670-1674) "item §7.2: lead **HR-A4's "P5d-2 done" clause s…" | omitted |
| SHIP-PLAN-2026-11.md | L1676 | heading ### 7.3 Lanes, file ownership and cross-lane contracts | S63 (ledger L783, L1676-1678) "heading §7.3: H3 7.3 Lanes, file ownership and …" | adapted |
| SHIP-PLAN-2026-11.md | L1682 | row: **B-core** | S65 (ledger L785, L1682) "row §7.3: **B-core** \\| `backend/app/core/`, `m…" | omitted |
| SHIP-PLAN-2026-11.md | L1683 | row: **B-jobs** | S66 (ledger L786, L1683) "row §7.3: **B-jobs** \\| `features/jobs`, `media…" | omitted |
| SHIP-PLAN-2026-11.md | L1684 | row: **B-att** | S67 (ledger L787, L1684) "row §7.3: **B-att** \\| `features/attendance`, `…" | omitted |
| SHIP-PLAN-2026-11.md | L1685 | row: **B-tools** | S68 (ledger L788, L1685) "row §7.3: **B-tools** \\| new files under `backe…" | omitted |
| SHIP-PLAN-2026-11.md | L1686 | row: **M** | S69 (ledger L789, L1686) "row §7.3: **M** \\| `technician-app/` P2a → P2b-…" | omitted |
| SHIP-PLAN-2026-11.md | L1687 | row: **W** | S70 (ledger L790, L1687) "row §7.3: **W** \\| `src/` outside a mixed phase…" | omitted |
| SHIP-PLAN-2026-11.md | L1688 | row: **O** | S71 (ledger L791, L1688) "row §7.3: **O** \\| `ops/`, `ops-server.mjs`, co…" | omitted |
| SHIP-PLAN-2026-11.md | L1689 | row: **L** | S72 (ledger L792, L1689) "row §7.3: **L** \\| `ops/lab/`, `docs/program/la…" | omitted |
| SHIP-PLAN-2026-11.md | L1690 | row: **OWN** | S73 (ledger L793, L1690) "row §7.3: **OWN** \\| the phones, the dashboards…" | omitted |
| SHIP-PLAN-2026-11.md | L1701 | paragraph lead-in: Contracts fixed now | S74 (ledger L794, L1701) "item §7.3: lead **Contracts fixed now** so lane…" | adapted |
| SHIP-PLAN-2026-11.md | L1705 | row: Origin marker | S76 (ledger L796, L1705) "row §7.3: Origin marker \\| response header `X-F…" | omitted |
| SHIP-PLAN-2026-11.md | L1706 | row: Verdict fixture | S77 (ledger L797, L1706) "row §7.3: Verdict fixture \\| `technician-app/sr…" | omitted |
| SHIP-PLAN-2026-11.md | L1707 | row: Telemetry event names | S78 (ledger L798, L1707) "row §7.3: Telemetry event names \\| `technician-…" | omitted |
| SHIP-PLAN-2026-11.md | L1708 | row: Discard event | S79 (ledger L799, L1708) "row §7.3: Discard event \\| `queue_discard`, pro…" | omitted |
| SHIP-PLAN-2026-11.md | L1709 | row: Drain manifest event | S80 (ledger L800, L1709) "row §7.3: Drain manifest event \\| `drain_manife…" | omitted |
| SHIP-PLAN-2026-11.md | L1710 | row: Sampler events | S81 (ledger L801, L1710) "row §7.3: Sampler events \\| `sampler_gap`, `geo…" | omitted |
| SHIP-PLAN-2026-11.md | L1712 | heading ### 7.4 The machine | S82 (ledger L802, L1712) "heading §7.4: H3 7.4 The machine" | omitted |
| SHIP-PLAN-2026-11.md | L1716 | row: 24 threads | S84 (ledger L804, L1716) "row §7.4: 24 threads \\| one backend gate stack …" | omitted |
| SHIP-PLAN-2026-11.md | L1717 | row: **RAM: 31 GB, about 11 GB free with other sessions running — the binding resource** | S85 (ledger L805, L1717) "row §7.4: **RAM: 31 GB, about 11 GB free with o…" | omitted |
| SHIP-PLAN-2026-11.md | L1718 | row: Docker Desktop 29.9 (WSL2 VM, 15.5 GB) | S86 (ledger L806, L1718) "row §7.4: Docker Desktop 29.9 (WSL2 VM, 15.5 GB…" | omitted |
| SHIP-PLAN-2026-11.md | L1719 | row: Windows Hypervisor Platform (enabled) + RTX 5070 | S87 (ledger L807, L1719) "row §7.4: Windows Hypervisor Platform (enabled)…" | omitted |
| SHIP-PLAN-2026-11.md | L1720 | row: 146 GB free disk | S88 (ledger L808, L1720) "row §7.4: 146 GB free disk \\| worktrees (about …" | omitted |
| SHIP-PLAN-2026-11.md | L1721 | row: Android toolchain in the user folder `C:/Users/User/.fixflow-cache/android` (owner's yes,… | S89 (ledger L809, L1721) "row §7.4: Android toolchain in the user folder …" | omitted |
| SHIP-PLAN-2026-11.md | L1722 | row: A third-party antivirus (360 Total Security) is the active real-time scanner | S90 (ledger L810, L1722) "row §7.4: A third-party antivirus (360 Total Se…" | omitted |
| SHIP-PLAN-2026-11.md | L1723 | row: Mains power | S91 (ledger L811, L1723) "row §7.4: Mains power \\| the PC lost power at a…" | omitted |
| SHIP-PLAN-2026-11.md | L1725-1738 | bullet lead-in: Gates. | S92 (ledger L812, L1725-1738) "item §7.4: **Gates.** `bash C:/Users/User/Docum…" | omitted |
| SHIP-PLAN-2026-11.md | L1739-1751 | bullet lead-in: Slot lock. | S93 (ledger L813, L1739-1751) "item §7.4: **Slot lock.** `ff-slot.sh` has **tw…" | superseded by harness-engineering (B12) |
| SHIP-PLAN-2026-11.md | L1752-1757 | bullet lead-in: Docker networks. | S94 (ledger L814, L1752-1757) "item §7.4: **Docker networks.** The predefined …" | adapted |
| SHIP-PLAN-2026-11.md | L1758-1761 | bullet lead-in: Other sessions. | S95 (ledger L815, L1758-1761) "item §7.4: **Other sessions.** Another project'…" | adapted |
| SHIP-PLAN-2026-11.md | L1762-1778 | bullet lead-in: Memory, measured with eight lane sessions running (2026-11-13): | S96 (ledger L816, L1762-1778) "item §7.4: **Memory, measured with eight lane s…" | superseded by harness-engineering (B12) |
| SHIP-PLAN-2026-11.md | L1779-1780 | bullet lead-in: Ready signal. | S97 (ledger L817, L1779-1780) "item §7.4: **Ready signal.** A lane that report…" | omitted |
| SHIP-PLAN-2026-11.md | L1782 | heading ### 7.5 New phases | S98 (ledger L818, L1782) "heading §7.5: H3 7.5 New phases" | omitted |
| SHIP-PLAN-2026-11.md | L1784-1785 | bullet lead-in: [ ] L1 — Parallel gate harness | S99 (ledger L819, L1784-1785) "item §7.5: **L1 — Parallel gate harness** (coor…" | omitted |
| SHIP-PLAN-2026-11.md | L1786-1795 | bullet lead-in: [ ] L2 — Local Android compile gate | S100 (ledger L820, L1786-1795) "item §7.5: **L2 — Local Android compile gate** …" | omitted |
| SHIP-PLAN-2026-11.md | L1796-1812 | bullet lead-in: [ ] L3 — Device lab | S101 (ledger L821, L1796-1812) "item §7.5: **L3 — Device lab** (lane L; needs t…" | omitted |
| SHIP-PLAN-2026-11.md | L1813-1818 | bullet lead-in: [ ] L4 — Train and restore rehearsal | S102 (ledger L822, L1813-1818) "item §7.5: **L4 — Train and restore rehearsal**…" | omitted |
| SHIP-PLAN-2026-11.md | L1819-1827 | bullet lead-in: [x] P0a-prep | S103 (ledger L823, L1819-1827) "item §7.5: **P0a-prep** (coordinator). The `W0-…" | omitted |
| SHIP-PLAN-2026-11.md | L1828-1843 | bullet lead-in: L3 runs in parts. | S104 (ledger L824, L1828-1843) "item §7.5: **L3 runs in parts.** **L3a** (lane …" | omitted |
| SHIP-PLAN-2026-11.md | L1845 | heading ### 7.6 Waves | S105 (ledger L825, L1845) "heading §7.6: H3 7.6 Waves" | omitted |
| SHIP-PLAN-2026-11.md | L1849 | row: **A** | S107 (ledger L827, L1849) "row §7.6: **A** \\| 2026-11-13 P1, P2a, L2, P7a,…" | omitted |
| SHIP-PLAN-2026-11.md | L1850 | row: **B** | S108 (ledger L828, L1850) "row §7.6: **B** \\| a wave-A PR is review-passed…" | omitted |
| SHIP-PLAN-2026-11.md | L1851 | row: **C** | S109 (ledger L829, L1851) "row §7.6: **C** \\| wave-B tips are review-passe…" | omitted |
| SHIP-PLAN-2026-11.md | L1852 | row: **D** | S110 (ledger L830, L1852) "row §7.6: **D** \\| as tips allow P5b-1, P5b-2, …" | omitted |
| SHIP-PLAN-2026-11.md | L1858 | heading ### 7.7 Merging | S111 (ledger L831, L1858-1870) "heading §7.7: H3 7.7 Merging" | adapted |
| SHIP-PLAN-2026-11.md | L1872-1881 | paragraph lead-in: `release/drain` is cut at `a31924a` | S112 (ledger L832, L1872-1881) "item §7.7: lead **`release/drain` is cut at `a3…" | omitted |
| SHIP-PLAN-2026-11.md | L1883 | heading ### 7.8 Record of this amendment | S113 (ledger L833, L1883) "heading §7.8: H3 7.8 Record of this amendment" | omitted |
| SHIP-PLAN-2026-11.md | L1885-1886 | paragraph lead-in: L1 — done 2026-11-13. | S114 (ledger L834, L1885-1886) "item §7.8: lead **L1 — done 2026-11-13.** Basel…" | omitted |
| SHIP-PLAN-2026-11.md | L1890 | row: backend | S116 (ledger L836, L1890) "row §7.8: backend \\| 7 gates green; 757 tests, …" | omitted |
| SHIP-PLAN-2026-11.md | L1891 | row: web | S117 (ledger L837, L1891) "row §7.8: web \\| lint, format, 106 tests in 19 …" | omitted |
| SHIP-PLAN-2026-11.md | L1892 | row: mobile | S118 (ledger L838, L1892) "row §7.8: mobile \\| typecheck, 334 tests in 39 …" | omitted |
| SHIP-PLAN-2026-11.md | L1900-1902 | paragraph lead-in: The refuter pass on this section (2026-11-13). | S119 (ledger L839, L1900-1902) "item §7.8: lead **The refuter pass on this sect…" | omitted |
| SHIP-PLAN-2026-11.md | L1908 | row: 1 | S122 (ledger L842, L1908) "row §7.8: 1 \\| blocker `release/drain` "at P1's…" | omitted |
| SHIP-PLAN-2026-11.md | L1909 | row: 2 | S123 (ledger L843, L1909) "row §7.8: 2 \\| major P3a-2 built first creates …" | omitted |
| SHIP-PLAN-2026-11.md | L1910 | row: 3 | S124 (ledger L844, L1910) "row §7.8: 3 \\| major The merge-hold let the acc…" | omitted |
| SHIP-PLAN-2026-11.md | L1911 | row: 4 | S125 (ledger L845, L1911) "row §7.8: 4 \\| major `queue_discard` keyed on t…" | omitted |
| SHIP-PLAN-2026-11.md | L1912 | row: 5 | S126 (ledger L846, L1912) "row §7.8: 5 \\| major Two gate runs for one lane…" | omitted |
| SHIP-PLAN-2026-11.md | L1913 | row: 6 | S127 (ledger L847, L1913) "row §7.8: 6 \\| major P1's cold-resume trial can…" | omitted |
| SHIP-PLAN-2026-11.md | L1914 | row: 7 | S128 (ledger L848, L1914) "row §7.8: 7 \\| major The implementing lead wrot…" | omitted |
| SHIP-PLAN-2026-11.md | L1915 | row: 8 | S129 (ledger L849, L1915) "row §7.8: 8 \\| major P6a, P7b-1, P7b-2 were spl…" | omitted |
| SHIP-PLAN-2026-11.md | L1916 | row: 9 | S130 (ledger L850, L1916) "row §7.8: 9 \\| minor P1's ping ceiling and P6a'…" | omitted |
| SHIP-PLAN-2026-11.md | L1917 | row: 10 | S131 (ledger L851, L1917) "row §7.8: 10 \\| minor P7a registers settings in…" | omitted |
| SHIP-PLAN-2026-11.md | L1918 | row: 11 | S132 (ledger L852, L1918) "row §7.8: 11 \\| minor The gate container did no…" | omitted |
| SHIP-PLAN-2026-11.md | L1919 | row: 12 | S133 (ledger L853, L1919) "row §7.8: 12 \\| minor Gates test the working tr…" | omitted |
| SHIP-PLAN-2026-11.md | L1920 | row: 13 | S134 (ledger L854, L1920) "row §7.8: 13 \\| minor Extra pytest args can des…" | omitted |
| SHIP-PLAN-2026-11.md | L1921 | row: 14 | S135 (ledger L855, L1921) "row §7.8: 14 \\| minor The slot lock reaped live…" | omitted |
| SHIP-PLAN-2026-11.md | L1922 | row: 15 | S136 (ledger L856, L1922) "row §7.8: 15 \\| minor P9-0b was moved earlier i…" | omitted |
| SHIP-PLAN-2026-11.md | L1923 | row: 16 | S137 (ledger L857, L1923) "row §7.8: 16 \\| minor v8's P7a refuses `log_pay…" | omitted |
| SHIP-PLAN-2026-11.md | L1924 | row: 17 | S138 (ledger L858, L1924) "row §7.8: 17 \\| minor Lane branch names differ …" | omitted |
| SHIP-PLAN-2026-11.md | L1925 | row: 18 | S139 (ledger L859, L1925) "row §7.8: 18 \\| minor A lane could read uncommi…" | omitted |
| SHIP-PLAN-2026-11.md | L1926 | row: 19 | S140 (ledger L860, L1926) "row §7.8: 19 \\| minor A lab build baked with `a…" | omitted |
| SHIP-PLAN-2026-11.md | L1927 | row: 20 | S141 (ledger L861, L1927) "row §7.8: 20 \\| minor The telemetry-names file'…" | omitted |
| SHIP-PLAN-2026-11.md | L1938 | heading ### 7.9 Rulings and plan corrections from the first lane reports and binding reviews (2026-11-13) | S142 (ledger L862, L1938-1942) "heading §7.9: H3 7.9 Rulings and plan correctio…" | omitted |
| SHIP-PLAN-2026-11.md | L1946 | row: R11 | S144 (ledger L864, L1946) "row §7.9: R11 \\| P7a lane (PR #191, journal 18)…" | omitted |
| SHIP-PLAN-2026-11.md | L1947 | row: C1 | S145 (ledger L865, L1947) "row §7.9: C1 \\| P7a lane The replay order in P7…" | omitted |
| SHIP-PLAN-2026-11.md | L1948 | row: C2 | S146 (ledger L866, L1948) "row §7.9: C2 \\| P7a lane; §7.8 finding 16 Close…" | omitted |
| SHIP-PLAN-2026-11.md | L1949 | row: C3 | S147 (ledger L867, L1949) "row §7.9: C3 \\| P7a lane (journal 19) After a m…" | omitted |
| SHIP-PLAN-2026-11.md | L1950 | row: C4 | S148 (ledger L868, L1950) "row §7.9: C4 \\| P2a binding review (PR #189, fi…" | omitted |
| SHIP-PLAN-2026-11.md | L1951 | row: C5 | S149 (ledger L869, L1951) "row §7.9: C5 \\| P2a binding review (findings 1,…" | omitted |
| SHIP-PLAN-2026-11.md | L1952 | row: C6 | S150 (ledger L870, L1952) "row §7.9: C6 \\| P12a binding review (PR #193, f…" | omitted |
| SHIP-PLAN-2026-11.md | L1953 | row: C7 | S151 (ledger L871, L1953) "row §7.9: C7 \\| P12a binding review (finding 3)…" | omitted |
| SHIP-PLAN-2026-11.md | L1954 | row: C8 | S152 (ledger L872, L1954) "row §7.9: C8 \\| P2a binding review (unverified)…" | omitted |
| SHIP-PLAN-2026-11.md | L1955 | row: C9 | S153 (ledger L873, L1955) "row §7.9: C9 \\| P2a binding review, second pass…" | omitted |
| SHIP-PLAN-2026-11.md | L1956 | row: C10 | S154 (ledger L874, L1956) "row §7.9: C10 \\| P1 binding review (finding 1) …" | omitted |
| SHIP-PLAN-2026-11.md | L1957 | row: C11 | S155 (ledger L875, L1957) "row §7.9: C11 \\| P6a binding review (PR #192; f…" | omitted |
| SHIP-PLAN-2026-11.md | L1958 | row: C12 | S156 (ledger L876, L1958) "row §7.9: C12 \\| coordinator, at the P6a merge …" | adapted |
| SHIP-PLAN-2026-11.md | L1960 | row: C13 | S157 (ledger L877, L1960) "row §7.9: C13 \\| P7a binding review (PR #191 at…" | omitted |
| SHIP-PLAN-2026-11.md | L1961 | row: C14 | S158 (ledger L878, L1961) "row §7.9: C14 \\| L2 binding review (PR #188 at …" | omitted |
| SHIP-PLAN-2026-11.md | L1962 | row: C15 | S159 (ledger L879, L1962) "row §7.9: C15 \\| P12a binding review, second pa…" | omitted |
| SHIP-PLAN-2026-11.md | L1963 | row: C16 | S160 (ledger L880, L1963) "row §7.9: C16 \\| P12a binding review, third pas…" | omitted |
| SHIP-PLAN-2026-11.md | L1964 | row: C17 | S161 (ledger L881, L1964) "row §7.9: C17 \\| P9-0a binding review (PR #190 …" | omitted |
| SHIP-PLAN-2026-11.md | L1965 | row: C18 | S162 (ledger L882, L1965) "row §7.9: C18 \\| P6a follow-up, binding re-read…" | omitted |
| SHIP-PLAN-2026-11.md | L1966 | row: C19 | S163 (ledger L883, L1966) "row §7.9: C19 \\| L2 binding review, second pass…" | omitted |
| SHIP-PLAN-2026-11.md | L1967 | row: C20 | S164 (ledger L884, L1967) "row §7.9: C20 \\| P12a follow-up, binding review…" | omitted |
| SHIP-PLAN-2026-11.md | L1968 | row: C21 | S165 (ledger L885, L1968) "row §7.9: C21 \\| P7a binding review, second pas…" | omitted |
| SHIP-PLAN-2026-11.md | L1969 | row: C22 | S166 (ledger L886, L1969) "row §7.9: C22 \\| P2b-1 binding review (PR #197 …" | omitted |
| SHIP-PLAN-2026-11.md | L1970 | row: C23 | S167 (ledger L887, L1970) "row §7.9: C23 \\| P12a follow-up, second pass (P…" | omitted |
| SHIP-PLAN-2026-11.md | L1971 | row: C24 | S168 (ledger L888, L1971) "row §7.9: C24 \\| P3a binding review (PR #195 at…" | omitted |
| SHIP-PLAN-2026-11.md | L1972 | row: C25 | S169 (ledger L889, L1972) "row §7.9: C25 \\| P9-0a binding review, second p…" | omitted |
| SHIP-PLAN-2026-11.md | L1973 | row: C26 | S170 (ledger L890, L1973) "row §7.9: C26 \\| P2b-1 binding review, second a…" | omitted |
| SHIP-PLAN-2026-11.md | L1974 | row: C27 | S171 (ledger L891, L1974) "row §7.9: C27 \\| P3a binding review, second pas…" | omitted |
| SHIP-PLAN-2026-11.md | L1975 | row: R12 | S172 (ledger L892, L1975) "row §7.9: R12 \\| **The owner, 2026-11-13** (ans…" | omitted |
| SHIP-PLAN-2026-11.md | L1976 | row: C28 | S173 (ledger L893, L1976) "row §7.9: C28 \\| **The owner, 2026-11-13: "Yes,…" | omitted |
| SHIP-PLAN-2026-11.md | L1977 | row: C29 | S174 (ledger L894, L1977) "row §7.9: C29 \\| coordinator, 2026-11-13 19:30,…" | omitted |
| SHIP-PLAN-2026-11.md | L1978 | row: C30 | S175 (ledger L895, L1978) "row §7.9: C30 \\| PR #204 binding review (PASS a…" | omitted |
| SHIP-PLAN-2026-11.md | L1979 | row: C31 | S176 (ledger L896, L1979) "row §7.9: C31 \\| P8a binding review (PR #202 at…" | omitted |
| SHIP-PLAN-2026-11.md | L1980 | row: C32 | S177 (ledger L897, L1980) "row §7.9: C32 \\| PR #205 binding review (PASS a…" | omitted |
| SHIP-PLAN-2026-11.md | L1981 | row: C33 | S178 (ledger L898, L1981) "row §7.9: C33 \\| L3a binding review (PR #194 at…" | adapted |
| SHIP-PLAN-2026-11.md | L1982 | row: C34 | S179 (ledger L899, L1982) "row §7.9: C34 \\| PR #206 binding review (PASS a…" | omitted |
| SHIP-PLAN-2026-11.md | L1983 | row: C35 | S180 (ledger L900, L1983) "row §7.9: C35 \\| P8a fix round (PR #202 at `4d7…" | omitted |
| SHIP-PLAN-2026-11.md | L1984 | row: C36 | S181 (ledger L901, L1984) "row §7.9: C36 \\| PR #207 binding review (PASS-W…" | omitted |
| SHIP-PLAN-2026-11.md | L1985 | row: C37 | S182 (ledger L902, L1985) "row §7.9: C37 \\| PR #207 second pass (PASS at `…" | superseded by harness-engineering (B2; OS C2) |
| SHIP-PLAN-2026-11.md | L1986 | row: C38 | S183 (ledger L903, L1986) "row §7.9: C38 \\| L4's READY report (PR #201 at …" | omitted |
| SHIP-PLAN-2026-11.md | L1987 | row: C39 | S184 (ledger L904, L1987) "row §7.9: C39 \\| The two binding reviews of P2b…" | omitted |
| SHIP-PLAN-2026-11.md | L1988 | row: C40 | S185 (ledger L905, L1988) "row §7.9: C40 \\| P8a second pass (PR #202 at `b…" | omitted |
| SHIP-PLAN-2026-11.md | L1989 | row: C41 | S186 (ledger L906, L1989) "row §7.9: C41 \\| PR #208 (`[P1] follow-up`, the…" | omitted |
| SHIP-PLAN-2026-11.md | L1990 | row: C42 | S187 (ledger L907, L1990) "row §7.9: C42 \\| L4 binding review (PR #201 at …" | omitted |
| SHIP-PLAN-2026-11.md | L1991 | row: C43 | S188 (ledger L908, L1991) "row §7.9: C43 \\| PR #208 binding review (at `a0…" | omitted |
| SHIP-PLAN-2026-11.md | L1992 | row: C44 | S189 (ledger L909, L1992) "row §7.9: C44 \\| P8a third pass (PR #202 at `61…" | superseded by harness-engineering (B2; OS C2) |
| SHIP-PLAN-2026-11.md | L1993 | row: C45 | S190 (ledger L910, L1993) "row §7.9: C45 \\| The P2b-1 lane's report at `4c…" | omitted |
| SHIP-PLAN-2026-11.md | L1994 | row: C46 | S191 (ledger L911, L1994) "row §7.9: C46 \\| P2b-1 re-review (PR #197 at `4…" | superseded by harness-engineering (B2; OS C2) |
| SHIP-PLAN-2026-11.md | L1995 | row: C47 | S192 (ledger L912, L1995) "row §7.9: C47 \\| PR #209 binding review (the ru…" | omitted |
| SHIP-PLAN-2026-11.md | L1996 | row: C48 | S193 (ledger L913, L1996) "row §7.9: C48 \\| P2b-1 delta review by a fresh …" | omitted |
| SHIP-PLAN-2026-11.md | L1997 | row: C49 | S194 (ledger L914, L1997) "row §7.9: C49 \\| PR #210 binding review by a fr…" | adapted |
| SHIP-PLAN-2026-11.md | L1998 | row: C50 | S195 (ledger L915, L1998) "row §7.9: C50 \\| P2b-1 re-read (PR #197 at `563…" | superseded by harness-engineering (B2; OS C2) |
| SHIP-PLAN-2026-11.md | L1999 | row: C51 | S196 (ledger L916, L1999) "row §7.9: C51 \\| PR #209 second pass (the runbo…" | omitted |
| SHIP-PLAN-2026-11.md | L2000 | row: C52 | S197 (ledger L917, L2000) "row §7.9: C52 \\| The P8a lane's marker for PR #…" | omitted |
| SHIP-PLAN-2026-11.md | L2001 | row: C53 | S198 (ledger L918, L2001) "row §7.9: C53 \\| The P2b-2 lane's marker for PR…" | omitted |
| SHIP-PLAN-2026-11.md | L2002 | row: C54 | S199 (ledger L919, L2002) "row §7.9: C54 \\| The same marker (PR-body decis…" | omitted |
| SHIP-PLAN-2026-11.md | L2003 | row: C55 | S200 (ledger L920, L2003) "row §7.9: C55 \\| The coordinator's own check of…" | omitted |
| SHIP-PLAN-2026-11.md | L2004 | row: C56 | S201 (ledger L921, L2004) "row §7.9: C56 \\| The P2b-2 lane's question to t…" | omitted |
| SHIP-PLAN-2026-11.md | L2005 | row: C57 | S202 (ledger L922, L2005) "row §7.9: C57 \\| PR #201 second pass, part 1 (t…" | omitted |
| SHIP-PLAN-2026-11.md | L2006 | row: C58 | S203 (ledger L923, L2006) "row §7.9: C58 \\| The L4 lane's table for PR #20…" | omitted |
| SHIP-PLAN-2026-11.md | L2007 | row: C59 | S204 (ledger L924, L2007) "row §7.9: C59 \\| PR #203 second pass, part 1, b…" | omitted |
| SHIP-PLAN-2026-11.md | L2008 | row: C60 | S205 (ledger L925, L2008) "row §7.9: C60 \\| **The owner's answer to decisi…" | omitted |
| SHIP-PLAN-2026-11.md | L2009 | row: C61 | S206 (ledger L926, L2009) "row §7.9: C61 \\| PR #201 second pass, part 2 (t…" | omitted |
| SHIP-PLAN-2026-11.md | L2010 | row: C62 | S207 (ledger L927, L2010) "row §7.9: C62 \\| PR #203 second pass, part 2, p…" | omitted |
| SHIP-PLAN-2026-11.md | L2011 | row: C63 | S208 (ledger L928, L2011) "row §7.9: C63 \\| PR #203 second pass, part 2, s…" | omitted |
| SHIP-PLAN-2026-11.md | L2012 | row: C64 | S209 (ledger L929, L2012) "row §7.9: C64 \\| The runbook lane's ready signa…" | omitted |
| SHIP-PLAN-2026-11.md | L2013 | row: C65 | S210 (ledger L930, L2013) "row §7.9: C65 \\| PR #211 binding review (at `15…" | omitted |
| SHIP-PLAN-2026-11.md | L2014 | row: C66 | S211 (ledger L931, L2014) "row §7.9: C66 \\| PR #211 delta re-read (at `ead…" | omitted |
| SHIP-PLAN-2026-11.md | L2015 | row: C67 | S212 (ledger L932, L2015) "row §7.9: C67 \\| **The owner's two starts on 20…" | superseded by harness-engineering (B12) |
| SHIP-PLAN-2026-11.md | L2016 | row: C68 | S213 (ledger L933, L2016) "row §7.9: C68 \\| The P2b-2 lane's marker `203-3…" | omitted |
| SHIP-PLAN-2026-11.md | L2017 | row: C69 | S214 (ledger L934, L2017) "row §7.9: C69 \\| PR #211 second delta re-read (…" | omitted |
| SHIP-PLAN-2026-11.md | L2018 | row: C70 | S215 (ledger L935, L2018) "row §7.9: C70 \\| PR #212 binding review (P12 at…" | omitted |
| SHIP-PLAN-2026-11.md | L2019 | row: C71 | S216 (ledger L936, L2019) "row §7.9: C71 \\| PR #212 delta re-read (P12 at …" | omitted |
| SHIP-PLAN-2026-11.md | L2020 | row: C72 | S217 (ledger L937, L2020) "row §7.9: C72 \\| PR #203 phone-side delta re-re…" | omitted |
| SHIP-PLAN-2026-11.md | L2021 | row: C73 | S218 (ledger L938, L2021) "row §7.9: C73 \\| PR #214 binding review (`[P12]…" | omitted |
| SHIP-PLAN-2026-11.md | L2022 | row: C74 | S219 (ledger L939, L2022) "row §7.9: C74 \\| The owner's answer to the chai…" | omitted |
| SHIP-PLAN-2026-11.md | L2023 | row: C75 | S220 (ledger L940, L2023) "row §7.9: C75 \\| PR #203 phone-side delta re-re…" | omitted |
| SHIP-PLAN-2026-11.md | L2024 | row: C76 | S221 (ledger L941, L2024) "row §7.9: C76 \\| PR #215 phone-upload review (P…" | omitted |
| SHIP-PLAN-2026-11.md | L2025 | row: C77 | S222 (ledger L942, L2025) "row §7.9: C77 \\| PR #215 security review (P7b-2…" | omitted |
| SHIP-PLAN-2026-11.md | L2026 | row: C78 | S223 (ledger L943, L2026) "row §7.9: C78 \\| PR #197 delta re-read (P2b-1 a…" | omitted |
| SHIP-PLAN-2026-11.md | L2027 | row: C79 | S224 (ledger L944, L2027) "row §7.9: C79 \\| The P8b lane's ready marker fo…" | omitted |
| SHIP-PLAN-2026-11.md | L2028 | row: C80 | S225 (ledger L945, L2028) "row §7.9: C80 \\| PR #215 whole-PR review (P7b-2…" | omitted |
| SHIP-PLAN-2026-11.md | L2029 | row: C81 | S226 (ledger L946, L2029) "row §7.9: C81 \\| The P2b-1 lane's answer in its…" | omitted |
| SHIP-PLAN-2026-11.md | L2030 | row: C82 | S227 (ledger L947, L2030) "row §7.9: C82 \\| The web lane's question under …" | omitted |
| SHIP-PLAN-2026-11.md | L2031 | row: C83 | S228 (ledger L948, L2031) "row §7.9: C83 \\| PR #197 second delta re-read (…" | omitted |
| SHIP-PLAN-2026-11.md | L2032 | row: C84 | S229 (ledger L949, L2032) "row §7.9: C84 \\| PR #216 migration review (P8b …" | omitted |
| SHIP-PLAN-2026-11.md | L2033 | row: C85 | S230 (ledger L950, L2033) "row §7.9: C85 \\| PR #217 binding review (the we…" | omitted |
| SHIP-PLAN-2026-11.md | L2034 | row: C86 | S231 (ledger L951, L2034) "row §7.9: C86 \\| PR #197 third delta re-read (P…" | omitted |
| SHIP-PLAN-2026-11.md | L2035 | row: C87 | S232 (ledger L952, L2035) "row §7.9: C87 \\| The P2b-2 lane's question befo…" | omitted |
| SHIP-PLAN-2026-11.md | L2036 | row: C88 | S233 (ledger L953, L2036) "row §7.9: C88 \\| PR #197 fourth delta re-read (…" | omitted |
| SHIP-PLAN-2026-11.md | L2037 | row: C89 | S234 (ledger L954, L2037) "row §7.9: C89 \\| PR #216 whole-PR binding revie…" | omitted |
| SHIP-PLAN-2026-11.md | L2038 | row: C90 | S235 (ledger L955, L2038) "row §7.9: C90 \\| The P2b-1 lane's marker for `d…" | omitted |
| SHIP-PLAN-2026-11.md | L2039 | row: C91 | S236 (ledger L956, L2039) "row §7.9: C91 \\| The P2b-2 lane's question whil…" | omitted |
| SHIP-PLAN-2026-11.md | L2040 | row: C92 | S237 (ledger L957, L2040) "row §7.9: C92 \\| PR #197 fifth delta re-read (P…" | adapted |
| SHIP-PLAN-2026-11.md | L2041 | row: C93 | S238 (ledger L958, L2041) "row §7.9: C93 \\| PR #215 delta re-reads at `b57…" | omitted |
| SHIP-PLAN-2026-11.md | L2042 | row: C94 | S239 (ledger L959, L2042) "row §7.9: C94 \\| PR #215 whole-PR delta re-read…" | omitted |
| SHIP-PLAN-2026-11.md | L2043 | row: C95 | S240 (ledger L960, L2043) "row §7.9: C95 \\| PR #216 delta re-reads at `3d9…" | omitted |
| SHIP-PLAN-2026-11.md | L2044 | row: C96 | S241 (ledger L961, L2044) "row §7.9: C96 \\| PR #218 binding review (the P8…" | omitted |
| SHIP-PLAN-2026-11.md | L2045 | row: C97 | S242 (ledger L962, L2045) "row §7.9: C97 \\| PR #215 second delta re-reads …" | omitted |
| SHIP-PLAN-2026-11.md | L2046 | row: C98 | S243 (ledger L963, L2046) "row §7.9: C98 \\| PR #203 phone-side delta re-re…" | omitted |
| SHIP-PLAN-2026-11.md | L2047 | row: C99 | S244 (ledger L964, L2047) "row §7.9: C99 \\| After the merges of 2026-11-14…" | omitted |
| SHIP-PLAN-2026-11.md | L2048 | row: C100 | S245 (ledger L965, L2048) "row §7.9: C100 \\| PR #203 delta re-reads at `23…" | omitted |
| SHIP-PLAN-2026-11.md | L2049 | row: C101 | S246 (ledger L966, L2049) "row §7.9: C101 \\| PR #219 binding review (the r…" | omitted |
| SHIP-PLAN-2026-11.md | L2050 | row: C102 | S247 (ledger L967, L2050) "row §7.9: C102 \\| PR #219 delta re-read (the fi…" | superseded by harness-engineering (B2; OS C2) |
| SHIP-PLAN-2026-11.md | L2051 | row: C103 | S248 (ledger L968, L2051) "row §7.9: C103 \\| PR #203 reviews at `cccabf6` …" | adapted |
| SHIP-PLAN-2026-11.md | L2052 | row: C104 | S249 (ledger L969, L2052) "row §7.9: C104 \\| PR #203 narrow review of the …" | omitted |
| SHIP-PLAN-2026-11.md | L2053 | row: C105 | S250 (ledger L970, L2053) "row §7.9: C105 \\| The coordinator's own checks …" | adapted |
| SHIP-PLAN-2026-11.md | L2054 | row: C106 | S251 (ledger L971, L2054) "row §7.9: C106 \\| PR #203 at `ff4c34f` (the lan…" | adapted |
| SHIP-PLAN-2026-11.md | L2055 | row: C107 | S252 (ledger L972, L2055) "row §7.9: C107 \\| The coordinator's four checks…" | omitted |
| SHIP-PLAN-2026-11.md | L2056 | row: C108 | S253 (ledger L973, L2056) "row §7.9: C108 \\| The coordinator, reading runb…" | omitted |
| SHIP-PLAN-2026-11.md | L2058 | paragraph lead-in: Merged so far (by 2026-11-14 02:51): | S254 (ledger L974, L2058) "item §7.9: lead **Merged so far (by 2026-11-14 …" | omitted |
| SHIP-PLAN-2026-11.md | L2060-2075 | paragraph lead-in: What the binding reviews were worth. | S255 (ledger L975, L2060-2075) "item §7.9: lead **What the binding reviews were…" | adapted |
| SHIP-PLAN-2026-11.md | L2077-2083 | paragraph lead-in: The API outages of 14:55 and 15:15. | S256 (ledger L976, L2077-2083) "item §7.9: lead **The API outages of 14:55 and …" | adapted |
| SHIP-PLAN-2026-11.md | L2085-2094 | paragraph lead-in: The shutdown of 2026-11-13. | S257 (ledger L977, L2085-2094) "item §7.9: lead **The shutdown of 2026-11-13.**…" | adapted |
| SHIP-PLAN-2026-11.md | L2096-2109 | paragraph lead-in: The app restart of 2026-11-14. | S258 (ledger L978, L2096-2109) "item §7.9: lead **The app restart of 2026-11-14…" | adapted |
| SHIP-PLAN-2026-11.md | L2111-2120 | paragraph lead-in: The load rule since 04:10. | S259 (ledger L979, L2111-2120) "item §7.9: lead **The load rule since 04:10.** …" | superseded by harness-engineering (B12) |

DONE extract ems headings
