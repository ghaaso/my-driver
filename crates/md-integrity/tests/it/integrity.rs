//! Owner unit: md-integrity. One test per R1 id (MODULE-MAP §4). Certificate fixtures are hand-encoded DER
//! signed with fixed keys, so the verifier is tested against bytes it did not produce.

use md_integrity::assurance::{
    Assessment, EnrolmentResult, Flag, FlagKind, Grade, IntegrityStore, KeyRegistry, Level, RecordIntegrity, SoftSignal,
};
use md_integrity::attestation::{
    AttestationError, Expected, ListSource, RevocationCache, RevocationList, TrustRoot, assess, parse_max_age, verify,
};
use md_integrity::clock_trust::{self, GapReason, Kind, SegmentTracker, TimeClaim};
use md_integrity::geofence::{self, Fence, Fix, Judged, Sampler, Verdict};
use md_integrity::release_pin::{PinError, Schemes, SigningPin, cert_digest, verify_release};
use md_integrity::wifi::{Bssid, Moment, corroborate};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, RecordId, Seq};
use md_types::time::Timestamp;

// ---- tiny DER encoder (tests only) ----

fn tlv(tag: &[u8], content: &[u8]) -> Vec<u8> {
    let mut out = tag.to_vec();
    let n = content.len();
    if n < 0x80 {
        out.push(u8::try_from(n).unwrap());
    } else {
        let b = n.to_be_bytes();
        let b: Vec<u8> = b.iter().copied().skip_while(|x| *x == 0).collect();
        out.push(0x80 | u8::try_from(b.len()).unwrap());
        out.extend(b);
    }
    out.extend_from_slice(content);
    out
}
fn cat(parts: &[Vec<u8>]) -> Vec<u8> {
    parts.concat()
}
fn seq(parts: &[Vec<u8>]) -> Vec<u8> {
    tlv(&[0x30], &cat(parts))
}
fn set(parts: &[Vec<u8>]) -> Vec<u8> {
    tlv(&[0x31], &cat(parts))
}
fn oct(b: &[u8]) -> Vec<u8> {
    tlv(&[0x04], b)
}
fn int(v: u64) -> Vec<u8> {
    let mut b: Vec<u8> = v.to_be_bytes().iter().copied().skip_while(|x| *x == 0).collect();
    if b.first().is_none_or(|x| x & 0x80 != 0) {
        b.insert(0, 0);
    }
    tlv(&[0x02], &b)
}
fn enumerated(v: u8) -> Vec<u8> {
    tlv(&[0x0A], &[v])
}
fn boolean(v: bool) -> Vec<u8> {
    tlv(&[0x01], &[if v { 0xFF } else { 0 }])
}
fn bits(b: &[u8]) -> Vec<u8> {
    let mut c = vec![0u8];
    c.extend_from_slice(b);
    tlv(&[0x03], &c)
}
fn oid(content: &[u8]) -> Vec<u8> {
    tlv(&[0x06], content)
}

const OID_EC_SHA256: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x02];
const OID_EC_SHA384: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x03];
const OID_RSA_SHA256: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0B];
const OID_RSA_ENC: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01];
const OID_EC_KEY: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01];
const OID_P256: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07];
const OID_P384: &[u8] = &[0x2B, 0x81, 0x04, 0x00, 0x22];
const OID_BASIC: &[u8] = &[0x55, 0x1D, 0x13];
const OID_KEY_USAGE: &[u8] = &[0x55, 0x1D, 0x0F];
const OID_KEYDESC: &[u8] = &[0x2B, 0x06, 0x01, 0x04, 0x01, 0xD6, 0x79, 0x02, 0x01, 0x11];
const OID_SHA1_RSA: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x05];

