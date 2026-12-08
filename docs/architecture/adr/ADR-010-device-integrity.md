Deliverable: docs\architecture\adr\ADR-010-device-integrity.md

# ADR-010: Device integrity

## 0. Provenance of this ADR

- The device-integrity decisions below are P22's, written as decisions D1 to D11 in `docs\product\design\INTEGRITY.md` (cited `INT:line`; Appendix C is its "cloud and device dependencies" table, lines 231-241). P22 decided them from its learning record `docs\learning\P22-learning-record.md`; that record was not opened for this ADR, so P22's `H<n>` and `R<n>` numbers are carried unchecked.
- P36's decision record (`archive\.harness\P36-STATE.md`, cited `P36:line`) names this ADR and says P36 did not read Appendix C (P36:152). It lists `md-integrity` as "the device-integrity check of P22 appendix C, behind a port" (P36:26). This ADR records integrity as P22 wrote it, aligned with what P36 and ADR-007 already decided.
- Writer: session `build: write ADR-010`, Sonnet, helper of the orchestrator. It decided nothing and changed no decision. No review is started (`docs\orchestration\ORCHESTRATION.md` §1 decision 10).
- Numbering: ADR-008 is driving telematics, ADR-009 is module structure, ADR-010 is device integrity (this file). P36 had planned different numbers (P36:127); the orchestrator's assignment holds. UR numbers follow `docs\product\DEFINITION.md` §1.2 (DEF), which wins where the ADRs counted differently.
- Marks: **verified** (the cited line was read for this file), **state** (taken from a decision record as written), **inferred** (reasoned here, labelled). Device behaviour is an open risk, never a conclusion (`ORCHESTRATION.md` §6, "Code yields candidates; device evidence yields conclusions").
- Files read are listed in section 13.

## 1. Status

Decided by P22 (session 72a7472f, kind analyse, `INT:5`); settled points of the orchestrator and the user (section 5) applied as given; written up 2026-12-05. Not reviewed. Conflicts found are listed in section 11; none is resolved here.

## 2. Context

Source: `docs\plan\product-timeline.md` A1 to A12 as P22 cites them (INT:17-23, verified through INT).

The problem: the driver's own Android phone is where location, time and fuel evidence is made, and its holder has the most motive to falsify it. "No client-side flag survives a rooted or jailbroken phone" (INT:25, quoting the market study). The app cannot choose, lock or provision the phone (A3). The task (INT:29): detect and record falsified location, time and device tampering, without Play Integrity if possible, and make records tamper-evident so the evidence behind a flag and a deduction holds.

Constraints:

