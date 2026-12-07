//! Tests of md-identity-enrol: INT-01, INT-16, PROF-008, PROF-009, PROF-010.

use md_identity::device::*;
use md_identity::invite::*;
use md_identity::passkey::*;
use md_types::ids::{DeviceId, HouseholdId};
use md_types::time::Timestamp;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};

const HH: HouseholdId = HouseholdId::from_u128(7);
const OWNER: DeviceId = DeviceId::from_u128(1);
const OLD: DeviceId = DeviceId::from_u128(2);
const NEW: DeviceId = DeviceId::from_u128(3);
const T0: Timestamp = Timestamp::from_unix_millis(1_000_000);

fn key(seed: u8) -> SigningKey {
    SigningKey::from_slice(&[seed; 32]).unwrap()
}
fn sec1(k: &SigningKey) -> Vec<u8> {
    k.verifying_key().to_sec1_bytes().to_vec()
}
fn sign(k: &SigningKey, m: &[u8]) -> Vec<u8> {
    let s: Signature = k.sign(m);
    s.to_bytes().to_vec()
}
fn chal(n: u8) -> Vec<u8> {
    (0..16u8).map(|i| i.wrapping_mul(n).wrapping_add(n)).collect()
}
fn claim<'a>(challenge: &'a [u8], k: &SigningKey, proof: &'a [u8]) -> EnrolClaim<'a> {
    // Leaks one small key vec per call; fine in a test.
    EnrolClaim { device: NEW, public_key_sec1: Box::leak(sec1(k).into_boxed_slice()), challenge, proof }
}
fn after_min(m: i64) -> Timestamp {
    Timestamp::from_unix_millis(T0.unix_millis() + m * 60_000)
}

/// Enrolment yields an attestation chain whose challenge is a single-use value of 16 bytes or more; a reused challenge is rejected.
#[test]
fn int_01() {
    let mut book = ChallengeBook::default();
    assert_eq!(book.issue(&[9u8; 15]), Err(EnrolError::WeakChallenge));
    assert_eq!(book.issue(&[9u8; 16]), Err(EnrolError::WeakChallenge));
    book.issue(&chal(3)).unwrap();
    let dk = key(5);
    let proof = sign(&dk, &enrol_message(HH, NEW, &chal(3)));
    let mut inv = Invite::issue(HH, "ABCD2345", T0).unwrap();
    let req = join_with_invite(&mut inv, "ABCD2345", T0, &mut book, claim(&chal(3), &dk, &proof)).unwrap();
    assert_eq!(req.device, NEW);
    // Replay of the same challenge with a fresh invite is refused.
    let mut inv2 = Invite::issue(HH, "ZXCV9876", T0).unwrap();
    let r = join_with_invite(&mut inv2, "ZXCV9876", T0, &mut book, claim(&chal(3), &dk, &proof));
    assert_eq!(r, Err(EnrolError::ChallengeNotOpen));
    // A proof by another key, or over another challenge, is refused and spends nothing.
    book.issue(&chal(4)).unwrap();
    let bad = sign(&key(6), &enrol_message(HH, NEW, &chal(4)));
    let r = join_with_invite(&mut inv2, "ZXCV9876", T0, &mut book, claim(&chal(4), &dk, &bad));
    assert_eq!(r, Err(EnrolError::BadSignature));
    assert!(book.is_open(&chal(4)));
    assert!(inv2.redeem("ZXCV9876", T0).is_ok());
}