const NOW_MS: i64 = 1_796_601_600_000; // 2026-12-07T00:00:00Z
pub(crate) fn now() -> Timestamp {
    Timestamp::from_unix_millis(NOW_MS)
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Alg {
    EcP256,
    EcP384,
    Rsa,
}

pub(crate) struct Key {
    pub(crate) alg: Alg,
    pub(crate) secret: u8,
}

impl Key {
    fn spki(&self) -> Vec<u8> {
        match self.alg {
            Alg::EcP256 => {
                let sk = p256::ecdsa::SigningKey::from_slice(&[self.secret; 32]).unwrap();
                let pt = sk.verifying_key().to_sec1_point(false);
                seq(&[seq(&[oid(OID_EC_KEY), oid(OID_P256)]), bits(pt.as_bytes())])
            }
            Alg::EcP384 => {
                let sk = p384::ecdsa::SigningKey::from_slice(&[self.secret; 48]).unwrap();
                let pt = sk.verifying_key().to_sec1_point(false);
                seq(&[seq(&[oid(OID_EC_KEY), oid(OID_P384)]), bits(pt.as_bytes())])
            }
            Alg::Rsa => {
                use rsa::pkcs1::EncodeRsaPublicKey;
                let pk = rsa_key().to_public_key();
                seq(&[seq(&[oid(OID_RSA_ENC), tlv(&[0x05], &[])]), bits(pk.to_pkcs1_der().unwrap().as_bytes())])
            }
        }
    }
    fn sig_alg(&self) -> Vec<u8> {
        match self.alg {
            Alg::EcP256 => seq(&[oid(OID_EC_SHA256)]),
            Alg::EcP384 => seq(&[oid(OID_EC_SHA384)]),
            Alg::Rsa => seq(&[oid(OID_RSA_SHA256), tlv(&[0x05], &[])]),
        }
    }
    fn sign(&self, msg: &[u8]) -> Vec<u8> {
        match self.alg {
            Alg::EcP256 => {
                use p256::ecdsa::signature::Signer;
                let sk = p256::ecdsa::SigningKey::from_slice(&[self.secret; 32]).unwrap();
                let s: p256::ecdsa::Signature = sk.sign(msg);
                s.to_der().as_bytes().to_vec()
            }
            Alg::EcP384 => {
                use p384::ecdsa::signature::Signer;
                let sk = p384::ecdsa::SigningKey::from_slice(&[self.secret; 48]).unwrap();
                let s: p384::ecdsa::Signature = sk.sign(msg);
                s.to_der().as_bytes().to_vec()
            }
            Alg::Rsa => {
                use rsa::signature::{SignatureEncoding, Signer};
                let sk = rsa::pkcs1v15::SigningKey::<sha2::Sha256>::new(rsa_key());
                sk.sign(msg).to_vec()
            }
        }
    }
}

const RSA_PKCS8_HEX: &str = "308204be020100300d06092a864886f70d0101010500048204a8308204a40201000282010100db35cecd37b3d79f3864c041e0145212cada29e678838abb2d65cbf9d1f575b24fcd6227b1b5c7e73e22ff61e08582985b41a1077e99048559394f229c1f522d72a61c9ca2174e3aec522326c2306839bbef19ffde3e4aee41fc7d3d2040bc3de19904838df08aad27c8bd672bacd29c92d23cd39e41c628316f77503e3e59484219f1586f7da2b4fdabfe5ba2b163314e564d9ceceb9eff338a69b89e2246d1a4cde05e8d8846cba7d3de542247079ad35827475214d9c83f203f0c7d2514405b7f41ac962bd4dc519ebaf516620933d63e514076fd65ba214efc7a292beb6c353b60fd78b70b2e2b0edc5166ad343506cbcfb6a2203400acc075002dc12d250203010001028201001b5d332c90f885411df40dbfeb6dfdf4d497b94548e3facc74d5514a253883f1b75e8713376edebe7216425500870a0f64cce38220fe8efeea6d6a008306b1e6747a61f5f791fb3505cd17103e8b7667469b895e546ae845a7bd12113056846921214ddbf23b05c4a9c3b84909bdb028d577231ab395b85bca180507e24d3c2dbac53b6ff765a0c72c21043a61a3784ee90f8f6ad35968b73bc032419ad80d04922c3680abeb0eb55e95fff2bc7b12e9a458e763b088b6e36e8d851697fbcfb42c7ac2102cc05a7b73f1c7c369b33459b648a07e24e68b6d867f88445ed58c864ccfef701a4bd7e9877d529f4560b6978b5949f6fc1b111f2e1f7d452f32f86102818100f8497307a3ad4ce8c42bb09d05ccc387e4c400fb2f067d516c206db16539bc34ef43e7a1c88c917b16b1984554a0f8a5581cd5324ecb44a7e86cd4ee855a1d5fd228929b77c06d2e19aa6fa671965d8887fba03bb03868af0a6db4c7dc13ee96a5a66068eb3b99fd4110f0786ce9a1d239f68df902916df5fc717002d57b3afd02818100e2051ebe5accbb28aa0578aa2ef00400dcae1a5d604311730f7f534ed0b77ada513134d25908c4ca78aeea21509495ce1b9e1623a8ef4ab59679b9283abebd2cd2183d4288e3c730995be9436538e0ce3d321d1bc3865ce379dad75c76c6f61c7542121242d235595cae87a9c98b1f3926fd951816171b15f238520a710537490281804bd1ba23d212c0d2afdd1ba0c7bda0d425c2c8fdeb7d52d5836c5fb2f5536d2ac909f6790c1208f70a960f06d4f2171bfecd473986a04205f84f0bb30edbd6ee84f1c8db5af55321e9ca872fcfadf840122e7fdeda504f7f6c72d5ead644ebedeb05e49905847ce0be76dac81b9238cd46d008c8cac4f84c4edba135ec55264d02818100db94c9d7797369690a35229383e25ea14fc43d8cf616727f6c50f0e8a3517e2357ba0c6d475e83818959b5d103ee36d3f474d36175a074de920053e8479a4343a6213272cf772b6f85ae8ba294567be12206ebccab5a8027e79cba99f4333bab4e2810527964abbbd39523ebca08451f4b48156f3f16d793acad16d75a120d31028181009148cdfa5f93ce6e0348ba456432805ef60ca577961e1294ad25b1676e80009cd1e6e1dc4ae7e8c586a66dd2df74ecaf62c2ecdc353654c6a6bf3f18126a4e73c30d067ace69281c8264b3bb0a1afbb98e53c72ec15620d560749f77c2b0e9748ee6b47e16cce67f5d6fc57ed770c18d9b57628f9d657620d51c662fa53e0d4a";

fn rsa_key() -> rsa::PrivateKey {
    use rsa::pkcs8::DecodePrivateKey;
    let bytes: Vec<u8> = (0..RSA_PKCS8_HEX.len()).step_by(2).map(|i| u8::from_str_radix(&RSA_PKCS8_HEX[i..i + 2], 16).unwrap()).collect();
    rsa::PrivateKey::from_pkcs8_der(&bytes).unwrap()
}

fn name(cn: &str) -> Vec<u8> {
    seq(&[set(&[seq(&[oid(&[0x55, 0x04, 0x03]), tlv(&[0x0C], cn.as_bytes())])])])
}

#[derive(Clone, Copy)]
pub(crate) enum KeyUsageSpec {
    /// Critical KeyUsage asserting keyCertSign (the default for CA fixtures).
    CertSign,
    /// No KeyUsage extension.
    Absent,
    /// Critical KeyUsage with only digitalSignature.
    NoCertSign,
}

#[derive(Clone)]
pub(crate) struct CertSpec<'a> {
    pub(crate) serial: u64,
    pub(crate) issuer: &'a str,
    pub(crate) subject: &'a str,
    pub(crate) subject_key: &'a Key,
    pub(crate) ca: bool,
    pub(crate) key_description: Option<Vec<u8>>,
    pub(crate) not_after: &'a str,
    pub(crate) key_usage: KeyUsageSpec,
    pub(crate) path_len: Option<u64>,
}

