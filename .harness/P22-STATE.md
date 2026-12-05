# P22 decision record: location and device integrity

Session 72a7472f, kind analyse

Written 2026-12-05 by the P22 step-2 session in decision-record form. Its window was near the hook's line, so the orchestrator asked for this record instead of the full paper. Inputs read in this step: `docs\plan\briefs\P22-step2.md` §1-§2 and `docs\plan\product-timeline.md` §3.0 (L67-93). No other file was read, so the domain maps, the EMS inventory and the market landscape (brief §3) were **not** read. Every EMS and market trace is left to the successor; see the open risks. Citations: `H<n>` is point n of "What I now hold" and `R<n>` is resource row n, both in `docs\learning\P22-learning-record.md`. `A<n>` and `X<n>` are the user's answers in product-timeline §3.0.

## Decisions

**D1. Device integrity without Play Integrity: Android hardware key attestation, verified off the driver's phone.**
- **Choice:**
  - At enrolment the app generates a non-exportable EC P-256 signing key, in StrongBox if present and otherwise in the TEE, bound to a fresh challenge. The challenge is at least 16 random bytes, used once, and issued by the verifier.
  - The certificate chain is verified off the driver's phone. The verifier is the project's own small relay, and the Rust core inside the employer app repeats the check.
  - The verifier checks:
    - every signature up to a Google attestation root (both the RSA and the ECDSA CA1 roots);
    - the revocation list;
    - that only the first occurrence of the extension is used;
    - attestationSecurityLevel is TrustedEnvironment or StrongBox;
    - attestationChallenge matches;
    - attestationApplicationId holds our package name and our signing-certificate SHA-256;
    - RootOfTrust has deviceLocked=true and verifiedBootState=Verified.
  - It also records osPatchLevel.
- **Rejected:**
  - Play Integrity: a Google service with quotas, platform lock-in and a per-check cloud call, which A7 says to skip if possible (H17, H7, R6).
  - Client-side root and emulator checks as the integrity verdict: they are bypassable, and "the reverse engineer always wins" (H6, R7).
  - Doing nothing.
- **Reason:**
  - Attestation proves the key sits in certified hardware, on a locked, verified boot, for our signed app, at a known patch level. No online Google call is made per check (H9, H10, R1, R2).
  - Verifying on the same device is explicitly unsafe (H9, R1).
- **Trade-off shown (A7):**
  - The verifier still trusts Google's attestation roots. It also fetches two public static files: the root list and android.googleapis.com/attestation/status. This is a periodic download of public files, cached by the relay, not a per-check API. It is stated as an assumption below.
  - Skipping Play Integrity costs us the Google-side signals: the app-recognition verdict, licensing, and "recent device activity" (H17). Our attestation covers app identity through the signing-certificate digest (H11).
  - Verdict: skipping costs less than it saves, so Play Integrity is not used.

**D2. Integrity level is recorded, not enforced as lock-out.**
- **Choice:** Each device gets an integrity level, and every record carries the level that was current when it was made:
  - **L-hardware:** passes D1.
  - **L-unlocked:** the chain is valid but deviceLocked=false or the state is not Verified.
  - **L-software:** software-level attestation, or no Google root.
  - **L-none:** the device cannot attest.
  - The app still works at every level. The employer sees the level beside every flag, and evidence from below L-hardware is marked as weaker.
- **Rejected:** blocking unattested or rooted phones.
- **Reason:**
  - These are the drivers' own phones, with no employer-supplied device (A3).
  - Resilience checks give false positives and exclude legitimate users on other Android flavours (H7, R6).
  - Software-enforced fields, including the app id, can be trusted only on a locked, Verified device (H9, H10, R2).

**D3. Fresh attestation per shift.**
- **Choice:**
  - At each shift start the app generates a new short-lived attested signing key, with a new challenge from the verifier.
  - The previous key signs a hand-over to the new key, so the chain of keys is linked.
  - Keys use purpose SIGN only.
- **Rejected:** one key for life. It is attested once and says nothing about later root or unlock.
- **Reason:** an attestation is a snapshot taken at key generation (R7, H9). A per-shift key refreshes the boot state and patch level, and short-lived keys limit damage from a leaked key (R1).

**D4. Every record is signed and hash-chained on the device.**
- **Choice:**
  - Each record is signed by the current device key. Records include location fixes, attendance and fuel events, integrity signals and time anchors.
  - Each record holds the hash of the previous record, giving a per-device append-only chain.
  - The chain is periodically summarised as a Merkle tree head, signed by the device. Leaf and node hashes are domain-separated with 0x00 and 0x01.
- **Rejected:**
  - Unsigned local records.
  - A server-side database as the only copy, which contradicts A7 and A10.
  - A full transparency-log service.
- **Reason:**
  - Any edit, deletion or reorder becomes evident.
  - A Merkle head gives O(lg N) inclusion proofs for the records behind a flag, and consistency proofs between heads (H13, R3, R4).
  - Data stays on the phones (A7, A10).

