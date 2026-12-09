//! Owner unit: md-integrity
//! The off-phone Android key-attestation verifier (INT-02, INT-03, INT-04, ADR-010 D1).
//! Input is untrusted: every length is bounded, nothing indexes or unwraps, and any check that cannot be
//! completed is an error. There is no path from a failed check to a `Verified`.

use std::collections::HashSet;

use x509_cert::Certificate;
use x509_cert::der::asn1::ObjectIdentifier;
use x509_cert::der::{Decode, Encode};
use x509_cert::ext::pkix::{BasicConstraints, KeyUsage, KeyUsages};
use x509_cert::spki::SubjectPublicKeyInfoOwned;

use md_types::time::Timestamp;

use crate::assurance::{Assessment, Flag, FlagKind, Grade, Level};

const MAX_CHAIN: usize = 8;
const MAX_CERT_BYTES: usize = 16 * 1024;
const MIN_CHALLENGE: usize = 16;
const MIN_RSA_BYTES: usize = 256;

const OID_KEY_DESCRIPTION: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.4.1.11129.2.1.17");
const OID_ECDSA_SHA256: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.4.3.2");
const OID_ECDSA_SHA384: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.4.3.3");
const OID_RSA_SHA256: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.11");

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AttestationError {
    #[error("no certificate chain")]
    EmptyChain,
    #[error("chain too long or a certificate too large")]
    TooLarge,
    #[error("a certificate or the attestation extension is malformed")]
    Malformed,
    #[error("the expected challenge is shorter than 16 bytes")]
    ChallengeTooShort,
    #[error("a certificate is outside its validity period")]
    NotValidNow,
    #[error("a certificate's issuer is not the next certificate's subject")]
    BrokenLinkage,
    #[error("a certificate that signs another is not a CA")]
    IssuerNotCa,
    #[error("a certificate that signs another has a KeyUsage without keyCertSign")]
    IssuerNoKeyCertSign,
    #[error("the chain has more intermediates than an issuer's pathLenConstraint allows")]
    PathLenExceeded,
    #[error("unsupported signature algorithm")]
    UnsupportedAlgorithm,
    #[error("a signature in the chain does not verify")]
    BadSignature,
    #[error("the chain does not end in a pinned Google root")]
    UntrustedRoot,
    #[error("a certificate in the chain is revoked")]
    Revoked,
    #[error("the leaf has no attestation extension, or an issuer carries one")]
    ExtensionPlacement,
    #[error("attestation challenge mismatch")]
    ChallengeMismatch,
    #[error("attestationApplicationId does not hold our package and signing certificate")]
    AppIdMismatch,
}