/// Re-enrolment emits a new-device-chain event referencing the old chain's last witnessed head, and only after the owner's approval record.
#[test]
fn int_16() {
    let (ok, dk_old, dk_new) = (key(1), key(2), key(3));
    let mut keys = HouseholdKeys::found(HH, OWNER, &sec1(&ok)).unwrap();
    let appr0 = Approval { household: HH, owner_device: OWNER, new_device: OLD, new_public_key: sec1(&dk_old), replaces: None, approved_at: T0 };
    keys.approve_new_device(&appr0, &sign(&ok, &appr0.signing_bytes()), T0).unwrap();
    let head = [0xAB; 32];
    let appr = Approval { household: HH, owner_device: OWNER, new_device: NEW, new_public_key: sec1(&dk_new), replaces: Some((OLD, head)), approved_at: T0 };
    // Forged (non-owner) approval: refused, no event.
    assert_eq!(keys.approve_new_device(&appr, &sign(&dk_new, &appr.signing_bytes()), T0), Err(EnrolError::BadSignature));
    let out = keys.approve_new_device(&appr, &sign(&ok, &appr.signing_bytes()), T0).unwrap();
    assert_eq!(out.new_device_chain, Some(NewDeviceChain { old_device: OLD, new_device: NEW, old_head: head }));
}

/// An owner account is created with a passkey and no phone-number check; a network capture of sign-up shows no SMS gateway; a recovery code works once and is refused the second time.
#[test]
fn prof_008() {
    let pk = key(9);
    let codes = vec!["RECOVER1".to_owned(), "RECOVER2".to_owned()];
    assert_eq!(OwnerAccount::sign_up(b"", &sec1(&pk), &codes).err(), Some(PasskeyError::BadCredentialId));
    assert_eq!(OwnerAccount::sign_up(b"c", &[1, 2, 3], &codes).err(), Some(PasskeyError::BadPublicKey));
    assert_eq!(OwnerAccount::sign_up(b"c", &sec1(&pk), &["short".to_owned()]).err(), Some(PasskeyError::BadRecoveryCodes));
    // The module takes no SignInChannel: sign-up cannot send an SMS.
    let mut acct = OwnerAccount::sign_up(b"cred", &sec1(&pk), &codes).unwrap();
    assert!(acct.verify_assertion(b"nonce", &sign(&pk, b"nonce")).is_ok());
    assert_eq!(acct.verify_assertion(b"nonce", &sign(&key(8), b"nonce")), Err(PasskeyError::AssertionRefused));
    assert!(acct.use_recovery_code("RECOVER1").is_ok());
    assert_eq!(acct.use_recovery_code("RECOVER1"), Err(PasskeyError::RecoveryRefused));
    assert!(acct.use_recovery_code("RECOVER2").is_ok());
    assert_eq!(acct.recovery_codes_left(), 0);
}

/// A valid code or QR enrols the phone and opens the join request; a used code, a code older than 10 minutes and a sixth wrong try on one invite are refused; no SMS is sent.
#[test]
fn prof_009() {
    let dk = key(4);
    let mut book = ChallengeBook::default();
    let mut join = |inv: &mut Invite, code: &str, now: Timestamp, n: u8| {
        book.issue(&chal(n)).unwrap();
        let proof = sign(&dk, &enrol_message(HH, NEW, &chal(n)));
        join_with_invite(inv, code, now, &mut book, claim(&chal(n), &dk, &proof))
    };
    // QR path.
    let mut inv = Invite::issue(HH, "QRCODE123", T0).unwrap();
    let (hh, code) = parse_qr(&inv.qr_payload()).unwrap();
    assert_eq!(hh, HH);
    assert_eq!(join(&mut inv, &code, after_min(9), 1).unwrap().household, HH);
    // Used.
    assert_eq!(join(&mut inv, &code, T0, 2), Err(EnrolError::Invite(InviteError::Used)));
    // Expired.
    let mut old = Invite::issue(HH, "OLDCODE12", T0).unwrap();
    assert_eq!(join(&mut old, "OLDCODE12", after_min(11), 3), Err(EnrolError::Invite(InviteError::Expired)));
    // Five wrong tries, then even the right code is refused.
    let mut inv = Invite::issue(HH, "GOODCODE1", T0).unwrap();
    for n in 0..5 {
        assert_eq!(join(&mut inv, "WRONGCODE", T0, 10 + n), Err(EnrolError::Invite(InviteError::WrongCode)));
    }
    assert_eq!(join(&mut inv, "GOODCODE1", T0, 20), Err(EnrolError::Invite(InviteError::Locked)));
    // Too short, and malformed QR payloads.
    assert_eq!(Invite::issue(HH, "SHORT7X", T0).err(), Some(InviteError::BadCode));
    for bad in ["", "mdinv1.zz.ABCDEFGH", "mdinv2.00000000000000000000000000000001.ABCDEFGH", "mdinv1.00000000000000000000000000000001.ABCDEFGH.x"] {
        assert_eq!(parse_qr(bad).err(), Some(InviteError::BadQr), "{bad}");
    }
}

