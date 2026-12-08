# ADR-007: Identity, keys and encryption

Deliverable of the build helper `build: ADR-007 write-up`. Decisions are P35's, fixed in `archive\.harness\P35-STATE.md` (cited `P35:Lnn`); this file changes none. Rulings P-1 to P-5 are the orchestrator's, all ACCEPTED. Learning-record numbers (`#n`) are P35's own (`docs\learning\P35-learning-record.md`) and were **not re-read** for this write-up. Marks: **verified** = the cited line was read for this file; **state** = taken from the decision record as written; **inferred** = reasoned here and labelled.

## 1. Status

Proposed by P35 (session `analyse: P35 learn-identity-keys`); written up 2026-12-05. Not reviewed (no review sessions, ORCHESTRATION.md §1 decision 10). Eleven conflicts with the design papers and the user's words are listed in section 12; none is resolved here.

## 2. Context

Source: `docs\plan\product-timeline.md` (PT) §3.0.

The problem: who a person is, which key signs what, who may read what, and how a record stays usable as evidence when an employer and a driver disagree. The constraints:

- **Users and devices.** Pakistan; English and Urdu (A1, PT:77). The driver app is Android. The employer app is Android and iPhone (A2, PT:78). Only the driver's own phone is used, never an employer-supplied phone (A3, PT:79).
- **Money.** The app holds and pays money (A5, PT:81). UR-14 ruled that R1 has no payments partner: the app records payments made by bank or wallet.
- **Data and servers.** Data lives on the phones, with no big servers, low running cost, 10,000 to 30,000 users, and no third-party cloud APIs (A7, PT:83).
- **Flags and deductions.** The app flags with evidence. The employer confirms a deduction and the driver is told with the evidence. Disputes happen outside the app (A8, PT:84).
- **Retention.** Location 90 days, other records 2 years (A10, PT:86).
- **Technology.** The architects choose it; the core is Rust (A11, PT:87).
- **Machinery only.** No UI is designed (X1, PT:91).
- **User rulings of 2026-12-05** (`.harness\ORCHESTRATOR-STATE.md:17-38`, read as data):
  - UR-1 forbids Google cloud map APIs; the phone's own location services are allowed.
  - UR-4: face-check photos are deleted 30 days after the flag closes (corrected from UR-3, ruled OR-11).
  - UR-8: location is kept long term on our own cheap-storage server.
  - UR-9: no privacy limits, fully transparent.
  - UR-10: every flag goes to the employer, and pay is cut only when the employer confirms.
  - UR-15: our server may fetch Google's public revoked-keys list daily.
  - UR-18: no gateway in R1; bank, wallet and cash payments follow a handshake (employer entry, driver confirmation).
  - UR-19: advances and loans in employer-set instalments, with final pay calculated automatically.
  - UR-20: onboarding collects photos, NIC, licence and selfie.
  - UR-23 and UR-24: owner notifications and traffic alerts through our server.
  - UR-26: no in-app call or chat in R1.
  - UR-27: driver profiles across households are not R1, but room is kept.

The eight design papers (P21 to P28) already assume parts of this ADR: a signed record per event (WF-03, PAY-020), a device key per phone (INT-01), consent and pay hash chains (PRV-005, PAY-026), and household isolation (PRV-001). Section 12 shows where they and P35's decisions differ.

## 3. Options considered

The options are those P35 weighed, with the reason for each rejection from `P35:L8-L71` (state). The cost against X2 (efficiency, low operating cost) is **inferred** here from those reasons; no measurement exists (Decision 1 forbids experiments).

### 3.1 Sign-in