/// A Google attestation root, pinned in the release: its certificate DER.
#[derive(Clone, Debug)]
pub struct TrustRoot(pub Vec<u8>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListSource {
    Fetched,
    Pinned,
}

/// A revocation list: certificate serials as lowercase hex without leading zeros, and when it was made.
#[derive(Clone, Debug)]
pub struct RevocationList {
    serials: HashSet<String>,
    pub source: ListSource,
    pub as_of: Timestamp,
}

pub fn normalise_serial(hex: &str) -> String {
    let lower = hex.trim().to_ascii_lowercase();
    let t = lower.trim_start_matches('0');
    if t.is_empty() { "0".into() } else { t.into() }
}

impl RevocationList {
    pub fn new<I: IntoIterator<Item = S>, S: AsRef<str>>(serials: I, source: ListSource, as_of: Timestamp) -> Self {
        Self { serials: serials.into_iter().map(|s| normalise_serial(s.as_ref())).collect(), source, as_of }
    }

    pub fn contains(&self, serial_hex: &str) -> bool {
        self.serials.contains(&normalise_serial(serial_hex))
    }
}

/// The list in force (INT-03): the last fetched, else the one pinned at release, with its age.
#[derive(Clone, Debug)]
pub struct RevocationCache {
    pinned: RevocationList,
    fetched: Option<RevocationList>,
    max_age_s: Option<u64>,
}

/// Reads `max-age=N` from a Cache-Control value.
pub fn parse_max_age(cache_control: &str) -> Option<u64> {
    cache_control.split(',').find_map(|d| d.trim().strip_prefix("max-age=")?.trim().parse().ok())
}

impl RevocationCache {
    pub fn new(pinned: RevocationList) -> Self {
        Self { pinned, fetched: None, max_age_s: None }
    }

    /// A fetch succeeded. A failed fetch is simply not reported here: the old list stays in force.
    pub fn on_fetched(&mut self, list: RevocationList, cache_control: &str) {
        self.fetched = Some(list);
        self.max_age_s = parse_max_age(cache_control);
    }

    pub fn current(&self) -> &RevocationList {
        self.fetched.as_ref().unwrap_or(&self.pinned)
    }

    /// Age of the list in force, in milliseconds (never negative).
    pub fn age_ms(&self, now: Timestamp) -> i64 {
        now.unix_millis().saturating_sub(self.current().as_of.unix_millis()).max(0)
    }

    /// Whether the relay should fetch again, per the last Cache-Control (no header: always due).
    pub fn fetch_due(&self, now: Timestamp) -> bool {
        match (&self.fetched, self.max_age_s) {
            (Some(_), Some(s)) => self.age_ms(now) / 1000 >= i64::try_from(s).unwrap_or(i64::MAX),
            _ => true,
        }
    }
}

/// What the verifier checks the attestation against.
#[derive(Clone, Copy, Debug)]
pub struct Expected<'a> {
    /// The verifier-issued, single-use challenge (at least 16 bytes).
    pub challenge: &'a [u8],
    pub package_name: &'a str,
    pub signing_cert_sha256: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecurityLevel {
    Software,
    TrustedEnvironment,
    StrongBox,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootState {
    Verified,
    SelfSigned,
    Unverified,
    Failed,
}

/// A chain that verified. It carries no `uniqueId` and no device identifiers (INT-17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verified {
    pub security_level: SecurityLevel,
    /// `None` when the TEE-enforced list had no RootOfTrust.
    pub device_locked: Option<bool>,
    pub boot_state: Option<BootState>,
    pub os_patch_level: Option<u32>,
    pub list_source: ListSource,
    pub list_age_ms: i64,
}

impl Verified {
    pub fn level(&self) -> Level {
        if self.security_level == SecurityLevel::Software {
            Level::Software
        } else if self.device_locked == Some(true) && self.boot_state == Some(BootState::Verified) {
            Level::Hardware
        } else {
            Level::Unlocked
        }
    }
}

/// Turns a verification outcome into an assessment. Failure never blocks: it yields a hard flag (INT-24).
pub fn assess(result: &Result<Verified, AttestationError>) -> Assessment {
    match result {
        Ok(v) => {
            let level = v.level();
            let flags = if level == Level::Hardware {
                vec![]
            } else {
                vec![Flag::new(FlagKind::LowerAssurance, Grade::Soft, level)]
            };
            Assessment { level, os_patch_level: v.os_patch_level, flags }
        }
        Err(e) => {
            let level = if *e == AttestationError::EmptyChain { Level::None } else { Level::Software };
            Assessment { level, os_patch_level: None, flags: vec![Flag::new(FlagKind::AttestationFailure, Grade::Hard, level)] }
        }
    }
}

// ---- DER reading (bounded, definite lengths, no recursion) ----

#[derive(Clone, Copy)]
struct Tlv<'a> {
    /// Class and constructed bits (the top three bits of the first tag byte).
    class: u8,
    number: u32,
    content: &'a [u8],
}

const UNIVERSAL_SEQUENCE: (u8, u32) = (0x20, 16);
const UNIVERSAL_SET: (u8, u32) = (0x20, 17);
const UNIVERSAL_INTEGER: (u8, u32) = (0x00, 2);
const UNIVERSAL_OCTETS: (u8, u32) = (0x00, 4);
const UNIVERSAL_BOOL: (u8, u32) = (0x00, 1);
const UNIVERSAL_ENUM: (u8, u32) = (0x00, 10);