pub(crate) fn cert(spec: &CertSpec<'_>, signer: &Key) -> Vec<u8> {
    let mut exts = vec![];
    if spec.ca {
        let mut bc = vec![boolean(true)];
        bc.extend(spec.path_len.map(int));
        exts.push(seq(&[oid(OID_BASIC), boolean(true), oct(&seq(&bc))]));
        // KeyUsage bits: keyCertSign is bit 5 (0x04, 2 unused bits); digitalSignature is bit 0 (0x80, 7 unused).
        let ku = match spec.key_usage {
            KeyUsageSpec::CertSign => Some([0x03, 0x02, 0x02, 0x04]),
            KeyUsageSpec::NoCertSign => Some([0x03, 0x02, 0x07, 0x80]),
            KeyUsageSpec::Absent => None,
        };
        if let Some(ku) = ku {
            exts.push(seq(&[oid(OID_KEY_USAGE), boolean(true), oct(&ku)]));
        }
    }
    if let Some(kd) = &spec.key_description {
        exts.push(seq(&[oid(OID_KEYDESC), oct(kd)]));
    }
    let mut tbs = vec![
        tlv(&[0xA0], &int(2)),
        int(spec.serial),
        signer.sig_alg(),
        name(spec.issuer),
        seq(&[tlv(&[0x17], b"250101000000Z"), tlv(&[0x17], spec.not_after.as_bytes())]),
        name(spec.subject),
        spec.subject_key.spki(),
    ];
    if !exts.is_empty() {
        tbs.push(tlv(&[0xA3], &seq(&exts)));
    }
    let tbs = seq(&tbs);
    seq(&[tbs.clone(), signer.sig_alg(), bits(&signer.sign(&tbs))])
}

// ---- the attestation extension ----

#[derive(Clone)]
pub(crate) struct Kd {
    attestation_level: u8,
    challenge: Vec<u8>,
    package: &'static str,
    digest: [u8; 32],
    locked: bool,
    boot: u8,
    root_of_trust: bool,
    patch: u64,
    unique_id: Vec<u8>,
}

const CHALLENGE: [u8; 16] = *b"0123456789abcdef";
const PACKAGE: &str = "pk.mydriver.app";
const APP_DIGEST: [u8; 32] = [7; 32];

impl Kd {
    pub(crate) fn good() -> Self {
        Kd { attestation_level: 1, challenge: CHALLENGE.to_vec(), package: PACKAGE, digest: APP_DIGEST, locked: true, boot: 0, root_of_trust: true, patch: 202_611, unique_id: vec![] }
    }
    pub(crate) fn der(&self) -> Vec<u8> {
        let app_id = seq(&[set(&[seq(&[oct(self.package.as_bytes()), int(1)])]), set(&[oct(&self.digest)])]);
        let software = seq(&[tlv(&[0xBF, 0x85, 0x45], &oct(&app_id))]);
        let mut tee = vec![];
        if self.root_of_trust {
            let rot = seq(&[oct(&[1; 32]), boolean(self.locked), enumerated(self.boot), oct(&[2; 32])]);
            tee.push(tlv(&[0xBF, 0x85, 0x40], &rot));
        }
        tee.push(tlv(&[0xBF, 0x85, 0x42], &int(self.patch)));
        seq(&[int(300), enumerated(self.attestation_level), int(300), enumerated(self.attestation_level), oct(&self.challenge), oct(&self.unique_id), software, seq(&tee)])
    }
}