**D5. Witnesses: the employer's phone and the relay keep the chain heads.**
- **Choice:**
  - The driver's app sends each signed head to the employer app and to the relay. The relay stores heads only, a few hundred bytes per device per day.
  - Each witness keeps the last head and accepts a new one only with a valid consistency proof. A proof that fails raises a hard integrity flag.
- **Rejected:** heads kept only on the driver's phone.
- **Reason:**
  - A log without a witness can show different histories to different parties. Comparing heads forces any liar onto a "permanent alternate timeline" that can be detected (H13, R3, R4).
  - Two independent holders, employer and relay, satisfy the "same view" check (R4).

**D6. Time: the wall clock is never trusted.**
- **Choice:** Every record carries four times:
  - elapsedRealtime, with a boot identifier;
  - wall time, kept as data only;
  - GNSS time (GnssClock, or the GPS fix time) when available;
  - its position after the last **time anchor**.
- **Time anchor:**
  - The relay signs (current chain head hash used as nonce, server time, radius) in the Roughtime manner. This proves the chain head existed before that time.
  - The next record then includes the anchor, which proves everything after it came later.
  - Anchors are taken at shift start and end, and whenever the device is online.
- **Reboots and gaps:**
  - A reboot or a GNSS discontinuity starts a new elapsedRealtime segment, recorded as a "time gap" event.
  - Time inside an unanchored segment is marked "device-claimed".
- **Rejected:**
  - Trusting `currentTimeMillis` or the network-time clock, which is user-settable or "insecure, not for security" (H1, H2, R8).
  - RFC 3161 with an outside TSA, which would be a third-party service under A7.
- **Reason:**
  - A device cannot attest its own clock (H14).
  - A nonce-bound signed time gives "existed before", and including the anchor gives "after" (H14, R9, R10).
  - GNSS time does not move when the wall clock is changed, but on a rooted device it is only as strong as the integrity level (H3).

**D7. Location falsification: layered signals, evidence graded hard or soft, judged off the device.**
- **Choice:**
  - The device records raw signals and no verdict:
    - isMock;
    - provider;
    - accuracy (68th percentile);
    - speed and speed accuracy;
    - elapsedRealtime age;
    - from GNSS measurements where the chipset supports them: per-satellite C/N0 spread, AGC level, satellite count and constellation set, and multipath;
    - clock-discontinuity count;
    - the integrity level from D2.
  - The employer app and the relay compute flags from these.
  - **Hard flags** are: isMock=true on an L-hardware device; a chain or signature break; a failed consistency proof; an attestation failure at shift start; a time anchor that contradicts the chain.
  - **Soft flags** are plausibility anomalies: implied speed between fixes beyond what a car can do, accuracy too good, GNSS disagreeing with the network provider, uniform C/N0, an AGC drop, unexplained time gaps.
- **Rejected:**
  - Trusting isMock alone, because hooks and repackaging make it lie (H4, H5).
  - An on-device verdict.
  - A machine-learning score with thresholds we have not studied.
- **Reason:**
  - The falsification ladder (H5).
  - Client checks only raise cost (H6).
  - The signals available on Android (H15, R5).
  - The thresholds are not learned; that gap is listed below.

**D8. App tamper resistance as defence in depth only.**
- **Choice:**
  - Ship with v2 and v3 signing.
  - Rely on attestationApplicationId: a repackaged app has a different signing-certificate digest and cannot obtain an L-hardware key that passes D1.
  - Add scattered root, hook and emulator checks across the Java, native and Rust layers. Their results are reported as soft signals, never enforced on the device.
- **Rejected:** a commercial RASP product, or anti-tamper as the security boundary.
- **Reason:**
  - The signer certificate is the app's identity (H11, R11).
  - The resilience controls of MASVS are not a substitute for architecture (H7, R6, R7).

**D9. Device binding and continuity.**
- **Choice:**
  - The keys are non-exportable, so copied app data cannot sign on another phone.
  - A reinstall, a new phone or a factory reset means re-enrolment. That is shown to the employer as a "new device chain" event, with the old chain's last witnessed head closing it.
- **Reason:** device binding with Keystore (H8, H12, R2, R7).

**D10. Privacy minimisation in integrity data.**
- **Choice:**
  - No ID attestation: IMEI and serial need privileged access, and we do not need them.
  - No uniqueId and no device fingerprinting beyond D7's signals.
  - Integrity signals are kept only as long as the record they belong to (A10).
- **Reason:** MASVS PRIVACY 1-4, minimisation and unlinkability (H7, R6); A10.

**D11. Evidence package for a flag and a deduction (A8).**
- **Choice:** The package holds:
  - the flagged records;
  - their inclusion proofs to a witnessed signed head;
  - the consistency proofs to the employer-held head;
  - the attestation chain and the integrity level at the time;
  - the time anchors on either side;
  - the hard or soft grading with the computed reason.
- **Verification:** the package can be verified offline by the employer app, the driver app or any third party with the open verification code. The same package goes to the driver on deduction (A8).
- **Reason:** logs prove structure, not truth, so whoever judges the evidence must be able to read it and verify it (H13, R4).

## Requirements in outline (INT-)