fn read_tlv(input: &[u8]) -> Result<(Tlv<'_>, &[u8]), AttestationError> {
    let bad = AttestationError::Malformed;
    let (&first, mut rest) = input.split_first().ok_or(bad)?;
    let class = first & 0xE0;
    let mut number = u32::from(first & 0x1F);
    if number == 0x1F {
        number = 0;
        for i in 0..4 {
            let (&b, r) = rest.split_first().ok_or(bad)?;
            rest = r;
            if i == 0 && b == 0x80 {
                return Err(bad);
            }
            number = (number << 7) | u32::from(b & 0x7F);
            if b & 0x80 == 0 {
                break;
            }
            if i == 3 {
                return Err(bad);
            }
        }
        if number < 31 {
            return Err(bad);
        }
    }
    let (&l0, r) = rest.split_first().ok_or(bad)?;
    rest = r;
    let len = if l0 < 0x80 {
        usize::from(l0)
    } else {
        let n = usize::from(l0 & 0x7F);
        if n == 0 || n > 4 {
            return Err(bad);
        }
        let (bytes, r) = rest.split_at_checked(n).ok_or(bad)?;
        rest = r;
        bytes.iter().fold(0usize, |acc, b| (acc << 8) | usize::from(*b))
    };
    let (content, rest) = rest.split_at_checked(len).ok_or(bad)?;
    Ok((Tlv { class, number, content }, rest))
}

fn expect(input: &[u8], want: (u8, u32)) -> Result<(&[u8], &[u8]), AttestationError> {
    let (t, rest) = read_tlv(input)?;
    if (t.class, t.number) != want {
        return Err(AttestationError::Malformed);
    }
    Ok((t.content, rest))
}

fn uint(content: &[u8]) -> Result<u64, AttestationError> {
    let bytes = match content.split_first() {
        Some((0, rest)) if !rest.is_empty() => rest,
        _ => content,
    };
    if bytes.is_empty() || bytes.len() > 8 || content.first().is_some_and(|b| b & 0x80 != 0) {
        return Err(AttestationError::Malformed);
    }
    Ok(bytes.iter().fold(0u64, |acc, b| (acc << 8) | u64::from(*b)))
}

fn security_level(content: &[u8]) -> Result<SecurityLevel, AttestationError> {
    match uint(content)? {
        0 => Ok(SecurityLevel::Software),
        1 => Ok(SecurityLevel::TrustedEnvironment),
        2 => Ok(SecurityLevel::StrongBox),
        _ => Err(AttestationError::Malformed),
    }
}

#[derive(Default)]
struct AuthList<'a> {
    root_of_trust: Option<&'a [u8]>,
    os_patch_level: Option<&'a [u8]>,
    app_id: Option<&'a [u8]>,
}

fn auth_list(content: &[u8]) -> Result<AuthList<'_>, AttestationError> {
    let mut out = AuthList::default();
    let mut rest = content;
    while !rest.is_empty() {
        let (t, r) = read_tlv(rest)?;
        rest = r;
        // [n] EXPLICIT: context-specific, constructed, one inner element.
        if t.class != 0xA0 {
            return Err(AttestationError::Malformed);
        }
        let slot = match t.number {
            704 => &mut out.root_of_trust,
            706 => &mut out.os_patch_level,
            709 => &mut out.app_id,
            _ => continue,
        };
        let (inner, tail) = read_tlv(t.content)?;
        if !tail.is_empty() || slot.is_some() {
            return Err(AttestationError::Malformed);
        }
        let want = match t.number {
            704 => UNIVERSAL_SEQUENCE,
            706 => UNIVERSAL_INTEGER,
            _ => UNIVERSAL_OCTETS,
        };
        if (inner.class, inner.number) != want {
            return Err(AttestationError::Malformed);
        }
        *slot = Some(inner.content);
    }
    Ok(out)
}

