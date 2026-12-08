//! Owner unit: md-x-int-client
//! The device folder's small state file (`device.json`): ids, session tokens, the pull cursor, the upload mark and the
//! idempotency counter. `records.db` (the records themselves) is opened by `Device` through md-store-sqlite.
//!
//! The file is untrusted input on every open (a half-written, edited or foreign file must give `ClientError::Folder`, never a
//! panic), so every field is checked after parsing. It is written whole to a temporary name and renamed over the old one, so a
//! crash leaves the old or the new file, never half of one.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::Path;

use md_wire::codec;
use serde::{Deserialize, Serialize};

use crate::error::ClientError;

/// The state file's name inside the device folder.
pub const STATE_FILE: &str = "device.json";
/// The records database's name inside the device folder.
pub const RECORDS_FILE: &str = "records.db";

const STATE_VERSION: u32 = 1;
const MAX_STATE_BYTES: u64 = 1024 * 1024;
const MAX_TOKEN_CHARS: usize = 512;
/// The most devices one household's records may name (more is a hostile server, and the state file would stop opening).
pub const MAX_DEVICES: usize = 10_000;
const MAX_CURSOR_CHARS: usize = 20;

/// What this device is in its household.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Owner,
    Driver,
}

/// The state file. Tokens are secrets: there is no `Debug` impl that prints them.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FolderState {
    pub version: u32,
    /// 32 lower-case hex digits once enrolled.
    #[serde(default)]
    pub household: Option<String>,
    #[serde(default)]
    pub role: Option<Role>,
    #[serde(default)]
    pub access_token: Option<String>,
    #[serde(default)]
    pub refresh_token: Option<String>,
    /// The server's pull cursor (decimal digits), empty before the first pull.
    #[serde(default)]
    pub cursor: String,
    /// The highest own sequence number the server has accepted.
    #[serde(default)]
    pub uploaded_seq: u64,
    /// Counts the mutating requests this device made; part of every `Idempotency-Key`.
    #[serde(default)]
    pub idem_counter: u64,
    /// Devices (32 hex digits) whose records are in `records.db` after a pull.
    #[serde(default)]
    pub devices: BTreeSet<String>,
}

impl std::fmt::Debug for FolderState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FolderState")
            .field("household", &self.household)
            .field("role", &self.role)
            .field("tokens", &self.access_token.is_some())
            .field("cursor", &self.cursor)
            .field("uploaded_seq", &self.uploaded_seq)
            .finish_non_exhaustive()
    }
}

impl Default for FolderState {
    fn default() -> Self {
        Self {
            version: STATE_VERSION,
            household: None,
            role: None,
            access_token: None,
            refresh_token: None,
            cursor: String::new(),
            uploaded_seq: 0,
            idem_counter: 0,
            devices: BTreeSet::new(),
        }
    }
}

fn folder_err(what: &str, detail: impl std::fmt::Display) -> ClientError {
    ClientError::Folder(format!("{what}: {detail}"))
}

/// True for a token that can sit in an `Authorization` header: 1 to 512 printable ASCII characters.
pub fn token_is_sane(token: &str) -> bool {
    (1..=MAX_TOKEN_CHARS).contains(&token.len()) && token.bytes().all(|b| b.is_ascii_graphic())
}

/// True for a cursor the server could have made: decimal digits only, at most 20 of them, and a `u64`.
pub fn cursor_is_sane(cursor: &str) -> bool {
    cursor.is_empty() || (cursor.len() <= MAX_CURSOR_CHARS && cursor.bytes().all(|b| b.is_ascii_digit()) && cursor.parse::<u64>().is_ok())
}

impl FolderState {
    /// Refuses a state whose fields could not have been written by this crate.
    pub fn validate(&self) -> Result<(), ClientError> {
        if self.version != STATE_VERSION {
            return Err(folder_err(STATE_FILE, format!("version {} is not {STATE_VERSION}", self.version)));
        }
        if let Some(h) = &self.household {
            codec::household_id_from_hex(h).map_err(|_| folder_err(STATE_FILE, "household is not 32 hex digits"))?;
        }
        for t in [&self.access_token, &self.refresh_token].into_iter().flatten() {
            if !token_is_sane(t) {
                return Err(folder_err(STATE_FILE, "a token is malformed"));
            }
        }
        if self.household.is_some() != (self.role.is_some() && self.access_token.is_some() && self.refresh_token.is_some()) {
            return Err(folder_err(STATE_FILE, "household, role and tokens must be present together"));
        }
        if !cursor_is_sane(&self.cursor) {
            return Err(folder_err(STATE_FILE, "cursor is not a number"));
        }
        if self.devices.len() > MAX_DEVICES {
            return Err(folder_err(STATE_FILE, "too many devices"));
        }
        for d in &self.devices {
            codec::device_id_from_hex(d).map_err(|_| folder_err(STATE_FILE, "a device id is not 32 hex digits"))?;
        }
        Ok(())
    }

    /// Reads `device.json` from `folder`; a missing file is a fresh state, anything unreadable or invalid is an error.
    pub fn load(folder: &Path) -> Result<Self, ClientError> {
        let path = folder.join(STATE_FILE);
        let meta = match fs::metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(folder_err(STATE_FILE, e)),
        };
        if !meta.is_file() || meta.len() > MAX_STATE_BYTES {
            return Err(folder_err(STATE_FILE, "not a regular file of sane size"));
        }
        let bytes = fs::read(&path).map_err(|e| folder_err(STATE_FILE, e))?;
        let state: Self = serde_json::from_slice(&bytes).map_err(|e| folder_err(STATE_FILE, format!("not valid state: {e}")))?;
        state.validate()?;
        Ok(state)
    }

    /// Writes the state atomically (temporary file, flush to disk, rename over the old file).
    pub fn save(&self, folder: &Path) -> Result<(), ClientError> {
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| folder_err(STATE_FILE, e))?;
        let tmp = folder.join(format!("{STATE_FILE}.tmp"));
        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&tmp).map_err(|e| folder_err(STATE_FILE, e))?;
        file.write_all(&bytes).map_err(|e| folder_err(STATE_FILE, e))?;
        file.sync_all().map_err(|e| folder_err(STATE_FILE, e))?;
        drop(file);
        fs::rename(&tmp, folder.join(STATE_FILE)).map_err(|e| folder_err(STATE_FILE, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_state_is_valid_and_has_no_secrets_in_debug() {
        let mut state = FolderState::default();
        assert!(state.validate().is_ok());
        state.access_token = Some("secret-token".to_owned());
        assert!(!format!("{state:?}").contains("secret-token"));
    }

    #[test]
    fn odd_fields_are_refused() {
        let mut state = FolderState { household: Some("nothex".to_owned()), ..FolderState::default() };
        assert!(state.validate().is_err());
        state = FolderState { cursor: "12x".to_owned(), ..FolderState::default() };
        assert!(state.validate().is_err());
        state = FolderState { cursor: "99999999999999999999999".to_owned(), ..FolderState::default() };
        assert!(state.validate().is_err());
        assert!(cursor_is_sane("") && cursor_is_sane("42") && !cursor_is_sane("-1"));
        assert!(token_is_sane("abc") && !token_is_sane("") && !token_is_sane("a b") && !token_is_sane("a\r\nb"));
    }
}
