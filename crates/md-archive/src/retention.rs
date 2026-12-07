//! Owner unit: md-archive
//! Retention: the archive keeps everything (UR-8, UR-9, RL-13). The one deletion is the face-check evidence photo (RL-17);
//! phones drop a record only after the archive's acknowledgement, 90 days after it was made (OA-9).

use md_core::ports::Clock;
use md_types::time::{Minutes, TimeError, Timestamp};

use crate::objects::{Ack, Archive, ArchiveError, KeyProvider, ObjectBackend, ObjectId, ObjectKind};

/// Records, traces and photos stay this long on the phones.
pub const PHONE_DAYS: u32 = 90;
/// A face-check photo is deleted this long after its flag closes (UR-4, SRV-06).
pub const FACE_CHECK_PHOTO_DAYS: u32 = 30;
const MINUTES_PER_DAY: u32 = 24 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retention {
    Forever,
    DeleteAfterDays(u32),
}

pub const fn retention(kind: ObjectKind) -> Retention {
    match kind {
        ObjectKind::FaceCheckPhoto => Retention::DeleteAfterDays(FACE_CHECK_PHOTO_DAYS),
        _ => Retention::Forever,
    }
}

/// The deletion deadline of an object whose retention clock starts at `from` (the flag's close for a face-check photo).
pub fn deadline(kind: ObjectKind, from: Timestamp) -> Result<Option<Timestamp>, TimeError> {
    match retention(kind) {
        Retention::Forever => Ok(None),
        Retention::DeleteAfterDays(days) => from.checked_add(Minutes::new(days * MINUTES_PER_DAY)).map(Some),
    }
}

/// A phone drops an object only when it is 90 days old and the archive acknowledged this very object.
pub fn phone_may_drop(created: Timestamp, now: Timestamp, id: ObjectId, ack: Option<&Ack>) -> bool {
    let due = created.checked_add(Minutes::new(PHONE_DAYS * MINUTES_PER_DAY)).is_ok_and(|t| now >= t);
    due && ack.is_some_and(|a| a.id == id)
}

/// One logged deletion (ADR-004 D4: "logs each deletion").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deletion {
    pub household: md_types::ids::HouseholdId,
    pub id: ObjectId,
    pub kind: ObjectKind,
    pub at: Timestamp,
}

/// The deletion job: removes only objects whose deadline passed AND whose kind still allows deletion.
pub async fn sweep<B: ObjectBackend, K: KeyProvider, C: Clock>(archive: &Archive<B, K, C>) -> Result<Vec<Deletion>, ArchiveError> {
    let now = archive.clock.now()?;
    let mut log = Vec::new();
    for (household, id, kind) in archive.backend.expired(now).await? {
        // A deadline on a keep-forever kind is corrupt data, never a licence to delete.
        if retention(kind) == Retention::Forever {
            continue;
        }
        archive.backend.delete(household, id).await?;
        log.push(Deletion { household, id, kind, at: now });
    }
    Ok(log)
}