fn parse_root_of_trust(content: &[u8]) -> Result<(bool, BootState), AttestationError> {
    let (_key, rest) = expect(content, UNIVERSAL_OCTETS)?;
    let (locked, rest) = expect(rest, UNIVERSAL_BOOL)?;
    let (state, _hash_etc) = expect(rest, UNIVERSAL_ENUM)?;
    let locked = match locked {
        [0x00] => false,
        [0xFF] => true,
        _ => return Err(AttestationError::Malformed),
    };
    let state = match uint(state)? {
        0 => BootState::Verified,
        1 => BootState::SelfSigned,
        2 => BootState::Unverified,
        3 => BootState::Failed,
        _ => return Err(AttestationError::Malformed),
    };
    Ok((locked, state))
}

/// True when `app_id` holds `package` and `digest`.
fn app_id_matches(app_id: &[u8], expected: &Expected<'_>) -> Result<bool, AttestationError> {
    let (app_id, _) = expect(app_id, UNIVERSAL_SEQUENCE)?;
    let (infos, rest) = expect(app_id, UNIVERSAL_SET)?;
    let (digests, _) = expect(rest, UNIVERSAL_SET)?;
    let mut package_found = false;
    let mut cur = infos;
    while !cur.is_empty() {
        let (info, r) = expect(cur, UNIVERSAL_SEQUENCE)?;
        cur = r;
        let (name, _version) = expect(info, UNIVERSAL_OCTETS)?;
        package_found |= name == expected.package_name.as_bytes();
    }
    let mut digest_found = false;
    let mut cur = digests;
    while !cur.is_empty() {
        let (d, r) = expect(cur, UNIVERSAL_OCTETS)?;
        cur = r;
        digest_found |= d == expected.signing_cert_sha256;
    }
    Ok(package_found && digest_found)
}

struct KeyDescription {
    attestation_security_level: SecurityLevel,
    device_locked: Option<bool>,
    boot_state: Option<BootState>,
    os_patch_level: Option<u32>,
}

fn check_key_description(der: &[u8], expected: &Expected<'_>) -> Result<KeyDescription, AttestationError> {
    let (seq, trailing) = expect(der, UNIVERSAL_SEQUENCE)?;
    if !trailing.is_empty() {
        return Err(AttestationError::Malformed);
    }
    let (_version, r) = expect(seq, UNIVERSAL_INTEGER)?;
    let (att_level, r) = expect(r, UNIVERSAL_ENUM)?;
    let (_km_version, r) = expect(r, UNIVERSAL_INTEGER)?;
    let (_km_level, r) = expect(r, UNIVERSAL_ENUM)?;
    let (challenge, r) = expect(r, UNIVERSAL_OCTETS)?;
    // The uniqueId is skipped and never kept (INT-17).
    let (_unique_id, r) = expect(r, UNIVERSAL_OCTETS)?;
    let (software, r) = expect(r, UNIVERSAL_SEQUENCE)?;
    let (tee, _later_fields) = expect(r, UNIVERSAL_SEQUENCE)?;

    if challenge != expected.challenge {
        return Err(AttestationError::ChallengeMismatch);
    }
    let sw = auth_list(software)?;
    let tee = auth_list(tee)?;
    let app_id = tee.app_id.or(sw.app_id).ok_or(AttestationError::AppIdMismatch)?;
    if !app_id_matches(app_id, expected)? {
        return Err(AttestationError::AppIdMismatch);
    }
    // RootOfTrust is trusted only from the TEE-enforced list.
    let (device_locked, boot_state) = match tee.root_of_trust {
        Some(c) => {
            let (l, s) = parse_root_of_trust(c)?;
            (Some(l), Some(s))
        }
        None => (None, None),
    };
    let os_patch_level = match tee.os_patch_level.or(sw.os_patch_level) {
        Some(c) => Some(u32::try_from(uint(c)?).map_err(|_| AttestationError::Malformed)?),
        None => None,
    };
    Ok(KeyDescription { attestation_security_level: security_level(att_level)?, device_locked, boot_state, os_patch_level })
}

