# P35 decision record: identity, keys, encryption (ADR-007)

Session id not visible to this session (title `analyse: P35 learn-identity-keys`), kind analyse. Written 2026-12-05 20:08:59 +05:00 (clock time copied before this write).
Form: decision-record form of product-timeline §6.5.8 (window 236 K at the last hook notice, above the 205 K line the orchestrator set). Read for this step: `docs\plan\briefs\P35-step2.md` (all), product-timeline §6.5.4 and §6.5.8, and the orchestrator's step-2 message with rulings UR-1 to UR-27. **Not read:** product-timeline §3.0 (A1-A12, X1-X3), the design appendices and the P12 review. No helper was started, so no meter reading was needed. Learning-record numbers (#n) refer to `docs\learning\P35-learning-record.md`.

## Decisions

**D1. Sign-in without a third-party identity provider.** The account key is the phone number. Our server checks it with an SMS one-time code: 6+ digits, single use, 10 minutes, generated and checked only on the server, and delivered by SMS Retriever on Android (#9, #7). Once a device is enrolled, routine sign-in is a **device-bound key**, not SMS. Employers also register a passkey through the platform credential managers (Android Credential Manager, Apple AuthenticationServices). This gives them a phishing-resistant second authenticator that can be recovered (#5, #7 AAL2, #14).
- Rejected: passwords (#7: the weakest option, nothing gained); SMS-only sessions (#7: PSTN is the "restricted authenticator", with SIM-swap risk); third-party identity providers (A7; UR-1 bans Google cloud APIs); operator silent verification (CAMARA) as the R1 primary (#9: per-operator onboarding and unknown coverage; kept as a proposal).
- SMS abuse controls (#9): an allow-list of countries the product serves, rate limits per number, prefix and device, exponential back-off, and monitoring of the OTP conversion rate.

**D2. One hardware key per device per person, and that key is the signer.** At enrollment each phone generates a non-exportable **P-256** signing key:
- Android: Keystore, StrongBox if present, else TEE (#3).
- iOS: Secure Enclave, with `.privateKeyUsage` (#8, #14).

P-256 is used because the Secure Enclave supports only P-256 and StrongBox does not list Curve25519 (#3, #14). Ed25519 was rejected for device keys on that ground; it remains allowed for server-side keys.
- **Attestation at enrollment.** Android key attestation is verified on our server: the chain to Google's roots (the RSA root and the 2026 EC root), a fresh challenge, the first extension only, a check of RootOfTrust and security level, and the revocation list, which our server fetches daily (UR-15, #3). iOS uses App Attest with its 12-step server validation and the receipt is stored (#14).
- The attestation result (security level, boot state) is stored in the enrollment record as **evidence of strength, not a gate**: a device that fails attestation can still enroll, but its records are marked lower-assurance. Whether to gate instead is proposal P-2.
- Play Integrity (#14) is not used for identity. It may be used by the integrity design; that is P22's decision, not this one.

**D3. Records are signed by the actor's device key; handshakes are two signed records.** Every ledger-relevant event is one record signed by its author's device key. This covers salary paid (bank, wallet or cash), the receipt upload, the driver's confirmation, deductions, the employer's confirmation of a flag (UR-10), advances, loan and instalment terms, onboarding, and device add and revoke. The signature covers exact canonical bytes (#13, #15):
- deterministic CBOR (or JWS compact over exact bytes);
- a record-type tag;
- household id, author id and device-key id;
- a per-device counter;
- the hash of the author's previous record;
- the author's clock time (a claim, not proof);
- payload hashes. A receipt photo or PDF is stored on the server; its SHA-256 is inside the signed record (UR-18).

The algorithm is pinned per key, there is no `alg` choice and "none" is rejected (#13).
- **Handshake (UR-18, UR-19).** The employer's entry E is signed by the employer's device. The driver's acknowledgement D signs hash(E) with a decision of confirm or dispute. The record "shows both sides" because both signatures are kept with the record. Final pay (UR-19) is computed by the server from signed records only and is itself a signed server record that lists the hashes of its inputs, so either party can recompute it.
- **"Provably theirs".** Money confirmations and flag confirmations use a key that requires **per-operation user authentication**: Android `setUserAuthenticationParameters` per operation with BiometricPrompt and CryptoObject, biometric-or-device-credential; iOS access control with user presence. A signature therefore shows the device key, plus that the device's owner unlocked it at that moment (#6 learning item 6, #8). It does not prove who held the phone (see open risks).
- Rejected: server-side records with no client signatures (the server could forge a confirmation, which fails UR-18 "cannot be forged or denied"); an HMAC with a shared key (#13: a MAC cannot prove origin to a third party); a blockchain or third-party notary (A7, cost, X2).

**D4. A tamper-evident log per household.** The server appends every signed record to a per-household append-only Merkle log. It uses RFC 9162 hashing (leaf 0x00, node 0x01), signed tree heads with an Ed25519 server key, inclusion proofs and consistency proofs (#13).
- Each client stores the last tree head it has seen and checks consistency on each sync.
- **Each new record quotes the latest tree head its author has seen.** The owner's and driver's devices thereby act as each other's witnesses: a rewritten or split history shows up as a failed consistency check on one side (#13: split views need witnesses).
- Rejected: a plain hash chain only (#13: no compact proofs, and a fork is not checkable across parties); a public external log (A7, cost).

**D5. Onboarding identity (UR-20).** The driver's device enrolls its key first. Then the NIC front and back, driving licence and selfie are uploaded over TLS and stored on our server. The driver signs an onboarding record holding the SHA-256 of each document and the device-key id. The employer's acceptance record countersigns it. The selfie hash is the reference that face checks (P24) compare against. The documents are **not** checked against NADRA or the licensing authority in R1 (proposal P-3); the record proves only what was submitted, by whom, and when.

**D6. Roles and household isolation.**
- The tenant is the **household**.
- R1 roles:
  - owner/employer (one or more per household);
  - household member (a reduced owner, if A-answers allow; assumption A-1);
  - driver.
- Roles are resource-scoped: a role is granted on a household. Records follow ownership: a driver's own records, plus ReBAC parent-child, so a record belongs to a household (#12).
- The server enforces on **every request**, deny by default, as close to the data as possible:
  - every query filters by the household ids the caller holds a role on (query-level filtering);
  - object-level checks prevent IDOR;
  - a cross-household access returns 404, not 403 (#12).
- Client-side checks are only for display (#12).
- **UR-9** (no privacy limits) is applied *inside* a household: the owner sees everything about their driver, including long-term location (UR-8). Isolation *between* households is a security boundary, not a privacy limit, so it stays. If the user means otherwise, see proposal P-1.
- The schema allows one driver to hold roles on several households (UR-27 keeps room). R1 allows one active household per driver (assumption A-2).

**D7. Encryption.**
- **In transit:** TLS 1.3 by default, with TLS 1.2 allowed for ECDHE+AEAD only. The API refuses plain HTTP rather than redirecting it, 0-RTT is off, and money writes carry idempotency keys (#11). Android cleartext stays off (#6).
- **No certificate pinning in R1** (#6, #11). OWASP and Apple advise against pinning unless it is needed. It would not stop a driver who roots his own phone, since pinning is bypassable there. Our protection is the signed, attested device keys of D2-D4, which a network attacker cannot forge. A pinning outage would lock out every phone. This is proposal P-4 if the integrity design wants it.
- **At rest, server:** volume encryption, plus per-object encryption of documents, photos and receipts under server-held keys that are rotated. Face photos are deleted 30 days after the flag closes (UR-3). Location is kept long term on our own storage server (UR-8).
- **At rest, phone:** the local database is encrypted with a key wrapped by a Keystore or Secure Enclave key. It uses the "after first unlock" class so background location upload works (#8). The signing keys of D2 are separate keys.
- **No end-to-end encryption in R1.** The server must read records to compute final pay, run the watchdog (UR-23), send traffic alerts (UR-24) and store location (UR-8), and UR-9 removes any privacy reason for E2E. In-app chat is out of R1 (UR-26). Room is kept: a later chat can add per-device X25519 or P-256 agreement keys and the Signal pattern (X3DH/PQXDH with the Double Ratchet, and Sesame for multiple devices) without touching D2-D4 (#1, #2, #5).

**D8. Sessions bound to the device key.** Access tokens are short-lived (minutes). Refresh is by a fresh signature from the device key over a server nonce (proof of possession). No long-lived bearer refresh token is stored on the phone, so a stolen token expires and cannot be renewed off the device (#7 §5, #11). The re-authentication times follow AAL2 (#7): a 24 h overall limit for employers, with step-up for money actions under D3. For drivers, the token refresh runs silently, because background location upload must keep running.

**D9. Device loss, new device, recovery.**
- Signing keys are never backed up; they are non-exportable by design (#3, #8). Data comes back from the server.
- **New driver device:** an SMS one-time code, plus an employer approval record that adds the new key, plus a notification to both parties (#7 §4.1.2 and §4.6). The old key gets a revocation record in the log.
- **Employer:** the synced passkey (#5) or a second enrolled device, plus saved recovery codes (64-bit, hashed, single use; #7 §4.2), plus the SMS code.
- **Past records stay valid.** The log proves each one was signed while its key was active, so revocation affects only later records.
- **Rejected:** escrowing signing keys on the server (it would let the server forge records); an HSM vault for user keys with a PIN (#10; needed only for end-to-end data, which D7 does not have).

## Requirements in outline (R1 unless marked)

- IDK-01 Phone number verified by a server-generated SMS code (6+ digits, 10 min, single use, throttled; the failure count is not reset by a new code).
- IDK-02 SMS abuse controls: country allow-list, rate limits per number, prefix and device, conversion monitoring.
- IDK-03 Non-exportable P-256 signing key per device and person (StrongBox, TEE or Secure Enclave). The hardware level is recorded.
- IDK-04 Android key attestation verified on the server against the Google roots, with a fresh challenge and the daily-fetched revocation list. iOS uses App Attest. The result is stored with the device record.
- IDK-05 Employer passkey registration (attestation "none"). The stored record includes BE/BS and the sign count, and a sign-count regression is logged as a risk signal.
- IDK-06 Every ledger event is a signed record with canonical bytes, a type tag, household, author, key id, counter, previous hash, client time and payload hashes.
- IDK-07 Money and flag confirmations need per-operation user authentication on the device.
- IDK-08 The handshake record pair (entry and acknowledgement or dispute) for bank, wallet and cash payments, advances, loans and deductions.
- IDK-09 Receipt photo or PDF stored on the server, with its SHA-256 in the signed entry.
- IDK-10 Final pay is a server-signed computation record that lists its input hashes. Either party can recompute it.
- IDK-11 A per-household Merkle log with signed tree heads and inclusion and consistency proofs. Clients keep their last head and check it on sync, and records quote the author's last head.
- IDK-12 Onboarding record: hashes of the NIC, licence and selfie, signed by the driver and countersigned by the employer.
- IDK-13 Household tenancy and resource-scoped roles. The server checks every request with deny by default, query-level filtering and 404 across households.
- IDK-14 TLS 1.3 (TLS 1.2 ECDHE+AEAD allowed), no HTTP, no 0-RTT, idempotency keys on writes. No pinning.
- IDK-15 Server documents and photos encrypted per object. The face-photo 30-day deletion job (UR-3).
- IDK-16 Local database encrypted with a hardware-wrapped key, using the "after first unlock" class.
- IDK-17 Short access tokens, refreshed by a device-key signature over a nonce.
- IDK-18 New-device flow with employer approval, revocation record and notification to both parties. Employer recovery codes.
- IDK-19 (later) An end-to-end channel for chat (UR-26), a driver profile across households (UR-27), a payment gateway identity (UR-18).

## Dependencies (assumed, ADRs not read)

- The local-first data ADR (P30) stores signed records and log heads on the phone and syncs them.
- The server ADR hosts the log, the attestation check and the daily revocation fetch.
- The notifications ADR (P33) carries device-add, recovery and dispute notices.
- The money ADR (P34) defines the record types of D3.
- The client ADR (P29) must reach Keystore, BiometricPrompt, the Secure Enclave and App Attest from its stack.
- P22 (integrity) may use the attestation result. P24 (face) uses the selfie hash. P38 (driving performance, UR-22) only adds record types.

## Proposals (X3, not applied)

- P-1 Isolation between households stays, despite UR-9. Confirm that "no privacy limits" means inside a household only.
- P-2 Whether failed attestation blocks enrollment or only marks records lower-assurance (default: mark).
- P-3 NIC and licence verification against official registries: not in R1.
- P-4 Pinning only if the integrity design asks for it, with backup pins and an expiry date (#6).
- P-5 Operator silent number verification (CAMARA) as a cheaper, phishing-proof first check where the operator supports it.

## Open risks

- **Device claims** (DOC §6 L157), to be settled by build and field tests on the drivers' phones:
  - StrongBox and TEE availability, and the share of attestation results that reach Google roots, on low-cost Android phones;
  - BiometricPrompt reliability;
  - whether background token refresh and upload survive on those phones;
  - App Attest support on older iPhones.
- **Shared or handed-over phones and coercion.** A signature proves the key and the unlock, not the person. This is weakest for cash acknowledgements. NIST (#7) says to assume sharing.
- **SIM swap and number recycling** on SMS sign-in and recovery (#7, #9). The employer-approval step limits the damage for drivers.
- **Legal value of these signatures as evidence** in Pakistan is unknown (inferred; no legal source was read). Certainty: low. This belongs to the privacy/law owner.
- **Employer-side abuse.** The employer approves the driver's new devices (D9), so an employer could add a key. Mitigations: the driver's old device sees the add record, and the server logs everything. This is still a risk.
- **Clock claims** in records are not proof. Order comes from the log only.
- **Learning gaps** (record, Gaps): WebAuthn §7.2 steps 7+ and §13/§14 (not read verbatim); the MASVS control text and the MASTG authentication-architecture chapter (token and refresh guidance); OPAQUE; COSE and JSON canonicalization (RFC 8785); witness and gossip protocols; NIST constrained RBAC and separation of duty; operator coverage and SMS prices.
- **Not read this step:** the user's answers A1-A12 and X1-X3 (§3.0), the eight design appendices, and the P12 review. The successor must trace each decision to them and report any conflict in its closing message. The decisions here rest on the UR rulings relayed in the orchestrator's message, which outrank §6.5.4.

## Journal (decisions / ruled out / corrections)

- 20:0x: The window hook reported 231 K, so I switched to the §6.5.8 decision-record form as the orchestrator directed. There is no helper, and the ADR is left to a successor.
- Ruled out end-to-end encryption in R1 (server computation plus UR-9). Ruled out pinning in R1 (#6). Ruled out escrow of signing keys.
- Correction to my learning-step closing: my window estimate (150-165 K) was about 65-70 K low against the hook's figure.

## Next step

A successor writes `C:\Users\User\OneDrive\Documents\My Driver\docs\architecture\adr\ADR-007-identity-keys.md` from this file and changes no decision.