- INT-01 (R1): enrolment produces a hardware-attested signing key; StrongBox is preferred and the TEE is accepted.
- INT-02 (R1): off-device attestation verifier in the Rust core, run on the relay and in the employer app; checks as in D1.
- INT-03 (R1): verifier keeps the Google root list and revocation list cached, refreshed per their Cache-Control.
- INT-04 (R1): integrity levels L-hardware, L-unlocked, L-software and L-none are stored per key and shown per flag.
- INT-05 (R1): per-shift key rotation with a fresh challenge; the old key signs the hand-over.
- INT-06 (R1): every record is signed and hash-chained; signed Merkle head at least once per shift and once per day.
- INT-07 (R1): heads are pushed to the employer app and the relay; a consistency proof is required, and failure raises a hard flag.
- INT-08 (R1): every record carries elapsedRealtime with a boot id, wall time, GNSS time if available, and the last anchor reference.
- INT-09 (R1): relay time anchor, signed over the chain-head nonce with time and radius; taken at shift start and end and when online.
- INT-10 (R1): reboot and clock-discontinuity gaps are recorded as events; unanchored time is marked device-claimed.
- INT-11 (R1): raw location-integrity signals as in D7 are captured with each fix; GNSS measurements are taken where the chipset supports them.
- INT-12 (R1): flag engine off the device, with hard and soft grading as in D7.
- INT-13 (R1): evidence package as in D11, verifiable offline, and sent to the driver on deduction.
- INT-14 (R1): v2 and v3 APK signing; the signing-certificate digest is pinned in the verifier.
- INT-15 (R1): scattered root, hook and emulator checks are reported as soft signals.
- INT-16 (R1): re-enrolment creates a new chain linked to the closed old chain, visible to the employer.
- INT-17 (R1): no ID attestation, uniqueId or extra fingerprinting; retention follows A10.
- INT-18 (later): hardware in the car (A4) as an additional attested signer and witness.
- INT-19 (later): a second, independent time-anchor operator, so chained anchors yield proofs of a lying anchor (R9).
- INT-20 (later): Galileo OSNMA status, where phones expose it, added as a signal.

## Assumptions

- **Fetching Google's public attestation root and revocation files** is acceptable under A7's "no third-party cloud APIs" because it is a static public download, not a per-check API.
  - If not: roots are pinned in the app release and revocation is updated per release, which is weaker against leaked keys.
- **A small relay operated by the product exists** (A7 "no big servers"; A10 "server" as a long-term goal).
  - If not: the employer app is the only verifier, witness and time anchor, so time proofs depend on the employer's phone clock, and those of the two parties.
- **Most drivers' phones launched with Android 8 or later**, when attestation became required (R1).
  - If not: more drivers sit at L-none and evidence weakens.

## Open risks

1. **Plausibility-check thresholds** are not learned from a non-paper source (learning gap). The scoring of D7's soft flags is unvalidated. Soft flags must not prompt a deduction alone until it is field-tested (see the proposal).
2. **GNSS spoofing equipment and its detection** are not learned (learning gap). RF spoofing and Wi-Fi beacon spoofing are invisible to software and can produce hard-flag-free fake tracks (H5).
3. **OWASP threat-modelling cheat sheet** not read (learning gap). This design has no formal STRIDE model; the successor or the review should produce one.
4. **Current MASTG anti-tampering and location chapters** not read; v1.5.0 was used instead (learning gap). Newer bypasses such as Magisk DenyList and Zygisk, and leaked-keybox attacks, are not covered.
5. **Play Integrity details and Galileo OSNMA** were read only through search summaries (learning gap).
6. **Leaked attestation keys** let a rooted device forge L-hardware until the key is revoked. Revocation takes "several days" or longer (R1). RKP narrows this.
7. **Behaviour on drivers' real phones is unknown.** This covers the share of devices with a TEE or StrongBox, GNSS-measurement support, the battery cost of raw GNSS, and OEM time quirks. It is an open risk for the field test, not a conclusion (DOC §6 L157).
8. **False positives leading to pay deductions** under A8: wrong flags harm drivers. This is a labour-law risk (EI L679, ML L280, cited by A8, not read here).
9. **A single time-anchor operator** cannot be proven to lie (R9).
10. **Rebooting or going offline** creates unanchored stretches that a driver could exploit.
11. **Play Store policy** for background location and a monitoring app (A12) is not studied.
12. **Unread inputs:** the EMS inventory, the market landscape, the domain maps, the port ledger and the gap scan were not read in this step, so EMS feature parity is unverified.
13. **The verifier in the iPhone employer app** (A2) needs the Rust core's ASN.1 and X.509 path on iOS. It is assumed feasible and not verified.

## Proposals (X3)

- **P-INT-1:** a soft flag alone never prompts a deduction. Only a hard flag, or soft flags confirmed by the employer's own evidence, may reach the "confirm to deduct" prompt. This would refine A8 and is not applied.
- **P-INT-2:** show the employer the driver's integrity level at hiring time, so that a low-integrity phone is a known condition rather than a later dispute.

## Next step

A successor writes docs\product\design\INTEGRITY.md from this file and changes no decision.