// ---- chain verification ----

fn verify_signature(cert: &Certificate, issuer: &SubjectPublicKeyInfoOwned) -> Result<(), AttestationError> {
    if cert.signature_algorithm() != cert.tbs_certificate().signature() {
        return Err(AttestationError::BadSignature);
    }
    let tbs = cert.tbs_certificate().to_der().map_err(|_| AttestationError::Malformed)?;
    let sig = cert.signature().as_bytes().ok_or(AttestationError::BadSignature)?;
    let key = issuer.subject_public_key.as_bytes().ok_or(AttestationError::Malformed)?;
    let bad = AttestationError::BadSignature;
    let oid = cert.signature_algorithm().oid;
    if oid == OID_ECDSA_SHA256 {
        use p256::ecdsa::signature::Verifier;
        let vk = p256::ecdsa::VerifyingKey::from_sec1_bytes(key).map_err(|_| bad)?;
        vk.verify(&tbs, &p256::ecdsa::Signature::from_der(sig).map_err(|_| bad)?).map_err(|_| bad)
    } else if oid == OID_ECDSA_SHA384 {
        use p384::ecdsa::signature::Verifier;
        let vk = p384::ecdsa::VerifyingKey::from_sec1_bytes(key).map_err(|_| bad)?;
        vk.verify(&tbs, &p384::ecdsa::Signature::from_der(sig).map_err(|_| bad)?).map_err(|_| bad)
    } else if oid == OID_RSA_SHA256 {
        use rsa::pkcs1::DecodeRsaPublicKey;
        use rsa::signature::Verifier;
        use rsa::traits::PublicKeyParts;
        let pk = rsa::PublicKey::from_pkcs1_der(key).map_err(|_| bad)?;
        if pk.size() < MIN_RSA_BYTES {
            return Err(bad);
        }
        let vk = rsa::pkcs1v15::VerifyingKey::<sha2::Sha256>::new(pk);
        vk.verify(&tbs, &rsa::pkcs1v15::Signature::try_from(sig).map_err(|_| bad)?).map_err(|_| bad)
    } else {
        Err(AttestationError::UnsupportedAlgorithm)
    }
}

fn serial_hex(cert: &Certificate) -> String {
    let hex: String = cert.tbs_certificate().serial_number().as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    normalise_serial(&hex)
}

/// RFC 5280 6.1.4 (l, m, n) for one issuer: `below` is the number of non-self-issued intermediates under it.
fn check_issuer(issuer: &Certificate, below: usize) -> Result<(), AttestationError> {
    let tbs = issuer.tbs_certificate();
    let Ok(Some((_, bc))) = tbs.get_extension::<BasicConstraints>() else { return Err(AttestationError::IssuerNotCa) };
    if !bc.ca {
        return Err(AttestationError::IssuerNotCa);
    }
    if let Some((_, ku)) = tbs.get_extension::<KeyUsage>().map_err(|_| AttestationError::Malformed)?
        && !ku.0.contains(KeyUsages::KeyCertSign)
    {
        return Err(AttestationError::IssuerNoKeyCertSign);
    }
    if bc.path_len_constraint.is_some_and(|max| below > usize::from(max)) {
        return Err(AttestationError::PathLenExceeded);
    }
    Ok(())
}

fn self_issued(c: &Certificate) -> bool {
    c.tbs_certificate().issuer() == c.tbs_certificate().subject()
}

fn valid_at(cert: &Certificate, now: Timestamp) -> bool {
    let v = cert.tbs_certificate().validity();
    let ms = |d: core::time::Duration| i64::try_from(d.as_millis()).unwrap_or(i64::MAX);
    let (from, to) = (ms(v.not_before.to_unix_duration()), ms(v.not_after.to_unix_duration()));
    (from..=to).contains(&now.unix_millis())
}