- **Devices.** Driver app Android on the driver's own phone (A2, A3). Employer app Android and iPhone (A2). No hardware in the car now, room kept (A4, INT-18).
- **Servers.** No big servers, no third-party cloud APIs; Play Integrity is skipped if skipping costs less than it saves, and the trade-off must be shown (A7, INT:21, 43-54).
- **Flags.** Flag with evidence; the employer confirms a deduction; the driver gets the evidence (A8). UR-10: every flag goes to the employer, pay is cut only when the employer confirms.
- **Retention.** A10 as P22 states it (INT:23); UR-8 (long-term location on our own storage server) and UR-9 (no privacy limits, raw signed fixes kept) are later and win (DEF:68-69, DEF:258).
- **User rulings that touch this ADR** (DEF §1.2): UR-9 (full transparency; no retention-driven deletion except face photos); UR-10; UR-15 (our server may fetch Google's public revoked-keys list daily); UR-20 (onboarding photos, NIC, licence, selfie); UR-28 (R1 sign-in: owner passkey, driver joins by in-person invite code or QR; paid SMS later, room kept).
- **Machinery only.** No screen is designed (X1).

## 3. Options considered

From INT §2 (verified); costs against X2 are **inferred** here.

### 3.1 Device integrity check

| Option | Verdict | Evidence | Cost against X2 (inferred) |
|---|---|---|---|
| Play Integrity | rejected (D1) | a Google service with a per-check cloud call, a 10,000-a-day default quota per Cloud project that apps outside Play cannot raise, and old-patch phones fail the STRONG verdict (INT:41, 47-52) | per-check outside call and a quota ceiling |
| Client-side root and emulator checks as the verdict | rejected (D1, D8) | "the reverse engineer always wins" (INT:41, 109) | none; no assurance |
| Do nothing | rejected (D1) | INT:41 | none; no anti-spoofing |
| Commercial RASP product, or anti-tamper as the boundary | rejected (D8) | INT:109 | licence and outside dependency |
| **Android hardware key attestation, verified off the phone by our own verifier** | **chosen (D1)** | INT:37-40 | two static public files fetched and cached; no per-check call (INT:47) |

### 3.2 What the phone's verdict is

| Option | Verdict | Evidence |
|---|---|---|
| Block unattested or rooted phones | rejected (D2) | false positives exclude legitimate users; the phones are the drivers' own (INT:67) |
| An on-device verdict or an ML score with unstudied thresholds | rejected (D7) | INT:104 |
| Trust `isMock` alone | rejected (D7) | hooks and repackaging make it lie (INT:104) |
| **Raw signals on the phone; flags computed off it; level recorded, never enforced** | **chosen (D2, D7)** | INT:56-67, 97-105 |

### 3.3 Record tamper evidence and witnesses

| Option | Verdict | Evidence |
|---|---|---|
| Unsigned local records | rejected (D4) | EMS's plain-JSON queue and unsigned payloads (INT:79) |
| Server database as the only copy | rejected (D4) | contradicts A7, A10 as P22 read them (INT:79); see conflict 2 |
| Full transparency-log service | rejected (D4) | INT:79 |
| Heads kept only on the driver's phone | rejected (D5) | INT:84 |
| **Signed hash chain, Merkle heads, witnesses hold the heads** | **chosen (D4, D5)** | INT:75-86 |

### 3.4 Trusted time

| Option | Verdict | Evidence |
|---|---|---|
| Wall clock or network-time clock | rejected (D6) | settable, "insecure, not for security" (INT:93-94) |
| RFC 3161 with an outside time authority | rejected (D6) | a third-party service under A7 (INT:94) |
| **Four times per record plus relay-signed time anchors** | **chosen (D6)** | INT:88-95 |

## 4. Decision

All of D1 to D11 are P22's (INT:5, 33-128). P22's one idea: **the driver's phone produces signed, hash-chained raw evidence and never a verdict; other parties hold the chain heads and judge. Integrity is graded, recorded and shown, never enforced as a lock-out** (INT:33). "Relay" in P22's text is the server of ADR-004 (ADR-004 SRV-26 to SRV-29, `ADR-004:153-156`, verified).

**D1. Device integrity by hardware key attestation, verified off the phone; Play Integrity not used** (INT:35-54).
- Enrolment: the driver app generates a non-exportable EC P-256 signing key, in StrongBox if present, else the TEE, bound to a verifier-issued, single-use challenge of at least 16 random bytes (INT-01).
- Verified off the phone, never on the same device (INT:38). The verifier is code in the Rust core, run on the relay (our server) and repeated in the employer app (INT-02). P36 places it in the crate `md-integrity` behind a port (P36:26).
- Checks (INT:39): every signature up to a Google attestation root (the RSA root and the ECDSA P-384 root); the revocation list (`android.googleapis.com/attestation/status`); only the first attestation extension; `attestationSecurityLevel` is TrustedEnvironment or StrongBox; the challenge matches; `attestationApplicationId` holds our package name and signing-certificate SHA-256; RootOfTrust has `deviceLocked=true` and `verifiedBootState=Verified`; `osPatchLevel` is recorded.
- What it proves: the key lives in certified hardware on a device that booted a verified, locked image, for our named, signed app. It does not prove the reported location or time (INT:40).
- **Trade-off shown (A7):** skipping Play Integrity loses Google-side signals (app-recognition verdict, licensing, recent device activity) and keeps no per-check cloud call and no quota (INT:43-54). Residual Google dependency: trust in its attestation roots and two static public files (INT Appendix C row C-1, line 235).

**D2. Integrity levels, recorded not enforced** (INT:56-67).
- Each device key carries one level: L-hardware (passes every D1 check), L-unlocked (chain valid, but `deviceLocked=false` or boot state not Verified), L-software (software-level attestation or no Google root), L-none (the device cannot attest). Every record carries the level current when it was made (INT-04).
- The app works at every level. The employer sees the level beside every flag; evidence below L-hardware is marked weaker (INT:67).
- No integrity or geofence check blocks an action in the field; each yields a flag (INT-24; EMS "flag, never block").

**D3. Per-shift attested key** (INT:69-71, INT-05).
- At each shift start a new short-lived SIGN-only attested key is generated against a new verifier challenge; the previous key signs a hand-over, so the keys form a linked chain. Rejected: one key for life.
- **ADR-007 D2 decided one key per device (ADR-007 conflict 2, ruling "stands"). DEF still lists INT-05 as R1. This is conflict 1 in section 11; it is not ruled here.** **Ruled OR-4 (2026-12-05 20:30-20:32): one key per device (ADR-007); the per-shift key of INT-05 is superseded (the definition is being amended by another session).**

**D4. Signed, hash-chained records on the phone** (INT:73-80).
- Every record (location fixes, attendance and fuel events, integrity signals, time anchors) is signed by the current device key and holds the previous record's hash: a per-device append-only chain (INT-06).
- A signed Merkle head (leaf 0x00, node 0x01) is produced at least once per shift and once per day, giving inclusion proofs for the records behind a flag and consistency proofs between heads.
- Corrections are new signed events with author and reason, never edits (INT-29).
- ADR-007 D3 and D4 now fix the record form (per-actor device signature, per-household Merkle log on the server); how P22's per-device chain and heads fit it is conflict 3 in section 11 and an open P09 task (`ADR-007:259`). Ruled OR-8: the log form (P22's per-device chain against ADR-007's per-household log) stays open for P09 to decide; the record envelope (AD-7 in ADR-009) carries ADR-007 D4's tree-head field.

**D5. Witnesses hold the heads** (INT:82-86, INT-07).
- The driver app sends each signed head to the employer app and to the relay; the relay stores heads only. A witness accepts a new head only with a valid consistency proof; a failed proof raises a hard integrity flag.
- DEF D-03 (DEF:116, as read in the grep) reuses this for the pay chain anchor in R1.

**D6. Time: the wall clock is never trusted** (INT:88-95).
- Every record carries four times (INT-08): `elapsedRealtime` with a boot id; wall time, as data only; GNSS time when available; its position after the last time anchor.
- Time anchor (INT-09): the relay signs (current chain-head hash as nonce, server time, radius) in the Roughtime manner, at shift start and end and whenever the device is online. ADR-007 D3 and ADR-002 ruling 7 already adopt this (`ADR-007:129`, `ADR-002:192`).
- Reboots and GNSS discontinuities start a new segment recorded as a time-gap event; time in an unanchored segment is marked device-claimed (INT-10).
- EMS's clock-trust windows (24 h back, 2 min forward, 240 h, 48 h) and the 120 s drift flag are measured against the nearest anchor or witness receipt time (INT-26; assumption D-5 below).

**D7. Location falsification: raw signals on the phone, flags off it** (INT:97-105).
- The phone records raw signals and no verdict (INT-11): `isMock`; provider; accuracy; speed and speed accuracy; `elapsedRealtime` age; per-satellite C/N0 spread, AGC level, satellite count, constellation set and multipath where the chipset supports them; the clock-discontinuity count; the level of D2.
- One flag engine in the Rust core (P36: `md-flags`), run in the employer app and on the server, grades flags (INT-12, INT-32). Hard flags: `isMock=true` on L-hardware; a chain or signature break; a failed consistency proof; an attestation failure at shift start; a time anchor that contradicts the chain. Soft flags: implausible speed between fixes; accuracy too good; GNSS against network provider disagreement; uniform C/N0; an AGC drop; unexplained time gaps.
- INT-33 (added after P22's own review finding): a mock fix raises a mock-location flag on every level, hard on L-hardware and soft below; it never blocks. A mock fix makes the geofence verdict unknown and is excluded from fuel path-sums (INT-27).
- Carried EMS evidence rules (INT:105; INT-21 to INT-23, INT-25, INT-28): the three-state geofence verdict, Wi-Fi BSSID corroboration, the 100 m confidence ceiling, passive crossings, coverage honesty.
- UR-10 (DEF:70): every grade, hard or soft, reaches the employer with the confirm option; nothing is deducted automatically. P22's proposal P-INT-1 (a soft flag alone never prompts a deduction) is rejected by UR-10.
- Thresholds are not learned; the soft flags are unvalidated until a field test (INT R-1).

**D8. App tamper resistance as defence in depth only** (INT:107-109).
- Releases use v2 and v3 APK signing; the verifier pins the signing-certificate SHA-256 inside `attestationApplicationId` (INT-14). Scattered root, hook and emulator checks are reported only as soft signals (INT-15).

**D9. Device binding and continuity** (INT:111-113).
- Keys are non-exportable, so copied app data cannot sign elsewhere. Reinstall, a new phone or a reset is re-enrolment, shown to the employer as a new-device-chain event linked to the old chain's last witnessed head (INT-16).
- UR-28 changed INT-16 (DEF:88): a new driver phone needs the owner's in-person approval, and the old key is revoked in the household log. ADR-007 D9 is the matching record (`ADR-007:178`).

**D10. Privacy minimisation in integrity data** (INT:115-117, INT-17).
- No ID attestation (IMEI, serial), no `uniqueId`, no fingerprinting beyond the D7 signals. Integrity data is kept no longer than its record. Under UR-9 the retention of records themselves is DEF's, not this ADR's.

**D11. The evidence package** (INT:119-121, INT-13, INT-31).
- For every flag: the flagged records; inclusion proofs to a witnessed signed head; consistency proofs to the employer-held head; the attestation chain and level at the time; the time anchors either side; the hard or soft grade with the computed reason. Verifiable offline by either app or a third party; sent to the driver on deduction (A8). The per-day evidence query is a query over the same records.

**Appendix C of P22, recorded as written** (INT:231-241):

| Need | Chosen | Option rejected |
|---|---|---|
| C-1 Device integrity | Android hardware key attestation verified by the relay and the employer app's Rust core; Play Integrity not used | Play Integrity |
| C-2 Attestation roots and revocation | fetch and cache Google's public root list and revocation status as a static download, not a per-check API | roots pinned per release with revocation updated per release (weaker against leaked keys) |
| C-3 Trusted time | relay anchors in the Roughtime manner; GNSS time as a further signal; a second operator later (INT-19) | RFC 3161 outside authority; network time |
| C-4 Witnesses | employer app plus relay | a public transparency-log service |
| C-5 Location falsification signals | platform Location, GnssMeasurement, GnssClock APIs; flags in our engine | vendor device-intelligence services |
| C-6 App identity | signing-certificate digest in the attestation | Play Integrity app verdict |
| C-7 Verifier on the employer iPhone | the Rust core's ASN.1 and X.509 path compiled for iOS, assumed feasible (D-4) | none offered |

## 5. Points settled by others, recorded as given

| Point | Settled as | Source |
|---|---|---|
| Households | Isolated from each other; UR-9 applies within a household | ADR-007 P-1 (`ADR-007:186`); brief |
| Failed attestation | The phone is not refused; its records get the lower-assurance mark and the employer is told (UR-10). This matches D2 and INT-24, and D-6 below | ADR-007 P-2 (`ADR-007:187`) |
| NADRA and licence checks | None in R1 | ADR-007 P-3 |
| Certificate pinning | **P22 does not ask for TLS or certificate pinning.** Its appendix A has no such requirement, which ADR-007 P-4 also checked (`ADR-007:189`). What P22 does pin is different: the verifier pins our app's signing-certificate SHA-256 (INT-14), and Google's attestation roots are pinned in each release (DEF INT-03, DEF:255). Neither is TLS pinning, so there is no pinning in R1 | brief; ADR-007 P-4 |
| Operator number checks | Later | ADR-007 P-5 |
| Selfies, face-check photos, onboarding documents | Stored on our server (UR-9, UR-20; ADR-004, ADR-007 D5). Face-check photos are deleted 30 days after the flag closes (UR-4, UR-9's exception). The attestation chain, not these files, is what this ADR covers; the log holds hashes, so deleting a photo does not break the chain (`ADR-007:354`) | brief; ADR-007 conflict 5 |
| R1 sign-in | Owner passkey; the driver joins by in-person invite code or QR; paid SMS later with room kept (UR-28). Enrolment of the device key (D1) follows that join | DEF:88; ADR-007 D1 |
| Revocation list | Our server may fetch Google's public revoked-keys list daily (UR-15). DEF INT-03 holds a fallback (the release-pinned list) if the fetch is disabled | DEF:75, DEF:255; ADR-004 SRV-19 |
| Verifier and app identity | The verifier runs on the server and in the employer app (INT-02); relay time anchors adopted | ADR-007 D2, D3 (`ADR-007:111-113, 129`) |

## 6. Consequences

- **What the evidence is.** Each record is signed by a hardware-bound key, chained, and its heads are held by two witnesses; tail truncation, which EMS could see only against an emailed anchor, becomes detectable (INT:86). It does not prove the reported location or time, and it does not defeat GNSS RF spoofing or Wi-Fi beacon spoofing (INT R-2).
- **Phones that cannot attest** still work and carry L-software or L-none; the employer sees the level (D2, INT-04). Evidence is weaker, not refused.
- **Cost (inferred).** No per-check cloud call and no quota; the server fetches two public files and caches them. One signature per record on the phone; the cost on budget phones is unmeasured (INT R-13).
- **Server holds more than P22 assumed.** P22 said the relay holds only heads, anchors and attestation results (INT:229); ADR-004 and ADR-007 give the server the records and the log (conflict 2, ruled by ADR-007 conflict 1).
- **Google dependency.** Trust in Google's attestation roots and two public files remains (INT:235). UR-15 allows the daily fetch.
- **Later work stays open** without a change to D1 to D11: car hardware as a signer and witness (INT-18), a second time-anchor operator (INT-19), OSNMA (INT-20), a motion cross-check (INT-30).

## 7. Requirements served

Ids and release marks from DEF §3 (INT rows, DEF:253-285, verified for INT-01 to INT-19 and INT-32, INT-33; INT-20 to INT-31 per INT Appendix A and DEF:644, 670). "R1" means in R1.

| Requirement | Release | Decision | Rulings |
|---|---|---|---|
| INT-01 enrolment key with attestation | R1 | D1 | UR-28 (enrolment follows invite) |
| INT-02 off-phone verifier (server and employer app) | R1 | D1 | ADR-007 D2 |
| INT-03 root list and revocation list | R1 | D1 | UR-15 |
| INT-04 four levels, shown to the employer at enrolment | R1 | D2 | P-INT-2 accepted (DEF:169); UR-9 |
| INT-05 per-shift key | R1 | D3 | conflict 1 |
| INT-06 signed chain, Merkle heads | R1 | D4 | UR-9; conflict 3 |
| INT-07 heads to witnesses | R1 | D5 | |
| INT-08 four times per record | R1 | D6 | |
| INT-09 relay time anchors | R1 | D6 | ADR-002 ruling 7 |
| INT-10 time-gap events | R1 | D6 | |
| INT-11 raw signals per fix | R1 | D7 | UR-9 |
| INT-12 one flag engine | R1 | D7 | UR-10 |
| INT-13 evidence package | R1 | D11 | UR-10 |
| INT-14 APK signing, pinned certificate digest | R1 | D8 | |
| INT-15 soft root, hook, emulator signals | R1 | D8 | |
| INT-16 re-enrolment, new-device chain | R1 | D9 | UR-28 |
| INT-17 minimisation | R1 | D10 | UR-9 |
| INT-21 to INT-23, INT-25, INT-27, INT-28 geofence and fix rules | R1 | D7 | |
| INT-24 never block | R1 | D2 | UR-10 |
| INT-26 clock-trust windows against the anchor | R1 | D6 | |
| INT-29 corrections are new events | R1 | D4 | |
| INT-31 per-day evidence query | R1 | D11 | |
| INT-32 one flag engine for every consumer | R1 | D7 | |
| INT-33 mock flag at every level | R1 | D7 | UR-10 |
| INT-18 car hardware as signer | later | none | A4 |
| INT-19 second anchor operator | later | none | |
| INT-20 OSNMA | later | none | |
| INT-30 motion cross-check | later | none | DEF:670 |

## 8. Dependencies on other ADRs and documents

- **ADR-001 (client technology).** Must reach Keystore, StrongBox, Location and GNSS APIs from its stack; the iPhone employer app must run the verifier (INT D-4). Not re-read here.
- **ADR-002 (local-first data).** Holds the record log and the relay's anchor role (`ADR-002:132, 192`, verified in the grep). Re-enrolment and a new device id need a rule (`ADR-002:162`, cited by the grep).
- **ADR-004 (small server).** SRV-19 (daily revoked-keys fetch), SRV-26 (server verifies attestation), SRV-27 (per-household Merkle log), SRV-28 (time anchors), SRV-29 (flag engine on the server) (`ADR-004:146, 153-156`, verified in the grep).
- **ADR-005 (notifications).** Carries the employer notice for a lower-assurance mark, a hard flag and a new-device chain. Not read here.
- **ADR-007 (identity and keys).** D2 (key, attestation, level), D3 (signed records, time anchors), D4 (log), D9 (new device), P-2 and P-4. Read in full.
- **ADR-008 (driving telematics, P38).** Reads motion sensors for driving events (DEF:670); the integrity engine stays separate. Not read.
- **ADR-009 (module structure).** Places `md-integrity` and `md-flags`; this ADR assumes P36:26 and P36:32 stand.
- **Face checks (FACE-03, FACE-05, FACE-07).** Match against the on-phone embedding; independent of this ADR except for the level shown beside a flag.

## 9. Open risks

Device claims are for build and field tests; none is a conclusion. Source: INT Appendix D (INT:243-268), carried as written.

**Device evidence**
- INT R-7: the share of drivers' phones with TEE or StrongBox, GNSS-measurement support, battery cost of raw GNSS, OEM time quirks. The market signal "a fix with no matching satellite-measurement stream suggests a software-generated fix" is UNVERIFIED and not one of D7's flags (INT:262).
- INT R-13: verification cost and per-shift key generation time on budget phones are unmeasured.
- INT D-3 (assumption): most drivers' phones launched with Android 8 or later; if not, more drivers sit at L-none and evidence weakens.
- INT R-10: reboots and offline stretches create unanchored time a driver could exploit; they are marked device-claimed.

**Design risks**
- INT R-1 (high): the thresholds for soft flags were not learned; their scoring is unvalidated. DEF still routes every grade to the employer (UR-10), so the risk is carried by the employer's confirmation, not removed.
- INT R-2: GNSS RF spoofing and Wi-Fi beacon spoofing are invisible to software and give fake tracks with no hard flag. Settled by in-car hardware later (INT-18).
- INT R-3: no formal threat model. INT R-4: Magisk DenyList, Zygisk and leaked-keybox attacks not covered. INT R-5: Play Integrity details and OSNMA known only from search summaries.
- INT R-6: leaked attestation keys let a rooted device forge L-hardware until revocation, which takes "several days" or longer; the daily fetch (UR-15) narrows it.
- INT R-9: a single time-anchor operator cannot be proven to lie; INT-19 later.
- INT R-11: Play Store policy for background location and a declared monitoring app (A12) is not studied.
- INT R-12: P22's state file author did not read the EMS inventory and other sources; the successor traced them without re-examining decisions.
- INT R-8 (legal): false positives leading to pay deductions harm drivers; labour-law risk is unknown and needs Pakistani legal advice.
- **iPhone enrolment of employer devices.** P22's appendix A has no iOS attestation requirement; INT D-4 only assumes the verifier runs on the iPhone. ADR-007 D2 adds App Attest for iOS key enrolment. The two are compatible but the iOS side is not a P22 decision (inferred; see conflict 4).
- **Not read for this ADR:** P22's learning record and its H and R numbers; ADR-001, ADR-005 and ADR-008; the EMS inventory and market study lines P22 cites (carried as P22 marked them).

## 10. Proposals and assumptions

- P22's proposals: P-INT-1 (a soft flag alone never prompts a deduction) is **rejected by UR-10** (DEF:70); P-INT-2 (show the employer the integrity level at hiring) is **accepted** (DEF:169, INT-04). No new proposal is added by this write-up.
- Assumptions carried (INT:247-252): D-1 fetching Google's public root and revocation files is acceptable under A7 (now covered by UR-15 for the revocation list); D-2 a small relay run by the product exists (ADR-004 provides it); D-3 above; D-4 the verifier runs on the iPhone employer app; D-5 EMS's trust windows are measured against the anchor; D-6 "an attestation failure at shift start" means a failing check, not a device that has been L-none or L-software since enrolment (DEF D-19, DEF:132, adopts this reading).

## 11. Conflicts found

Listed, not ruled. Quotes are exact where marked.

**1. (Ruled OR-4: one key per device; INT-05 superseded.)** **One key per device (ADR-007) against one key per shift (INT-05).**
- ADR-007 D2 (`ADR-007:101`): "Each phone generates a non-exportable P-256 signing key at enrolment." ADR-007 conflict 2 (`ADR-007:301-305`) ruling: "One hardware key per device; INT-05 is superseded."
- INT-05 (`INT:185`, DEF:257): "At each shift start a new SIGN-only attested key is generated against a fresh challenge and the previous key signs the hand-over." DEF:644 still says "hardware-attested keys rotated per shift", and DEF still lists INT-05 as R1.
- INT-04, INT-06 and INT-16 are worded around the key that signs (current key; old chain). Which keys exist in R1 is open between the ADR and the definition.

**2. P22: "The relay never holds records" against the server holding them.**
- `INT:229`: "The relay never holds records, only heads, anchors and attestation results (D5, D6; A7)." ADR-004 SRV-27 and ADR-007 D4 have the server append every signed record to a per-household log. ADR-007 conflict 1 ruled "stands" (UR-8, UR-9, ADR-002 D4; "UR-7" removed, ruled OR-11: DEFINITION section 1.2's UR-7 is the no-pause rule). Listed for completeness; D4 and D5 of this ADR read "relay stores heads only" as superseded by that ruling (inferred).

**3. (Ruled OR-8: open for P09 to decide.)** **Chain form: P22's per-device chain and per-device Merkle heads against ADR-007's per-household log.**
- INT-06: per-device, signed by the device key, a head at least once per shift and once per day. ADR-007 D4: "per-household append-only Merkle log ... signed tree heads with an Ed25519 server key". ADR-007 conflict 3 ruling: P09 sets one record and log form, starting from ADR-007 D3/D4. Until then the byte form is open (`ADR-007:259`). D5's witness rule (head accepted only with a consistency proof) is also in ADR-004 SRV-27.

**4. (Ruled OR-3: Play Integrity is not used anywhere; Android app identity is hardware key attestation against Google's revoked-keys list (UR-15) plus our signing-certificate digest (INT-14); ADR-007 D2, its ruling line and conflict 11 now agree.)** **Play Integrity: rejected by P22, named in ADR-007's ruling.**
- INT D1 (`INT:41`): "Play Integrity ... not used". ADR-007 D2 (`ADR-007:110`): "Play Integrity is not used for identity." ADR-007 D2's ruling line (`ADR-007:113`) and conflict 11 (`ADR-007:368`): "App identity is checked through attestation (Play Integrity, App Attest), which meets INT-14." The two ADR-007 lines disagree with each other. P22's own INT-14 meets app identity through the signing-certificate digest in `attestationApplicationId` (INT:109, C-6) without Play Integrity. This ADR follows P22 and does not rule on the ADR-007 wording. (iOS: App Attest is named in ADR-007 only; P22 has no iOS attestation decision.)

**5. Revocation list: pinned fallback and the user's yes.**
- DEF INT-03 (DEF:255): roots pinned in each release; the relay fetches the list; "if the user says no, the verifier uses only the list pinned at release." UR-15 (DEF:75) is the user's yes. P22's C-2 prefers fetch and cache. No conflict in outcome; the fallback text in DEF is now moot, and whether the pinned-roots fallback stays is for the definition's owner (inferred).

**6. (Ruled OR-12: selfies, face-check photos and onboarding documents are stored on our server; the integrity crate does not own those files.)** **Selfies and documents on the server against P22's "relay never holds records" and INT-17.**
- INT-17 (INT:197): "integrity data is kept no longer than its record." UR-9 and UR-20 store selfies and documents; face photos go after 30 days (UR-4). INT D10 does not cover selfies; no conflict found for integrity data itself. Listed so ADR-009's storage ports do not assume the integrity crate owns them (inferred).

**7. (Ruled OR-1: the driver's phone produces signed evidence, never verdicts; flags and pay effects are computed on the employer's phone and our server; AD-8 in ADR-009 amended.)** **P36 placement of the flag engine against INT-12.**
- INT-12 (DEF:264): the flag engine runs "in the employer app and on the relay". P36 AD-8 conflict 7 (`P36:99`): "The flag engine (`md-flags`) runs on the phones where the evidence originates. The server runs the same crate only for evidence that phones cannot see." P36's proposal X3 (`P36:161`) asks for it on the employer's phone as well as the driver's. P22 puts the engine on the employer app and the server, never the driver's phone (D7: "the phone records raw signals and no verdict", INT:99). The driver's phone running it would conflict with D7. Not ruled here.

## 12. Journal (decisions / ruled out / corrections)

- Written from INTEGRITY.md (all of it), archive\.harness\P36-STATE.md, ADR-007, and grepped lines of DEFINITION, ADR-002 and ADR-004. No decision added, changed or dropped.
- Ruled out: reading the P22 learning record, the other ADRs in full and the EMS sources; the brief did not ask for them.
- Correction noted: ADR-007 P-4 says P22's appendix A has no TLS-pinning requirement; confirmed here against INT Appendix A (INT:177-213, no such id), so the answer to "does P22 ask for pinning" is no.

## 13. Files read

`docs\orchestration\ORCHESTRATION.md` (in full); `archive\.harness\P36-STATE.md` (in full); `docs\architecture\adr\ADR-007-identity-keys.md` (in full); `docs\product\design\INTEGRITY.md` (in full); `docs\product\DEFINITION.md` lines 55-110 plus grepped INT, UR and D-row lines; grepped lines of `docs\architecture\adr\ADR-002-local-first-data.md`, `ADR-004-small-server.md` and the first lines of `ADR-001-client-technology.md`.
- 20:35 (clock): rulings OR-1, OR-3, OR-4, OR-8, OR-11, OR-12 recorded against conflicts 1, 3, 4, 6, 7 and D5's note; "UR-7" in conflict 2 corrected. Open for P09, not decided: the log form.

DONE 2026-12-05 20:30:17 +0500
