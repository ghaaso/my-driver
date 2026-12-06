//! Owner unit: md-c-records
//! The upcaster trait: old payload versions are read by lifting them one version at a time; the
//! log is never migrated in place.

use crate::cbor::CborError;
use crate::tags::Tag;

/// Lifts the payload of `tag` from `lifts_version` to `lifts_version + 1`.
pub trait Upcaster {
    fn tag(&self) -> Tag;
    fn lifts_version(&self) -> u16;
    fn upcast(&self, payload: &[u8]) -> Result<Vec<u8>, CborError>;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UpcastError {
    #[error("no upcaster for tag {tag} from version {version}")]
    Missing { tag: u16, version: u16 },
    #[error("stored version {found} is newer than the current {current}")]
    TooNew { found: u16, current: u16 },
    #[error(transparent)]
    Cbor(#[from] CborError),
}

/// Applies upcasters in turn until `payload` is at `current`.
pub fn upcast_to(
    upcasters: &[&dyn Upcaster],
    tag: Tag,
    stored: u16,
    current: u16,
    payload: Vec<u8>,
) -> Result<Vec<u8>, UpcastError> {
    if stored > current {
        return Err(UpcastError::TooNew {
            found: stored,
            current,
        });
    }
    let mut payload = payload;
    for version in stored..current {
        let step = upcasters
            .iter()
            .find(|u| u.tag() == tag && u.lifts_version() == version)
            .ok_or(UpcastError::Missing {
                tag: tag.get(),
                version,
            })?;
        payload = step.upcast(&payload)?;
    }
    Ok(payload)
}