/// Verifies a leaf-first chain against pinned roots and checks the attestation extension. Every check of
/// ADR-010 D1 either passes or returns an error.
pub fn verify(
    chain: &[&[u8]],
    roots: &[TrustRoot],
    revocation: &RevocationCache,
    expected: &Expected<'_>,
    now: Timestamp,
) -> Result<Verified, AttestationError> {
    if chain.is_empty() {
        return Err(AttestationError::EmptyChain);
    }
    if chain.len() > MAX_CHAIN || chain.iter().any(|c| c.len() > MAX_CERT_BYTES) {
        return Err(AttestationError::TooLarge);
    }
    if expected.challenge.len() < MIN_CHALLENGE {
        return Err(AttestationError::ChallengeTooShort);
    }
    let certs: Vec<Certificate> =
        chain.iter().map(|c| Certificate::from_der(c).map_err(|_| AttestationError::Malformed)).collect::<Result<_, _>>()?;

    let list = revocation.current();
    for cert in &certs {
        if !valid_at(cert, now) {
            return Err(AttestationError::NotValidNow);
        }
        if list.contains(&serial_hex(cert)) {
            return Err(AttestationError::Revoked);
        }
    }
    for (i, pair) in certs.windows(2).enumerate() {
        let [child, issuer] = pair else { return Err(AttestationError::Malformed) };
        if child.tbs_certificate().issuer() != issuer.tbs_certificate().subject() {
            return Err(AttestationError::BrokenLinkage);
        }
        // Intermediates below this issuer are certs[1..=i].
        let below = certs.iter().skip(1).take(i).filter(|c| !self_issued(c)).count();
        check_issuer(issuer, below)?;
        verify_signature(child, issuer.tbs_certificate().subject_public_key_info())?;
    }
    // The top of the chain is a pinned root, or is signed by one.
    let top_index = certs.len().checked_sub(1).ok_or(AttestationError::EmptyChain)?;
    let (top, top_der) = certs.get(top_index).zip(chain.get(top_index)).ok_or(AttestationError::Malformed)?;
    let mut anchored = false;
    for root in roots {
        if root.0.as_slice() == *top_der {
            anchored = true;
            break;
        }
        let Ok(root_cert) = Certificate::from_der(&root.0) else { continue };
        if top.tbs_certificate().issuer() == root_cert.tbs_certificate().subject()
            && check_issuer(&root_cert, certs.iter().skip(1).filter(|c| !self_issued(c)).count()).is_ok()
            && valid_at(&root_cert, now)
            && verify_signature(top, root_cert.tbs_certificate().subject_public_key_info()).is_ok()
        {
            anchored = true;
            break;
        }
    }
    if !anchored {
        return Err(AttestationError::UntrustedRoot);
    }

    // Only the leaf's first attestation extension counts; an issuer carrying one is refused.
    let (leaf, issuers) = certs.split_first().ok_or(AttestationError::EmptyChain)?;
    let has_ext = |c: &Certificate| {
        c.tbs_certificate().extensions().is_some_and(|e| e.iter().any(|x| x.extn_id == OID_KEY_DESCRIPTION))
    };
    if issuers.iter().any(has_ext) {
        return Err(AttestationError::ExtensionPlacement);
    }
    let ext = leaf
        .tbs_certificate()
        .extensions()
        .and_then(|e| e.iter().find(|x| x.extn_id == OID_KEY_DESCRIPTION))
        .ok_or(AttestationError::ExtensionPlacement)?;
    let kd = check_key_description(ext.extn_value.as_bytes(), expected)?;
    Ok(Verified {
        security_level: kd.attestation_security_level,
        device_locked: kd.device_locked,
        boot_state: kd.boot_state,
        os_patch_level: kd.os_patch_level,
        list_source: list.source,
        list_age_ms: revocation.age_ms(now),
    })
}