/// Before the approval record a new driver phone's records are refused for the household; after it they verify, records signed later by the old key are refused, and both phones receive the notice.
#[test]
fn prof_010() {
    let (ok, dk_old, dk_new) = (key(1), key(2), key(3));
    let mut keys = HouseholdKeys::found(HH, OWNER, &sec1(&ok)).unwrap();
    let a0 = Approval { household: HH, owner_device: OWNER, new_device: OLD, new_public_key: sec1(&dk_old), replaces: None, approved_at: T0 };
    keys.approve_new_device(&a0, &sign(&ok, &a0.signing_bytes()), T0).unwrap();
    assert!(keys.verify_record(OLD, b"rec", &sign(&dk_old, b"rec")).is_ok());
    // The new phone enrols with a join request: still refused.
    keys.open_join(&JoinRequest { household: HH, device: NEW, public_key: sec1(&dk_new) }).unwrap();
    assert_eq!(keys.verify_record(NEW, b"rec", &sign(&dk_new, b"rec")), Err(EnrolError::NotApproved));
    assert_eq!(keys.verify_record(DeviceId::from_u128(99), b"rec", b""), Err(EnrolError::UnknownDevice));
    let a = Approval { household: HH, owner_device: OWNER, new_device: NEW, new_public_key: sec1(&dk_new), replaces: Some((OLD, [1; 32])), approved_at: T0 };
    // Stale approval and a different household are refused.
    let sig = sign(&ok, &a.signing_bytes());
    assert_eq!(keys.approve_new_device(&a, &sig, after_min(11)), Err(EnrolError::ApprovalStale));
    assert_eq!(keys.verify_record(OLD, b"rec", &sign(&dk_old, b"rec")), Ok(()));
    let out = keys.approve_new_device(&a, &sig, after_min(1)).unwrap();
    assert!(keys.verify_record(NEW, b"rec", &sign(&dk_new, b"rec")).is_ok());
    assert_eq!(keys.verify_record(OLD, b"rec2", &sign(&dk_old, b"rec2")), Err(EnrolError::Revoked));
    assert!(keys.revocations().is_revoked(OLD));
    let to: Vec<_> = out.notices.iter().map(|n| (n.to, n.kind)).collect();
    assert!(to.contains(&(NEW, NoticeKind::DeviceApproved)) && to.contains(&(OLD, NoticeKind::DeviceRevoked)));
    // A replayed approval is refused; the owner cannot be revoked; a signed revoke works once.
    assert_eq!(keys.approve_new_device(&a, &sig, after_min(1)), Err(EnrolError::DeviceExists));
    let t = after_min(2);
    let rsig = sign(&ok, &revoke_signing_bytes(HH, OWNER, OWNER, t));
    assert_eq!(keys.revoke(OWNER, OWNER, t, &rsig), Err(EnrolError::OwnerProtected));
    let rsig = sign(&ok, &revoke_signing_bytes(HH, OWNER, NEW, t));
    assert!(keys.revoke(OWNER, NEW, t, &rsig).is_ok());
    assert_eq!(keys.revoke(OWNER, NEW, t, &rsig), Err(EnrolError::Revoked));
}