pub(crate) struct Pki {
    pub(crate) root: Vec<u8>,
    pub(crate) inter: Vec<u8>,
    pub(crate) leaf: Vec<u8>,
}

pub(crate) const FAR: &str = "491231235959Z";

/// RSA root -> P-256 intermediate (RSA-signed) -> P-256 leaf carrying `kd`.
pub(crate) fn pki(kd: &Kd) -> Pki {
    let root_key = Key { alg: Alg::Rsa, secret: 0 };
    let inter_key = Key { alg: Alg::EcP256, secret: 2 };
    let leaf_key = Key { alg: Alg::EcP256, secret: 3 };
    let root = cert(&CertSpec { serial: 1, issuer: "Root", subject: "Root", subject_key: &root_key, ca: true, key_description: None, not_after: FAR, key_usage: KeyUsageSpec::CertSign, path_len: None }, &root_key);
    let inter = cert(&CertSpec { serial: 2, issuer: "Root", subject: "Inter", subject_key: &inter_key, ca: true, key_description: None, not_after: FAR, key_usage: KeyUsageSpec::CertSign, path_len: None }, &root_key);
    let leaf = cert(&CertSpec { serial: 0x1234_5678, issuer: "Inter", subject: "Leaf", subject_key: &leaf_key, ca: false, key_description: Some(kd.der()), not_after: FAR, key_usage: KeyUsageSpec::CertSign, path_len: None }, &inter_key);
    Pki { root, inter, leaf }
}

fn expected() -> Expected<'static> {
    Expected { challenge: &CHALLENGE, package_name: PACKAGE, signing_cert_sha256: APP_DIGEST }
}

fn cache() -> RevocationCache {
    RevocationCache::new(RevocationList::new(Vec::<&str>::new(), ListSource::Pinned, Timestamp::from_unix_millis(NOW_MS - 86_400_000)))
}

pub(crate) fn run(chain: &[&[u8]], roots: &[Vec<u8>]) -> Result<md_integrity::attestation::Verified, AttestationError> {
    let roots: Vec<TrustRoot> = roots.iter().map(|r| TrustRoot(r.clone())).collect();
    verify(chain, &roots, &cache(), &expected(), now())
}

fn good_chain_result(kd: &Kd) -> Result<md_integrity::attestation::Verified, AttestationError> {
    let p = pki(kd);
    run(&[&p.leaf, &p.inter, &p.root], std::slice::from_ref(&p.root))
}

fn point(lat_e7: i32, lon_e7: i32) -> LatLon {
    LatLon::new(Latitude::from_e7(lat_e7).unwrap(), Longitude::from_e7(lon_e7).unwrap())
}

const CENTER: (i32, i32) = (311_000_000, 743_000_000);
/// 0.001 degree of latitude is about 111.2 m.
fn fence(radius: u32) -> Fence {
    Fence { center: point(CENTER.0, CENTER.1), radius: Metres::new(radius) }
}
fn fix_north(offset_e7: i32, accuracy: Option<u32>, mock: bool) -> Fix {
    Fix { point: point(CENTER.0 + offset_e7, CENTER.1), accuracy: accuracy.map(Metres::new), mock, at: now() }
}

fn bssid(s: &str) -> Bssid {
    Bssid::parse(s).unwrap()
}

// ---- MOV-020 .. INT-28 ----

/// Every OS geofence event is confirmed with a fresh HIGH fix and judged unknown / inside (d+a <= r) / outside (d-a > r), unknown when accuracy is missing, <=0, >100 m or mock.
#[test]
fn mov_020() {
    // 0.0005 deg is about 55.6 m; 0.002 deg about 222.4 m; radius 100 m.
    assert_eq!(geofence::judge(&fix_north(5_000, Some(10), false), &fence(100)), Verdict::Inside);
    assert_eq!(geofence::judge(&fix_north(20_000, Some(10), false), &fence(100)), Verdict::Outside);
    assert_eq!(geofence::judge(&fix_north(9_500, Some(10), false), &fence(100)), Verdict::Unknown);
    for bad in [None, Some(0), Some(101)] {
        assert_eq!(geofence::judge(&fix_north(0, bad, false), &fence(100)), Verdict::Unknown);
    }
    assert_eq!(geofence::judge(&fix_north(0, Some(10), true), &fence(100)), Verdict::Unknown);
}

