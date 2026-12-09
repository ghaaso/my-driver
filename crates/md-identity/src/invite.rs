//! Owner unit: md-identity-enrol
//! Module `invite` of md-identity: the in-person invite code and its QR payload (PROF-009, D-48): single use, valid 10 minutes, at least 8 characters, locked after 5 wrong tries.
//! The code the server makes is 8 digits, shown and typed as 4+4 (Q1); a typed code is a bare code that names no household, so the server finds the household from the code.

use md_types::ids::HouseholdId;
use md_types::time::{Minutes, Timestamp};

pub const MIN_CODE_LEN: usize = 8;
pub const MAX_CODE_LEN: usize = 64;
pub const VALIDITY: Minutes = Minutes::new(10);
pub const MAX_WRONG_TRIES: u8 = 5;
/// The digits of the code the server issues and a person types (shown 4+4, Q1).
pub const CODE_DIGITS: usize = 8;
/// A typed or pasted text longer than this is refused before it is looked at.
const MAX_TYPED_CHARS: usize = 32;
const QR_PREFIX: &str = "mdinv1";

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum InviteError {
    #[error("invite code must be {MIN_CODE_LEN} to {MAX_CODE_LEN} ASCII alphanumerics")]
    BadCode,
    #[error("invite already used")]
    Used,
    #[error("invite expired")]
    Expired,
    #[error("invite locked after too many wrong tries")]
    Locked,
    #[error("wrong invite code")]
    WrongCode,
    #[error("malformed QR payload")]
    BadQr,
}

fn valid_code(code: &str) -> bool {
    (MIN_CODE_LEN..=MAX_CODE_LEN).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Length-independent comparison of the secret code (no early exit on the first differing byte).
fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut diff = u8::from(a.len() != b.len());
    for (i, x) in a.iter().enumerate() {
        diff |= x ^ b.get(i).copied().unwrap_or(0);
    }
    diff == 0
}

/// One invite on the owner's phone.
#[derive(Clone, Debug)]
pub struct Invite {
    household: HouseholdId,
    code: String,
    expires_at: Timestamp,
    wrong_tries: u8,
    used: bool,
}

impl Invite {
    /// `code` comes from the caller's random source.
    pub fn issue(household: HouseholdId, code: &str, now: Timestamp) -> Result<Self, InviteError> {
        if !valid_code(code) {
            return Err(InviteError::BadCode);
        }
        let expires_at = now.checked_add(VALIDITY).map_err(|_| InviteError::BadCode)?;
        Ok(Self { household, code: code.to_owned(), expires_at, wrong_tries: 0, used: false })
    }

    pub fn household(&self) -> HouseholdId {
        self.household
    }

    /// The text the owner's phone encodes in the QR code.
    pub fn qr_payload(&self) -> String {
        format!("{QR_PREFIX}.{:032x}.{}", self.household.as_u128(), self.code)
    }

    /// Spends the invite for `presented`. Used, locked and expired are checked before the code, so a dead invite reveals nothing.
    pub fn redeem(&mut self, presented: &str, now: Timestamp) -> Result<HouseholdId, InviteError> {
        if self.used {
            return Err(InviteError::Used);
        }
        if self.wrong_tries >= MAX_WRONG_TRIES {
            return Err(InviteError::Locked);
        }
        if now > self.expires_at {
            return Err(InviteError::Expired);
        }
        if !valid_code(presented) || !ct_eq(presented, &self.code) {
            self.wrong_tries += 1;
            return Err(InviteError::WrongCode);
        }
        self.used = true;
        Ok(self.household)
    }
}

/// Parses a scanned QR payload into the household and the code to present. Strict: any deviation is refused.
pub fn parse_qr(payload: &str) -> Result<(HouseholdId, String), InviteError> {
    let mut parts = payload.split('.');
    let (Some(QR_PREFIX), Some(hex), Some(code), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return Err(InviteError::BadQr);
    };
    if hex.len() != 32 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) || !valid_code(code) {
        return Err(InviteError::BadQr);
    }
    let id = u128::from_str_radix(hex, 16).map_err(|_| InviteError::BadQr)?;
    Ok((HouseholdId::from_u128(id), code.to_owned()))
}

/// What a person or a QR scan presented.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Presented {
    /// The text of the QR code: it names the household.
    Qr(HouseholdId, String),
    /// A typed code, digits only: the server finds its household from the code.
    Bare(String),
}

/// A typed code: exactly 8 digits once spaces and hyphens (the 4+4 grouping) are dropped; anything else is refused.
pub fn parse_bare(text: &str) -> Result<String, InviteError> {
    if text.len() > MAX_TYPED_CHARS {
        return Err(InviteError::BadCode);
    }
    let digits: String = text.chars().filter(|c| !matches!(c, ' ' | '-')).collect();
    if digits.len() != CODE_DIGITS || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(InviteError::BadCode);
    }
    Ok(digits)
}

/// The code as shown to a person: `1234 5678` (4+4). Text that is not 8 digits comes back unchanged.
pub fn format_code(code: &str) -> String {
    match code.split_at_checked(CODE_DIGITS / 2) {
        Some((head, tail)) if code.len() == CODE_DIGITS && code.bytes().all(|b| b.is_ascii_digit()) => format!("{head} {tail}"),
        _ => code.to_owned(),
    }
}

/// Reads what was presented: the text of the QR code (`mdinv1.<household>.<code>`) or a bare typed code. Strict: any deviation is refused.
pub fn parse_presented(text: &str) -> Result<Presented, InviteError> {
    if text.starts_with(QR_PREFIX) {
        parse_qr(text).map(|(household, code)| Presented::Qr(household, code))
    } else {
        parse_bare(text).map(Presented::Bare)
    }
}
