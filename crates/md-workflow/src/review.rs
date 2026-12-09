//! Owner unit: md-workflow-errands
//! Pending review (WF-39): driver-added items wait for the employer; duplicates are merged by a pointer, never deleted.

use md_types::time::Timestamp;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ItemId(usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Place,
    ErrandStop,
    FuelStation,
    ChecklistChoice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemState {
    PendingReview,
    Approved,
    /// `merged_into`: this item is a duplicate of the target.
    MergedInto(ItemId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind: ItemKind,
    pub state: ItemState,
    pub added_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewEvent {
    Added(ItemId),
    Approved(ItemId),
    Merged { duplicate: ItemId, into: ItemId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReviewError {
    #[error("no such item")]
    Unknown,
    #[error("item is not pending review")]
    NotPending,
    #[error("merge target must be an approved item of the same kind")]
    BadTarget,
}

/// Items are only added and re-stated; there is no remove.
#[derive(Clone, Debug, Default)]
pub struct ReviewBook {
    items: Vec<Item>,
    events: Vec<ReviewEvent>,
}

impl ReviewBook {
    /// A driver adds an item: it starts pending.
    pub fn add(&mut self, kind: ItemKind, now: Timestamp) -> ItemId {
        let id = ItemId(self.items.len());
        self.items.push(Item { kind, state: ItemState::PendingReview, added_at: now });
        self.events.push(ReviewEvent::Added(id));
        id
    }

    pub fn get(&self, id: ItemId) -> Option<&Item> {
        self.items.get(id.0)
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn events(&self) -> &[ReviewEvent] {
        &self.events
    }

    fn pending_mut(&mut self, id: ItemId) -> Result<&mut Item, ReviewError> {
        let item = self.items.get_mut(id.0).ok_or(ReviewError::Unknown)?;
        if item.state == ItemState::PendingReview { Ok(item) } else { Err(ReviewError::NotPending) }
    }

    pub fn approve(&mut self, id: ItemId) -> Result<(), ReviewError> {
        self.pending_mut(id)?.state = ItemState::Approved;
        self.events.push(ReviewEvent::Approved(id));
        Ok(())
    }

    /// Mark `duplicate` as merged into `into` by an event; both records stay.
    pub fn merge(&mut self, duplicate: ItemId, into: ItemId) -> Result<(), ReviewError> {
        let target = *self.get(into).ok_or(ReviewError::Unknown)?;
        let kind = self.pending_mut(duplicate)?.kind;
        if duplicate == into || target.state != ItemState::Approved || target.kind != kind {
            return Err(ReviewError::BadTarget);
        }
        self.pending_mut(duplicate)?.state = ItemState::MergedInto(into);
        self.events.push(ReviewEvent::Merged { duplicate, into });
        Ok(())
    }
}