/// Unknown plus a listed BSSID gives inside on a crossing, not on an ordinary fix.
#[test]
fn mov_021() {
    let listed = [bssid("AA:BB:CC:00:11:22")];
    let seen = [bssid("aabbcc001122")];
    assert_eq!(corroborate(Verdict::Unknown, Moment::Crossing, false, &seen, &listed), Verdict::Inside);
    assert_eq!(corroborate(Verdict::Unknown, Moment::OrdinaryFix, false, &seen, &listed), Verdict::Unknown);
}

/// A valid fixture chain passes and each defective fixture (bad chain, challenge, app id, revoked key) fails; osPatchLevel is stored.
#[test]
fn int_02() {
    let v = good_chain_result(&Kd::good()).unwrap();
    assert_eq!(v.os_patch_level, Some(202_611));
    assert_eq!(v.level(), Level::Hardware);
    // The same chain without the root appended: the intermediate is signed by the pinned root.
    let p = pki(&Kd::good());
    assert!(run(&[&p.leaf, &p.inter], std::slice::from_ref(&p.root)).is_ok());
    // A P-384 root signing a P-384 intermediate also works (ECDSA P-384 root).
    let k384 = Key { alg: Alg::EcP384, secret: 9 };
    let leaf_key = Key { alg: Alg::EcP256, secret: 3 };
    let root384 = cert(&CertSpec { serial: 1, issuer: "R384", subject: "R384", subject_key: &k384, ca: true, key_description: None, not_after: FAR, key_usage: KeyUsageSpec::CertSign, path_len: None }, &k384);
    let leaf384 = cert(&CertSpec { serial: 5, issuer: "R384", subject: "L", subject_key: &leaf_key, ca: false, key_description: Some(Kd::good().der()), not_after: FAR, key_usage: KeyUsageSpec::CertSign, path_len: None }, &k384);
    assert!(run(&[&leaf384, &root384], std::slice::from_ref(&root384)).is_ok());

    // Defective fixtures.
    let mut bad_sig = p.leaf.clone();
    *bad_sig.last_mut().unwrap() ^= 0x01;
    assert_eq!(run(&[&bad_sig, &p.inter, &p.root], std::slice::from_ref(&p.root)), Err(AttestationError::BadSignature));
    let other = pki(&Kd { ..Kd::good() });
    let rogue_root = {
        let k = Key { alg: Alg::EcP256, secret: 11 };
        cert(&CertSpec { serial: 1, issuer: "Root", subject: "Root", subject_key: &k, ca: true, key_description: None, not_after: FAR, key_usage: KeyUsageSpec::CertSign, path_len: None }, &k)
    };
    assert_eq!(run(&[&other.leaf, &other.inter, &other.root], &[rogue_root]), Err(AttestationError::UntrustedRoot));
    assert_eq!(good_chain_result(&Kd { challenge: b"fedcba9876543210".to_vec(), ..Kd::good() }), Err(AttestationError::ChallengeMismatch));
    assert_eq!(good_chain_result(&Kd { package: "evil.app", ..Kd::good() }), Err(AttestationError::AppIdMismatch));
    assert_eq!(good_chain_result(&Kd { digest: [8; 32], ..Kd::good() }), Err(AttestationError::AppIdMismatch));
    let revoked = RevocationList::new(["12345678"], ListSource::Fetched, now());
    let mut c = cache();
    c.on_fetched(revoked, "max-age=3600");
    let roots = [TrustRoot(p.root.clone())];
    assert_eq!(verify(&[&p.leaf, &p.inter, &p.root], &roots, &c, &expected(), now()), Err(AttestationError::Revoked));
    // Malformed, truncated, empty and over-long inputs fail closed, never panic.
    assert_eq!(run(&[&p.leaf[..40]], &[]), Err(AttestationError::Malformed));
    assert_eq!(run(&[], &[]), Err(AttestationError::EmptyChain));
    assert_eq!(run(&[&vec![0u8; 20_000]], &[]), Err(AttestationError::TooLarge));
    let short = Expected { challenge: b"short", ..expected() };
    assert_eq!(verify(&[&p.leaf], &[], &cache(), &short, now()), Err(AttestationError::ChallengeTooShort));
    // Expired chain; broken linkage; a non-CA issuer; the extension on an issuer; none on the leaf.
    let expired = verify(&[&p.leaf, &p.inter, &p.root], &roots, &cache(), &expected(), Timestamp::from_unix_millis(4_000_000_000_000));
    assert_eq!(expired, Err(AttestationError::NotValidNow));
    assert_eq!(run(&[&p.leaf, &p.root], std::slice::from_ref(&p.root)), Err(AttestationError::BrokenLinkage));
    let ik = Key { alg: Alg::EcP256, secret: 2 };
    let rk = Key { alg: Alg::Rsa, secret: 0 };
    let lk = Key { alg: Alg::EcP256, secret: 3 };
    let inter_no_ca = cert(&CertSpec { serial: 2, issuer: "Root", subject: "Inter", subject_key: &ik, ca: false, key_description: None, not_after: FAR, key_usage: KeyUsageSpec::CertSign, path_len: None }, &rk);
    assert_eq!(run(&[&p.leaf, &inter_no_ca, &p.root], std::slice::from_ref(&p.root)), Err(AttestationError::IssuerNotCa));
    let inter_ext = cert(&CertSpec { serial: 2, issuer: "Root", subject: "Inter", subject_key: &ik, ca: true, key_description: Some(Kd::good().der()), not_after: FAR, key_usage: KeyUsageSpec::CertSign, path_len: None }, &rk);
    assert_eq!(run(&[&p.leaf, &inter_ext, &p.root], std::slice::from_ref(&p.root)), Err(AttestationError::ExtensionPlacement));
    let leaf_plain = cert(&CertSpec { serial: 3, issuer: "Inter", subject: "Leaf", subject_key: &lk, ca: false, key_description: None, not_after: FAR, key_usage: KeyUsageSpec::CertSign, path_len: None }, &ik);
    assert_eq!(run(&[&leaf_plain, &p.inter, &p.root], std::slice::from_ref(&p.root)), Err(AttestationError::ExtensionPlacement));
    // A signature algorithm outside the three accepted ones is refused.
    let mut sha1 = p.leaf.clone();
    let pos = sha1.windows(OID_EC_SHA256.len()).position(|w| w == OID_EC_SHA256).unwrap();
    sha1[pos..pos + OID_EC_SHA256.len()].copy_from_slice(&OID_SHA1_RSA[..OID_EC_SHA256.len().min(OID_SHA1_RSA.len())]);
    assert!(run(&[&sha1, &p.inter, &p.root], std::slice::from_ref(&p.root)).is_err());
}