| Option | Verdict | Evidence | Cost against X2 (inferred) |
|---|---|---|---|
| Third-party identity provider | rejected | A7 and UR-1 (`P35:L9`) | adds an outside API and a per-user fee |
| Passwords | rejected | #7: the weakest option, nothing gained (`P35:L9`) | a password store and reset flow to run |
| SMS-only sessions | rejected | #7: PSTN is a "restricted authenticator", SIM-swap risk (`P35:L9`) | an SMS cost on every session |
| SMS code to enrol, then a device-bound key; employer passkey as second factor (P35's choice) | **moved to later** by the user's answer on conflict 8 | #5, #7, #9, #14 (`P35:L8`) | an SMS cost at enrolment and recovery; routine sign-in costs none |
| **Owner passkey; driver joins by in-person invite code or QR; then a device-bound key** | **chosen for R1** (the user's answer, conflict 8) | #5, #7, #14 | no SMS cost and no outside gateway (inferred) |
| Operator silent verification (CAMARA) as the R1 primary | rejected for R1; proposal P-5, later option | #9: per-operator onboarding, unknown coverage (`P35:L9`) | unknown (operator prices not read, `P35:L124`) |

### 3.2 Authenticating records

| Option | Verdict | Evidence | Cost against X2 (inferred) |
|---|---|---|---|
| Server-side records, no client signatures | rejected | the server could forge a confirmation, which fails UR-18 "cannot be forged or denied" (`P35:L33`) | cheapest |
| HMAC with a shared key | rejected | #13: a MAC cannot prove origin to a third party (`P35:L33`) | cheap |
| Blockchain or third-party notary | rejected | A7, cost, X2 (`P35:L33`) | recurring fees and an outside dependency |
| **A record signed by the author's hardware-bound device key** | **chosen** | #3, #8, #13, #14, #15 (`P35:L12-L33`) | one signature per record; no recurring cost |

Curve: P-256 for device keys. Reason: the Secure Enclave supports only P-256 and StrongBox does not list Curve25519 (#3, #14). Ed25519 stays allowed for server-side keys (`P35:L16`).

### 3.3 Tamper evidence

| Option | Verdict | Evidence | Cost against X2 (inferred) |
|---|---|---|---|
| Plain hash chain only | rejected | #13: no compact proofs, and a fork is not checkable across parties (`P35:L38`) | cheapest |
| Public external log | rejected | A7, cost (`P35:L38`) | an outside dependency |
| **Per-household Merkle log with signed tree heads and witnessing by the parties** | **chosen** | #13: split views need witnesses (`P35:L35-L37`) | one hash and one signature per record on the server; proofs are small |

### 3.4 Encryption

| Option | Verdict | Evidence | Cost against X2 (inferred) |
|---|---|---|---|
| End-to-end encryption of records | rejected for R1 | the server must verify final pay, run the watchdog (UR-23), send traffic alerts (UR-24) and store location (UR-8); UR-9 removes any privacy reason (`P35:L62`) | would force every computation onto phones |
| Certificate pinning | not in R1 (P-4) | #6, #11: OWASP and Apple advise against it unless needed; bypassable on a rooted phone; a pin outage locks out every phone (`P35:L59`) | operating risk of a pin outage |
| **TLS 1.3, server per-object encryption, hardware-wrapped local database** | **chosen** | #6, #8, #11 (`P35:L58-L61`) | platform features only |

### 3.5 Device loss and recovery

| Option | Verdict | Evidence |
|---|---|---|
| Escrow of signing keys on the server | rejected: the server could forge records (`P35:L71`) | — |
| HSM vault for user keys with a PIN | rejected: needed only for end-to-end data, which D7 does not have (#10, `P35:L71`) | — |
| **Re-enrol a new key; employer approval; revocation record; recovery codes** | **chosen** (`P35:L67-L70`) | #5, #7 |

## 4. Decision

All of this is P35's, except the passages marked "orchestrator's ruling" and the user's answer on conflict 8 (D1, D2, D3, D5, D6, D9). Text in parentheses is the line it came from in `archive\.harness\P35-STATE.md`.

**D1. Sign-in without a third-party identity provider** (`P35:L8-L10`).
- **R1 (the user's answer on conflict 8, applied by the orchestrator, 2026-12-05; replaces P35's SMS-code enrolment):**
  - The owner signs up with a passkey through the platform credential managers (Android Credential Manager, Apple AuthenticationServices) (#5, #7 AAL2, #14).
  - The driver joins by an in-person invite code or a QR code shown on the owner's phone.
  - Once a device is enrolled, routine sign-in is a device-bound key (D2, D8).
  - No SMS is sent in R1.
- **Later, with room kept (not built):** paid SMS sign-in. R1 keeps a phone-number field on the account and an SMS-verifier interface. When built, the server checks the number with an SMS one-time code (6 or more digits, single use, 10 minutes, generated and checked only on the server; SMS Retriever on Android; #9, #7) and applies P35's abuse controls (#9): an allow-list of served countries, rate limits per number, prefix and device, exponential back-off, and monitoring of the one-time-code conversion rate.

**D2. One hardware key per device per person, and that key is the signer** (`P35:L12-L19`).
- Each phone generates a non-exportable P-256 signing key at enrolment. On Android it is in the Keystore (StrongBox if present, else the TEE). On iOS it is in the Secure Enclave with `.privateKeyUsage` (#3, #8, #14).
- **Android attestation** is verified on our server:
  - the chain to Google's roots (the RSA root and the 2026 EC root);
  - a fresh challenge;
  - the first extension only;
  - a check of RootOfTrust and security level;
  - the revocation list, which our server fetches daily (UR-15, #3).
- **iOS** uses App Attest with its 12-step server validation, and the receipt is stored (#14).
- The attestation result (security level, boot state) is stored in the enrolment record as evidence of strength, not as a gate. Ruling P-2 applies (section 5).
- Play Integrity is not used anywhere in the product (`P35:L19`; P22; no third-party cloud APIs; ruled OR-3).
- **Verifier and app identity (orchestrator's ruling on conflict 11, 2026-12-05; this replaces the former "server only" reading; corrected by ruling OR-3, 2026-12-05 20:30-20:32).**
  - The attestation verifier runs on the server and in the employer app (INT-02).
  - Android app identity comes from hardware key attestation, checked against Google's revoked-keys list (UR-15), plus our signing-certificate digest (INT-14). iOS app identity comes from App Attest. Play Integrity is not used.

**D3. Records are signed by the actor's device key; handshakes are two signed records** (`P35:L21-L33`).
- Every ledger-relevant event is one record signed by its author's device key. This covers:
  - salary paid (bank, wallet or cash), the receipt upload, the driver's confirmation and deductions;
  - the employer's confirmation of a flag (UR-10);
  - advances and loan and instalment terms;
  - onboarding, and device add and revoke.
- The signature covers exact canonical bytes (#13, #15):
  - deterministic CBOR (or JWS compact over exact bytes);
  - a record-type tag;
  - household id, author id and device-key id;
  - a per-device counter;
  - the hash of the author's previous record;
  - the author's clock time (a claim, not proof, unless covered by a relay time anchor, below);
  - payload hashes.
- **Relay time anchors (orchestrator's ruling on conflict 11, 2026-12-05):** the relay signs time anchors over the chain-head hash (INT-09), and the clock-trust windows use them (INT-26). This is consistent with ADR-002 ruling 7.
- A receipt photo or PDF is stored on the server and its SHA-256 is inside the signed record (UR-18).
- The algorithm is pinned per key. There is no `alg` choice and "none" is rejected (#13).
- **Handshake (UR-18, UR-19).**
  - The employer's entry E is signed by the employer's device.
  - The driver's acknowledgement D signs hash(E) with a decision of confirm or dispute. Both signatures are kept with the record.
  - Final pay (ruled OR-2, 2026-12-05 20:30-20:32): the employer's device computes it from signed records only and signs it as a record that lists the hashes of its inputs; the server verifies it (AD-8 in ADR-009), and either party can recompute it. This replaces the former "computed and signed by the server".
- **"Provably theirs".** Money confirmations and flag confirmations use a key that needs per-operation user authentication (Android `setUserAuthenticationParameters` per operation with BiometricPrompt and CryptoObject; iOS access control with user presence). A signature shows the device key and that the device's owner unlocked it. It does not prove who held the phone.

**D4. A tamper-evident log per household** (`P35:L35-L38`).
- The server appends every signed record to a per-household append-only Merkle log. It uses RFC 9162 hashing (leaf 0x00, node 0x01), signed tree heads with an Ed25519 server key, and inclusion and consistency proofs (#13).
- **Open (OR-8):** the log form (P22's per-device chain against this per-household log) stays open for P09 to decide; the record envelope (AD-7 in ADR-009) carries this decision's tree-head field.
- Each client stores the last tree head it has seen and checks consistency on each sync.
- Each new record quotes the latest tree head its author has seen. The owner's and driver's devices therefore witness each other, and a rewritten or split history shows up as a failed consistency check on one side (#13).

**D5. Onboarding identity (UR-20)** (`P35:L40`).
- The driver's device enrols its key first.
- The NIC front and back, driving licence and selfie are then uploaded over TLS and stored on our server.
- The driver signs an onboarding record holding the SHA-256 of each document and the device-key id. The employer's acceptance record countersigns it.
- **Orchestrator's ruling on conflict 5 (2026-12-05), replacing the former line "the selfie hash is the reference that face checks compare against":**
  - The NIC, licence and selfie are stored on the server (UR-20, UR-9 and UR-5 supersede FACE-CHECKS.md:287 and PRV-020).
  - The selfie hash belongs to the onboarding record; it is not the match reference.
  - These files belong to server storage (ADR-004 D4), not to the integrity crate (ruled OR-12).
  - Face matching still uses the on-phone embedding (FACE-05, FACE-07).
  - Enrolment for face checks still starts with the employer's in-person code (FACE-03).
- The documents are not checked against NADRA or the licensing authority in R1 (ruling P-3). The record proves only what was submitted, by whom and when.

**D6. Roles and household isolation** (`P35:L42-L55`).
- The tenant is the household.
- R1 roles (orchestrator's ruling on conflict 7, 2026-12-05, replacing "household member, a reduced owner"):
  - **owner**: one or more per household, with equal rights;
  - **delegate**: invited by an owner and limited as PRV-002 says (only the record types the owner names);
  - **driver**.
- Money entries come from an owner; confirmations come from the driver.
- Roles are resource-scoped: granted on a household. Records follow ownership, with ReBAC parent-child (#12).
- The server enforces on every request, deny by default, as close to the data as possible: query-level filtering by the caller's household ids, object-level checks against IDOR, and 404 (not 403) for cross-household access (#12). Client-side checks are for display only.
- UR-9 applies inside a household: the owner sees everything about their driver, including long-term location (UR-8). Isolation between households stays (ruling P-1, section 5).
- The schema allows one driver to hold roles on several households (UR-27 keeps room). R1 allows one active household per driver (assumption A-2).

**D7. Encryption** (`P35:L57-L62`).
- **In transit:** TLS 1.3 by default; TLS 1.2 only with ECDHE and AEAD; plain HTTP refused rather than redirected; 0-RTT off; idempotency keys on money writes (#11); Android cleartext stays off (#6). **No certificate pinning in R1** (ruling P-4).
- **At rest, server:** volume encryption, plus per-object encryption of documents, photos and receipts under server-held keys that are rotated. Face photos are deleted 30 days after the flag closes (UR-4). Location is kept long term on our own storage server (UR-8).
- **At rest, phone:** the local database is encrypted with a key wrapped by a Keystore or Secure Enclave key, in the "after first unlock" class so background location upload works (#8). The signing keys of D2 are separate keys.
- **No end-to-end encryption in R1.** Room is kept: a later chat can add per-device X25519 or P-256 agreement keys and the Signal pattern (X3DH/PQXDH, Double Ratchet, Sesame) without touching D2 to D4 (#1, #2, #5).

**D8. Sessions bound to the device key** (`P35:L64`).
- Access tokens are short-lived (minutes). Refresh is by a fresh device-key signature over a server nonce. No long-lived bearer refresh token is stored on the phone (#7 section 5, #11).
- Re-authentication follows AAL2 (#7): a 24-hour overall limit for employers, with step-up for money actions under D3. For drivers the refresh runs silently, because background location upload must keep running.

**D9. Device loss, new device, recovery** (`P35:L66-L71`).
- Signing keys are never backed up (#3, #8). Data comes back from the server.
- New driver device (R1, the user's answer on conflict 8): the owner's in-person approval, which adds the new key by an approval record, plus a notification to both parties (#7 sections 4.1.2 and 4.6). The old key gets a revocation record in the log. The SMS code P35 added is later.
- Employer: the synced passkey (#5) or a second enrolled device, plus saved recovery codes (64-bit, hashed, single use; #7 section 4.2). The SMS code P35 added is later.
- Past records stay valid: the log proves each was signed while its key was active.

## 5. The orchestrator's rulings (all ACCEPTED)

| Id | Ruling | What it changes in section 4 |
|---|---|---|
| P-1 | UR-9 ("no privacy limits") applies within a household. Households stay isolated from each other. | Confirms D6. |
| P-2 | A phone that fails attestation is not refused. Its records are marked lower-assurance, and the employer is told (UR-10). | Confirms D2's "evidence, not gate" and adds the employer notice. |
| P-3 | No checking of NIC or licence against NADRA or the licensing authority in R1. | Confirms D5. |
| P-4 | Certificate pinning only if the device-integrity design (P22) asks for it. | Confirms D7. Checked: P22's appendix A has no TLS-pinning requirement. INT-14 pins the app's signing certificate (`INTEGRITY.md:194`), which is a different control. **verified** |
| P-5 | Operator silent number checks are a later option. | Confirms D1's rejection for R1. |

## 6. Consequences

- **Evidence.** Every money, flag and onboarding event has a signature from a hardware-bound key, and the household's Merkle log lets either party detect a rewritten history. It does not prove who held the phone; per-operation user authentication narrows this (`P35:L32`, `L119`). *(state)*
- **Cost (inferred).** R1 sends no SMS; paid SMS sign-in is later. TLS and platform key stores cost nothing per user. The server now holds records, documents, receipts and the log (D3, D4, D5). That is more server storage than A7 and the papers assumed (conflict 1).
- **No third-party identity.** R1 needs the platform credential managers for the owner's passkey (an outside connection, inferred) and no SMS path (conflict 8). The driver's first enrolment needs the owner in person.
- **Evidence from phones that cannot attest.** Such phones enrol but carry lower assurance (P-2). The employer is told, so the employer decides what that is worth. *(state)*
- **Forgery by the server is ruled out** by client signatures. The employer can still add a driver key (D9); the driver's old device sees the add record. *(state)*
- **Later work stays open.** A chat channel, a cross-household driver profile and a payment-gateway identity can be added without changing D2 to D4 (IDK-19).
- **Other documents change.** If the user's rulings stand, several paper requirements need an update (section 12).

## 7. Requirements served

IDK ids are P35's requirement outline (`P35:L73-L93`). Each is traced to appendix A ids of the design papers; the match is by topic and partial where section 12 says so (**verified**: ids and lines read).

| IDK | Requirement (short) | Appendix A ids it serves or touches |
|---|---|---|
| IDK-01 | Phone number verified by a server SMS code (later; R1 keeps the phone-number field and the verifier interface; R1 sign-up is the owner passkey and the driver's invite code or QR) | none; no paper has a sign-in requirement (gap) |
| IDK-02 | SMS abuse controls (later, with IDK-01) | none; gap |
| IDK-03 | Non-exportable P-256 key per device and person, level recorded | INT-01, INT-04, INT-05 (conflict 2) |
| IDK-04 | Android attestation verified on the server; iOS App Attest | INT-02, INT-03, INT-04, INT-14 (`INTEGRITY.md:182-194`) |
| IDK-05 | Employer passkey, with sign-count regression logged | none; gap |
| IDK-06 | Every ledger event a signed, canonical record | INT-06, INT-29 (`INTEGRITY.md:186, 209`), PAY-003, PAY-005, PAY-020 (`PAY-LEDGER.md:163, 165, 180`), WF-01 to WF-03 (`WORKFLOW.md:110-112`), FUEL-001 (`FUEL-MILEAGE.md:285`) (conflict 3) |
| IDK-07 | Per-operation user authentication for money and flag confirmations | RWD-08 step-up (`REWARDS.md:176`), PAY-012 (`PAY-LEDGER.md:172`) |
| IDK-08 | Handshake pair for payments, advances, loans, deductions | PAY-011, PAY-012 (`PAY-LEDGER.md:171-172`), PAY-010 |
| IDK-09 | Receipt on the server, SHA-256 in the signed entry | WF-25 (`WORKFLOW.md:134`), FUEL-001 (conflict 1) |
| IDK-10 | Final pay as a computation record signed by the employer's device and verified by the server (ruled OR-2; was "server-signed") | PAY-008, PAY-010 (`PAY-LEDGER.md:168, 170`) |
| IDK-11 | Per-household Merkle log, signed heads, client checks | INT-06, INT-07, INT-13 (`INTEGRITY.md:186-187, 193`), PAY-026 to PAY-029 (`PAY-LEDGER.md:186-189`), FUEL-016 (`FUEL-MILEAGE.md:300`), PRV-005, PRV-029 (`PRIVACY.md:260, 284`) (conflicts 3, 4) |
| IDK-12 | Onboarding record: NIC, licence, selfie hashes | PRV-020 (`PRIVACY.md:275`), PRV-025 (`:280`), FACE-03 (`FACE-CHECKS.md:228`) (conflict 5) |
| IDK-13 | Household tenancy, roles, deny by default, 404 across households | PRV-001, PRV-002 (`PRIVACY.md:256-257`) (conflict 7) |
| IDK-14 | TLS 1.3, no HTTP, no 0-RTT, no pinning | PRV-010 (`PRIVACY.md:265`) only; otherwise gap |
| IDK-15 | Per-object server encryption; face-photo 30-day deletion | PRV-015 (`PRIVACY.md:270`), FACE-12 (`FACE-CHECKS.md:237`) (conflict 9) |
| IDK-16 | Local database encrypted with a hardware-wrapped key | FACE-07 (`FACE-CHECKS.md:232`, template key only) (conflict 6) |
| IDK-17 | Short tokens, refresh by device-key signature | none; gap |
| IDK-18 | New-device flow, revocation record, employer recovery codes | INT-16 (`INTEGRITY.md:196`) |
| IDK-19 | (later) chat, cross-household driver profile, payment-gateway identity | RWD-11, RWD-17 league relay (later, `REWARDS.md:179, 185`) |

## 8. Dependencies on other ADRs

Numbers from `docs\plan\product-timeline.md:177-184`. Only ADR-002, ADR-003 and ADR-006 exist as files; none was read for this write-up, so all of these are assumptions.

- **ADR-002 (local-first data).** Assumed to store signed records and log heads on the phone and sync them. Conflicts 1, 3 and 4 depend on what it decides.
- **ADR-004 (small server).** Assumed to host the log, the attestation check and the daily revocation fetch, in Pakistan if PRV-023 holds (`PRIVACY.md:278`). P35 states no hosting place.
- **ADR-005 (notifications).** Assumed to carry device-add, recovery, dispute and lower-assurance notices.
- **ADR-006 (money movement).** Assumed to define the record types of D3.
- **ADR-001 (client technology).** Must reach Keystore, BiometricPrompt, the Secure Enclave and App Attest from its stack. The iPhone employer app must verify records (INT D-4, `INTEGRITY.md:250`).
- **P22 (INTEGRITY.md).** May use the attestation result. Time anchors and the app-identity check (INT-09, INT-14) are adopted by the orchestrator's ruling on conflict 11 (D2, D3).
- **P24 (FACE-CHECKS.md).** Matches against the on-phone embedding, not the selfie hash (conflict 5, orchestrator's ruling).
- **P38 (driving performance, UR-22).** Only adds record types.
- **PRIVACY consent log (PRV-005).** Consent events are not in D3's list of covered events. Assumes they use the same record form.

## 9. Open risks

Device claims below are for build and field tests on the drivers' phones; none is a conclusion (DOC section 6, L157). Source `P35:L112-L125` (state).

**Device claims**
- StrongBox and TEE availability on low-cost Android phones.
- The share of attestation results that reach Google roots on those phones.
- BiometricPrompt reliability.
- Whether background token refresh and upload survive on those phones.
- App Attest support on older iPhones.

**Other risks**
- **Shared or handed-over phones, and coercion.** A signature proves the key and the unlock, not the person. It is weakest for cash acknowledgements. NIST (#7) says to assume sharing.
- **SIM swap and number recycling** on SMS sign-in and recovery (#7, #9) applies only once paid SMS sign-in is built (later). The owner's in-person approval limits the damage for drivers.
- **Legal value of the signatures as evidence in Pakistan is unknown** (inferred; no legal source was read). Certainty: low. This belongs to the privacy and law owner.
- **Employer-side abuse.** The employer approves a driver's new devices, so an employer could add a key. The driver's old device sees the add record and the server logs everything. The risk remains.
- **Clock claims** in records are not proof unless covered by a relay time anchor. Order comes from the log only.
- **Record and log form (orchestrator's ruling on conflict 3).** Four chain forms exist (INT-06, PAY-026, FUEL-016, PRV-005) beside D3/D4. **P09 task:** set one record and log form across ADR-002 and ADR-007, starting from ADR-007 D3/D4. Until then the byte format of a record is open. Ruled OR-8: the form (P22's per-device chain against ADR-007's per-household log) stays open for P09; ADR-010 says the same.
- **Hosting place** is open (conflict 6); P09 lists options for the user.
- **Learning gaps (P35 record):**
  - WebAuthn section 7.2 steps 7 onward, and sections 13 and 14, were not read verbatim.
  - The MASVS control text and the MASTG authentication-architecture chapter (token and refresh guidance) were not read.
  - Not studied: OPAQUE, COSE and JSON canonicalization (RFC 8785), witness and gossip protocols, NIST constrained RBAC and separation of duty, operator coverage and SMS prices.
- **Not read by P35, read for this write-up:** PT section 3.0, the design papers' appendices and the P12 review. Their findings are section 12. P12 had already found the same pattern of chains and signatures in other papers (`archive\docs\product\reviews\P12-design-review-all.md:121`, OR-2: "Deleting or compacting chained records breaks the chain's tamper evidence unless the design says how"). This ADR's log and the 90-day location retention meet at that point (conflict 9).
- **Unread inputs.** The learning-record numbers (#n) and the three other ADR files were not read here. OR-6 of the P12 review makes the same point about the papers.

## 10. Proposals (X3)

These are P35's proposals, now ruled on. None was applied (`P35:L104-L110`).

| Id | Proposal | Ruling |
|---|---|---|
| P-1 | Isolation between households stays despite UR-9. | ACCEPTED |
| P-2 | Failed attestation marks records lower-assurance instead of blocking enrolment; the employer is told (UR-10). | ACCEPTED |
| P-3 | No NIC or licence verification against official registries in R1. | ACCEPTED |
| P-4 | Pinning only if the integrity design asks for it, with backup pins and an expiry date (#6). | ACCEPTED |
| P-5 | Operator silent number verification (CAMARA) as a later cheaper, phishing-proof first check. | ACCEPTED as a later option |

No new proposal was added by this write-up.

## 11. Assumptions the user's answers leave open

- **A-1 (closed by the orchestrator's ruling on conflict 7).** P35 assumed a "household member" as a reduced owner (`P35:L46`). The ruling replaces it with the delegate role of PRV-002; no assumption is left.
- **A-2.** R1 allows one active household per driver (`P35:L55`). If not: the household switch needs a design; the schema already allows it.
- **A-3 (this write-up, inferred).** The driver's "dispute" decision in D3 is a signed flag with no text, not an explanation. If not: it conflicts with A8 (conflict 10).
- **A-4 (this write-up, inferred).** The server that holds the log and documents is the one small server of A7 and A10. If not: conflict 1 grows.

## 12. Conflicts found

Each ruling below is the orchestrator's, 2026-12-05, on the user's delegation. Where a ruling says "fix", the body of section 4 was edited and marked as the orchestrator's ruling; otherwise the decision is unchanged. Each conflict is a place where P35's decision differs from a source read for this write-up. The user's rulings (UR) outrank the papers and answers where both apply. Quotes are exact.

**1. The server holds every signed record, against "data lives on the phones" and the integrity paper's "relay never holds records".**
- P35 D3, D4, D5: `archive\.harness\P35-STATE.md:35` "The server appends every signed record to a per-household append-only Merkle log"; L28 "A receipt photo or PDF is stored on the server".
- `docs\product\design\INTEGRITY.md:229`: "The relay never holds records, only heads, anchors and attestation results (D5, D6; A7)."
- `docs\plan\product-timeline.md:71` (A7, user's words): "we want the data to live in the phones, and we want to not waste money on big servers"; `:86` (A10): "records take little space and live **locally on the phones**".
- `docs\product\design\PAY-LEDGER.md:185` PAY-025 puts a server copy at "later"; `docs\product\design\PRIVACY.md:282` PRV-027 does the same.
- Partial cover: UR-8 allows long-term location on our server, and A10 states the 2-3 year server copy as a "long-term goal".
- **Ruling (orchestrator, 2026-12-05, on the user's delegation):** stands. UR-8 and UR-9 and ADR-002 D4 (server archive in R1) supersede those lines.

**2. One key per device, against one key per shift.**
- P35 D2: `archive\.harness\P35-STATE.md:12` "One hardware key per device per person".
- `docs\product\design\INTEGRITY.md:185` INT-05: "At each shift start a new SIGN-only attested key is generated against a fresh challenge and the previous key signs the hand-over."
- INT-16 (`:196`) and App B (`:219`, "Device key (per shift)") follow INT-05.
- **Ruling (orchestrator, 2026-12-05, on the user's delegation):** stands. One hardware key per device; INT-05 is superseded. **Ruled OR-4.**

**3. Chain and log form differ in three papers and in D3/D4.**
- P35 D3, D4: `archive\.harness\P35-STATE.md:22` "deterministic CBOR (or JWS compact over exact bytes)"; L35 "signed tree heads with an Ed25519 server key".
- `docs\product\design\INTEGRITY.md:186` INT-06: a signed Merkle head produced "at least once per shift and once per day", per device, signed by the device key.
- `docs\product\design\PAY-LEDGER.md:186` PAY-026: "hash-chained per household in EMS's pinned form: SHA-256(version‖payload‖prev), a genesis of 64 zeros, a positional JSON array without ASCII escaping (Urdu) ... a gapless per-household sequence".
- `docs\product\design\FUEL-MILEAGE.md:300` FUEL-016 and `docs\product\design\PRIVACY.md:260` PRV-005 each name another hash chain.
- Open consequence: four chains with different bytes, one log, no stated link.
- **Ruling (orchestrator, 2026-12-05, on the user's delegation):** P09 sets one record and log form across ADR-002 and ADR-007, starting from ADR-007 D3/D4. Recorded as an open risk and a P09 task (section 9). **Ruled OR-8:** the log form (P22 per-device chain against this per-household log) stays open for P09.

**4. Replication and ordering: the papers merge on phones, P35 orders on the server.**
- P35 Open risks: `archive\.harness\P35-STATE.md:123` "Order comes from the log only."
- `docs\product\design\PAY-LEDGER.md:166` PAY-006: "The pay book is replicated on the employer's devices and the driver's phone and replicas merge by union of ids."
- `docs\product\design\PAY-LEDGER.md:167` PAY-007: "One designated posting device per household enforces no-overdraft, resolve-once and the period close".
- PAY-029 (`:189`), the chain anchor, is "later: needs a decision"; D4's witnessing is a candidate, but P35 does not name it for the pay book.
- **Ruling (orchestrator, 2026-12-05, on the user's delegation):** consistent. Phones merge by union (ADR-002 D3); the canonical order is the server log order (ADR-002 ruling 2).

**5. Onboarding documents and the selfie on the server, against the face and CNIC rules.**
- P35 D5: `archive\.harness\P35-STATE.md:40` "the NIC front and back, driving licence and selfie are uploaded over TLS and stored on our server ... The selfie hash is the reference that face checks (P24) compare against."
- `docs\product\design\FACE-CHECKS.md:287` LT-1: "the upload breaks D2, 'Images and templates never leave the phone'".
- `docs\product\design\FACE-CHECKS.md:230` FACE-05: matching uses "one quantised MobileFaceNet-class embedding"; `:232` FACE-07: raw enrolment frames "are deleted once the template exists". A selfie hash is not an embedding.
- `docs\product\design\FACE-CHECKS.md:228` FACE-03: enrolment "starts only after the employer confirms with a one-time code shown in person". D5 has the employer countersign instead.
- `docs\product\design\PRIVACY.md:275` PRV-020: "No CNIC is stored unless a named workflow needs it"; `:309`: "CNIC | none by default ... not stored (RL11)".
- UR-20 and UR-9 outrank the papers here; the papers still need updating.
- **Ruling (orchestrator, 2026-12-05, on the user's delegation):** fix. UR-20, UR-9 and UR-5 (a failed face check goes to the employer) supersede FACE-CHECKS.md:287 and PRV-020, so documents and the selfie are stored. Face matching still uses the on-phone embedding (FACE-05, FACE-07). Enrolment still starts with the employer's in-person code (FACE-03). The selfie hash is the onboarding record, not the match reference. D5 is edited accordingly. **Ruled OR-12:** the selfie, face-check photos and onboarding documents are stored on our server; the integrity crate does not own those files.

**6. Server-held encryption keys, against per-household keys on the phones.**
- P35 D7: `archive\.harness\P35-STATE.md:60` "per-object encryption ... under server-held keys that are rotated".
- `docs\product\design\PRIVACY.md:256` PRV-001: "Each household is an isolated data domain with its own encryption keys"; `:315`: "keys generated and held on the phones".
- Also `docs\product\design\PRIVACY.md:278` PRV-023: "Any relay or server is hosted in Pakistan". P35 states no hosting place.
- **Ruling (orchestrator, 2026-12-05, on the user's delegation):** stands. No per-household keys in R1 (ADR-004 ruling C3). The hosting place is open; P09 lists options for the user.

**7. Role set and number of approvers.**
- P35 D6: `archive\.harness\P35-STATE.md:44-47` roles "owner/employer (one or more per household); household member (a reduced owner ...); driver".
- `docs\product\design\PRIVACY.md:257` PRV-002: "employer (all household records), delegate (only the record types the employer names), and driver".
- `docs\product\design\PAY-LEDGER.md:227`: "Assumes the employer's primary device is always the posting device; if not (an employer with two co-equal devices, or a household with two employers): a hand-off rule for the posting role is needed (P09)."
- `docs\product\design\WORKFLOW.md:186` D-A2: "if not (two employers in one household): approvals need a role rule". D6 allows two owners and gives no such rule.
- **Ruling (orchestrator, 2026-12-05, on the user's delegation):** fix. Roles are owner (one or more, equal rights), delegate (invited by an owner, limited as PRV-002 says) and driver. Money entries come from an owner; confirmations come from the driver. D6 is edited accordingly.

**8. A7 "no third-party cloud APIs" against the sign-in path.**
- `docs\plan\product-timeline.md:83` (A7): "**No third-party cloud APIs.** ... Payment rails needed by A5 are the one outside connection the answers imply".
- P35 D1 (`archive\.harness\P35-STATE.md:8`) needs an SMS gateway to send the one-time codes and names none. It also relies on the platform credential managers, whose passkey sync runs through the platform vendor's cloud (inferred). SMS Retriever and the Credential Manager are phone libraries (inferred).
- UR-15 allows the daily fetch of Google's revoked-keys list; it does not cover SMS or passkey sync. The orchestrator should decide whether those two count.
- **Ruling (the user's answer, applied by the orchestrator, 2026-12-05):** the user said: "keep room for the paid sms sign in but not buiolding right now". D1 is fixed for R1: the owner signs up with a passkey; the driver joins by an in-person invite code or a QR code shown on the owner's phone; a new driver phone needs the owner's in-person approval, and the old key is revoked in the log. Paid SMS sign-in is a later item with room kept (a phone-number field and an SMS-verifier interface, not built). No SMS gateway is used in R1, so the A7 question does not arise in R1.

**9. Location kept long term, against 90 days.**
- P35 D7: `archive\.harness\P35-STATE.md:60` "Location is kept long term on our own storage server (UR-8)."
- `docs\plan\product-timeline.md:86` (A10): "Location trails 90 days"; `docs\product\design\PRIVACY.md:270` PRV-015: "trails at 90 days, records at 2 years"; `docs\product\design\INTEGRITY.md:221`: "location 90 days".
- UR-8 is the later ruling and P35 follows it. The papers and A10 are unchanged. P12 OR-2 (`archive\docs\product\reviews\P12-design-review-all.md:121`) already notes that deleting chained records breaks the chain's tamper evidence.
- **Ruling (orchestrator, 2026-12-05, on the user's delegation):** stands (UR-8). The chain holds hashes, so deleting a face-check photo under UR-4 does not break it.

**10. A "dispute" decision in the driver's acknowledgement, against "no explanation in the app".**
- P35 D3: `archive\.harness\P35-STATE.md:31` "The driver's acknowledgement D signs hash(E) with a decision of confirm or dispute."
- `docs\plan\product-timeline.md:84` (A8): "Disputes happen outside the app."
- `docs\product\design\WORKFLOW.md:138` WF-29: "No step, errand or flag accepts free text or voice from the driver as an explanation."
- UR-18 (newer) has the driver confirm. A signed dispute with no text may be compatible; assumption A-3 says so. The notice a dispute raises needs ADR-005.
- **Ruling (orchestrator, 2026-12-05, on the user's delegation):** stands with assumption A-3. "Not received" is a signed flag with no text, as in ADR-006.

**11. Time anchors, the verifier's location and app identity.**
- P35 D3: `archive\.harness\P35-STATE.md:27` "the author's clock time (a claim, not proof)"; L123 "Order comes from the log only."
- `docs\product\design\INTEGRITY.md:189` INT-09: "The relay signs time anchors over the chain-head hash as nonce with server time and radius"; `:206` INT-26 uses those anchors for EMS's clock-trust windows.
- `docs\product\design\INTEGRITY.md:182` INT-02: the verifier runs "on the relay and in the employer app"; D2 runs it on the server.
- `docs\product\design\INTEGRITY.md:194` INT-14: "the verifier pins the signing-certificate SHA-256". D2's list of server checks has no app-identity check.
- **Ruling (orchestrator, 2026-12-05, on the user's delegation):** fix. Adopt relay time anchors (INT-09, INT-26; consistent with ADR-002 ruling 7). The verifier runs on the server and in the employer app (INT-02). App identity is checked through attestation (Play Integrity, App Attest), which meets INT-14. D2 and D3 are edited accordingly. **Ruled OR-3:** Play Integrity is not used anywhere (P22; no third-party cloud APIs); Android app identity is hardware key attestation against Google's revoked-keys list (UR-15) plus our signing-certificate digest (INT-14); iOS uses App Attest. The words "Play Integrity" in the ruling above are superseded.

## 13. Journal (decisions / ruled out / corrections)

- 20:15 (clock): started the write-up from `archive\.harness\P35-STATE.md`. No decision was added, changed or dropped. Rulings P-1 to P-5 were added in section 5 as the orchestrator gave them.
- Ruled out: adding a decision for any of the eleven conflicts. Each is listed in section 12 for the orchestrator.
- Orchestrator's rulings on the eleven conflicts applied (2026-12-05, on the user's delegation): 1, 2, 4, 6, 9, 10 stand; 3 became an open risk and a P09 task; 5, 7, 11 edited D5, D6, D2 and D3; 8 was answered by the user ("keep room for the paid sms sign in but not buiolding right now"): D1 and D9 changed for R1 (passkey and invite code or QR; SMS later) and the open risk was dropped. The Play Integrity line in D2 was reworded to match ruling 11.
- Ruled out: reading the learning record, the other ADRs and the EMS sources; the brief did not ask for them. Their numbers are cited as P35 gave them.
- Correction noted: P35's state says D2's attestation result is "evidence of strength, not a gate" and calls the gate question a proposal (P-2). The ruling settles it; the employer notice is the ruling's addition (UR-10).
- Cross-check, consistent with P35: INT-24 (`INTEGRITY.md:204`, "No integrity or geofence check blocks an action taken in the field") agrees with P-2. INT-03 (`:183`) and D-1 (`:247`) agree with UR-15's daily revocation fetch. INT-16 (`:196`) agrees with D9's new-key-links-to-old-chain rule. PAY-020 (`PAY-LEDGER.md:180`) and PAY-012 (`:172`) agree with D3's per-record device signature.
- 20:35 (clock): rulings OR-2, OR-3, OR-4, OR-8, OR-11, OR-12 applied (D2, D3, D4, D5, IDK-10, section 3.4, section 9, conflicts 1, 2, 3, 5, 11; UR-3 corrected to UR-4). Not decided: the log form (P09). Details in `docs\architecture\work\ADR-RULINGS-2026-12-05.md`.

DONE 2026-12-05 20:23:46 +0500
