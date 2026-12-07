//! Owner unit: md-sync
//! Module `cursor` of md-sync: pull from a cursor; every page from the server is untrusted and checked before it is applied.

use std::collections::BTreeSet;

use md_types::ids::RecordId;

pub const MAX_PAGE_ITEMS: usize = 500;
pub const MAX_ITEM_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PullError {
    #[error("page has {0} items, over the limit")]
    TooManyItems(usize),
    #[error("an item is {0} bytes, over the limit")]
    ItemTooLarge(usize),
    #[error("next cursor does not advance")]
    CursorNotAdvancing,
    #[error("the same record id appears twice")]
    DuplicateId,
    #[error("item failed verification: {0}")]
    Unverified(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PulledItem {
    pub id: RecordId,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub items: Vec<PulledItem>,
    pub next: u64,
}

/// The position of the last page applied (0 = nothing yet).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cursor(u64);

impl Cursor {
    pub const fn new(v: u64) -> Self {
        Self(v)
    }

    pub const fn get(self) -> u64 {
        self.0
    }

    /// Checks sizes, uniqueness, cursor progress and, through `verify` (signature and chain link
    /// of the record, supplied by the caller), each item. Returns the new cursor and the items; on error nothing advances.
    pub fn accept(
        self,
        page: Page,
        verify: impl Fn(&PulledItem) -> Result<(), String>,
    ) -> Result<(Cursor, Vec<PulledItem>), PullError> {
        if page.items.len() > MAX_PAGE_ITEMS {
            return Err(PullError::TooManyItems(page.items.len()));
        }
        if page.next < self.0 || (page.next == self.0 && !page.items.is_empty()) {
            return Err(PullError::CursorNotAdvancing);
        }
        let mut seen = BTreeSet::new();
        for it in &page.items {
            if it.bytes.len() > MAX_ITEM_BYTES {
                return Err(PullError::ItemTooLarge(it.bytes.len()));
            }
            if !seen.insert(it.id) {
                return Err(PullError::DuplicateId);
            }
            verify(it).map_err(PullError::Unverified)?;
        }
        Ok((Cursor(page.next), page.items))
    }
}