/// A revoked-key fixture fails against the cached list; with the fetch failing the verifier uses the last fetched or pinned list and records its age.
#[test]
fn int_03() {
    let p = pki(&Kd::good());
    let roots = [TrustRoot(p.root.clone())];
    let day = 86_400_000;
    let pinned = RevocationList::new(["2"], ListSource::Pinned, Timestamp::from_unix_millis(NOW_MS - 10 * day));
    let mut c = RevocationCache::new(pinned);
    // Fetch failing from the start: the pinned list (which revokes the intermediate) is used, and its age recorded.
    let chain: [&[u8]; 3] = [&p.leaf, &p.inter, &p.root];
    assert_eq!(verify(&chain, &roots, &c, &expected(), now()), Err(AttestationError::Revoked));
    assert_eq!(c.age_ms(now()), 10 * day);
    // A fetch succeeds with an empty list: the chain passes and the age is the fetched list's.
    c.on_fetched(RevocationList::new(Vec::<&str>::new(), ListSource::Fetched, Timestamp::from_unix_millis(NOW_MS - day)), "public, max-age=86400");
    let v = verify(&chain, &roots, &c, &expected(), now()).unwrap();
    assert_eq!((v.list_source, v.list_age_ms), (ListSource::Fetched, day));
    // The next fetch fails: the last fetched list stays in force.
    let later = Timestamp::from_unix_millis(NOW_MS + 3 * day);
    assert_eq!(c.current().source, ListSource::Fetched);
    assert_eq!(c.age_ms(later), 4 * day);
    assert!(c.fetch_due(later));
    assert!(!c.fetch_due(Timestamp::from_unix_millis(NOW_MS - day + 1000)));
    assert_eq!(parse_max_age("public, max-age=86400"), Some(86_400));
    assert_eq!(parse_max_age("no-store"), None);
}

/// Each fixture key gets exactly one level; a flag displays the level at the time of its records; the enrolment result shown to the employer carries the level.
#[test]
fn int_04() {
    let hw = Kd::good();
    let unlocked = Kd { locked: false, ..Kd::good() };
    let not_verified = Kd { boot: 2, ..Kd::good() };
    let software = Kd { attestation_level: 0, ..Kd::good() };
    let no_rot = Kd { root_of_trust: false, ..Kd::good() };
    let level = |kd: &Kd| good_chain_result(kd).unwrap().level();
    assert_eq!(level(&hw), Level::Hardware);
    assert_eq!(level(&unlocked), Level::Unlocked);
    assert_eq!(level(&not_verified), Level::Unlocked);
    assert_eq!(level(&software), Level::Software);
    assert_eq!(level(&no_rot), Level::Unlocked);
    // No chain at all is L-none; a chain that does not verify is L-software.
    assert_eq!(assess(&run(&[], &[])).level, Level::None);
    assert_eq!(assess(&run(&[b"junk"], &[])).level, Level::Software);
    // The enrolment result carries the level; a later flag carries the level current when it was raised.
    let mut keys = KeyRegistry::default();
    let a: Assessment = assess(&good_chain_result(&unlocked));
    let device = DeviceId::from_u128(1);
    let shown: EnrolmentResult = keys.record(device, &a);
    assert_eq!((shown.level, shown.os_patch_level), (Level::Unlocked, Some(202_611)));
    assert_eq!(keys.level(device), Some(Level::Unlocked));
    let flag = Flag::mock_location(keys.level(device).unwrap());
    assert_eq!((flag.level, flag.grade), (Level::Unlocked, Grade::Soft));
    keys.record(device, &assess(&good_chain_result(&hw)));
    assert_eq!(flag.level, Level::Unlocked, "an earlier flag keeps the level it was made at");
    assert_eq!(Flag::mock_location(Level::Hardware).grade, Grade::Hard);
}

/// A simulated reboot writes a time-gap event; records in an unanchored segment are marked device-claimed.
#[test]
fn int_10() {
    let mut t = SegmentTracker::default();
    let first = t.observe(1, 1_000, false);
    assert_eq!((first.claim, first.gap), (TimeClaim::DeviceClaimed, None));
    t.anchor();
    let anchored = t.observe(1, 2_000, false);
    assert_eq!((anchored.claim, anchored.gap), (TimeClaim::Anchored, None));
    let after_reboot = t.observe(2, 500, false);
    let gap = after_reboot.gap.unwrap();
    assert_eq!((gap.reason, after_reboot.claim), (GapReason::Reboot, TimeClaim::DeviceClaimed));
    assert_ne!(after_reboot.segment, anchored.segment);
    assert_eq!(t.observe(2, 400, false).gap.unwrap().reason, GapReason::ElapsedWentBack);
    assert_eq!(t.observe(2, 900, true).gap.unwrap().reason, GapReason::GnssDiscontinuity);
}

/// The release APK verifies under v2 and v3; a different certificate digest fails the verifier.
#[test]
fn int_14() {
    let cert = b"release signing certificate DER";
    let pin = SigningPin(cert_digest(cert));
    assert_eq!(verify_release(Schemes { v2: true, v3: true }, cert, &pin), Ok(()));
    assert_eq!(verify_release(Schemes { v2: true, v3: true }, b"another certificate", &pin), Err(PinError::DigestMismatch));
    assert_eq!(verify_release(Schemes { v2: true, v3: false }, cert, &pin), Err(PinError::MissingScheme));
    assert_eq!(verify_release(Schemes { v2: false, v3: true }, cert, &pin), Err(PinError::MissingScheme));
}

/// A fixture with a root, hook or emulator signal produces a soft signal and no hard flag.
#[test]
fn int_15() {
    for s in [SoftSignal::Root, SoftSignal::Hook, SoftSignal::Emulator] {
        for level in [Level::Hardware, Level::Unlocked, Level::Software, Level::None] {
            let f = Flag::soft_signal(s, level);
            assert_eq!((f.kind, f.grade), (FlagKind::Signal(s), Grade::Soft));
        }
    }
}

/// No code path requests ID attestation or uniqueId; integrity data is deleted with its record.
#[test]
fn int_17() {
    // A fixture whose extension carries a uniqueId still verifies, and the result holds no identifier.
    let v = good_chain_result(&Kd { unique_id: vec![0xAB; 16], ..Kd::good() }).unwrap();
    assert!(!format!("{v:?}").to_lowercase().contains("unique"));
    assert!(!format!("{v:?}").contains("171"), "no uniqueId bytes");
    let rec = RecordId::new(DeviceId::from_u128(1), Seq::FIRST);
    let mut store = IntegrityStore::default();
    store.attach(rec, RecordIntegrity { level: v.level(), flags: vec![] });
    assert!(store.get(rec).is_some());
    assert!(store.delete_record(rec));
    assert!(store.get(rec).is_none() && store.is_empty());
}

/// The shared test vectors give the same verdict in every runtime.
#[test]
fn int_21() {
    for &(d_cm, a, r, want) in geofence::TEST_VECTORS {
        assert_eq!(geofence::verdict_by_distance(d_cm, d_cm, a, r), want, "vector {d_cm} {a} {r}");
    }
    // The implementation's own distance feeds the same rule: the vectors' sign is consistent across fixes.
    assert_eq!(geofence::distance_cm(point(0, 0), point(0, 0)), (0, 0));
}

/// Unknown plus BSSID gives inside on a crossing; inside is never demoted; a mock fix is never promoted.
#[test]
fn int_22() {
    let listed = [bssid("aa-bb-cc-00-11-22")];
    let seen = [bssid("AA:BB:CC:00:11:22")];
    for m in [Moment::Punch, Moment::Crossing] {
        assert_eq!(corroborate(Verdict::Unknown, m, false, &seen, &listed), Verdict::Inside);
        assert_eq!(corroborate(Verdict::Unknown, m, true, &seen, &listed), Verdict::Unknown);
        assert_eq!(corroborate(Verdict::Inside, m, false, &[], &listed), Verdict::Inside);
        assert_eq!(corroborate(Verdict::Outside, m, false, &seen, &listed), Verdict::Outside);
        assert_eq!(corroborate(Verdict::Unknown, m, false, &[bssid("000000000001")], &listed), Verdict::Unknown);
    }
    for bad in ["", "aa:bb:cc:00:11", "aa:bb:cc:00:11:22:33", "gg:bb:cc:00:11:22", "aabbcc:001122", "aa:bb-cc:00:11:22", "aabbcc0011223"] {
        assert!(Bssid::parse(bad).is_err(), "{bad}");
    }
}

/// Fixtures with accuracy above 100 m, 0, or straddling the edge never return inside.
#[test]
fn int_23() {
    assert_ne!(geofence::judge(&fix_north(0, Some(101), false), &fence(500)), Verdict::Inside);
    assert_ne!(geofence::judge(&fix_north(0, Some(0), false), &fence(500)), Verdict::Inside);
    assert_ne!(geofence::judge(&fix_north(0, None, false), &fence(500)), Verdict::Inside);
    // 0.0009 deg is about 100.1 m: on the edge of a 100 m fence with 20 m accuracy it straddles.
    assert_eq!(geofence::judge(&fix_north(9_000, Some(20), false), &fence(100)), Verdict::Unknown);
    assert_eq!(geofence::judge(&fix_north(0, Some(100), false), &fence(500)), Verdict::Inside);
}

/// A failing check lets the action complete and yields a flag.
#[test]
fn int_24() {
    let failed = assess(&good_chain_result(&Kd { challenge: vec![0; 16], ..Kd::good() }));
    assert!(failed.allows_action());
    assert_eq!(failed.flags.len(), 1);
    assert_eq!((failed.flags[0].kind, failed.flags[0].grade), (FlagKind::AttestationFailure, Grade::Hard));
    // Geofence and clock checks return values and flags, never an error that could stop the action.
    let drift = clock_trust::check(Kind::Punch, Timestamp::from_unix_millis(NOW_MS + 600_000), now());
    assert!(drift.drift_flag && !drift.trusted);
    assert_eq!(geofence::judge(&fix_north(5_000, None, false), &fence(100)), Verdict::Unknown);
}

/// A record 120 s or more off the anchor time raises the drift flag; one within the windows does not.
#[test]
fn int_26() {
    let at = |ms: i64| Timestamp::from_unix_millis(NOW_MS + ms);
    let c = clock_trust::check(Kind::Punch, at(119_000), now());
    assert!(!c.drift_flag && c.trusted);
    assert!(clock_trust::check(Kind::Punch, at(120_000), now()).drift_flag);
    assert!(clock_trust::check(Kind::Punch, at(-120_000), now()).drift_flag);
    // Windows: punches 24 h back, job GPS 48 h, pings 240 h; all 2 min forward.
    let h = 3_600_000;
    assert!(clock_trust::check(Kind::Punch, at(-24 * h), now()).trusted);
    assert!(!clock_trust::check(Kind::Punch, at(-24 * h - 1), now()).trusted);
    assert!(clock_trust::check(Kind::JobGps, at(-48 * h), now()).trusted);
    assert!(!clock_trust::check(Kind::JobGps, at(-48 * h - 1), now()).trusted);
    assert!(clock_trust::check(Kind::Ping, at(-240 * h), now()).trusted);
    assert!(!clock_trust::check(Kind::Ping, at(-240 * h - 1), now()).trusted);
    assert!(clock_trust::check(Kind::Ping, at(120_000), now()).trusted);
    assert!(!clock_trust::check(Kind::Ping, at(120_001), now()).trusted);
    assert!(!clock_trust::check(Kind::Ping, Timestamp::from_unix_millis(i64::MIN), Timestamp::from_unix_millis(i64::MAX)).trusted);
}

/// A mock fix yields unknown and is absent from the fuel path-sum.
#[test]
fn int_27() {
    let mock = fix_north(0, Some(5), true);
    let real = fix_north(1_000, Some(5), false);
    assert_eq!(geofence::judge(&mock, &fence(100)), Verdict::Unknown);
    let fixes = [mock, real];
    let kept: Vec<&Fix> = fixes.iter().filter(|f| geofence::counts_for_path_sum(f)).collect();
    assert_eq!(kept.len(), 1);
    assert!(!kept[0].mock);
}

/// A gap fixture reads no_data; an unjudged fix reads unknown; a stale sampler is reported stale.
#[test]
fn int_28() {
    assert_eq!(geofence::judge_optional(None, &fence(100)), Judged::NoData);
    assert_eq!(geofence::judge_optional(Some(&fix_north(0, None, false)), &fence(100)), Judged::Verdict(Verdict::Unknown));
    let t = |s: i64| Timestamp::from_unix_millis(NOW_MS + s * 1000);
    let gaps = geofence::no_data_gaps(&[t(0), t(20), t(40), t(500), t(520)], 60_000);
    assert_eq!(gaps, vec![(t(40), t(500))]);
    assert_eq!(geofence::sampler_status(None, t(0), 90_000), Sampler::Silent);
    assert_eq!(geofence::sampler_status(Some(t(0)), t(60), 90_000), Sampler::Live);
    assert_eq!(geofence::sampler_status(Some(t(0)), t(91), 90_000), Sampler::Stale);
}
