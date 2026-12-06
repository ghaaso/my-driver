//! Owner unit: md-c-records
//! Record-type tag ranges, one block of 100 per crate. Only this file allocates ranges; a crate
//! never edits another crate's block, and a new crate takes the next free block at the end.

/// The crate that owns a block of record-type tags.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TagOwner {
    Records,
    Identity,
    Integrity,
    Attendance,
    Location,
    Fuel,
    Face,
    Flags,
    Ledger,
    Rewards,
    Notify,
    Sync,
    Sensing,
    Workflow,
    Consent,
    Traffic,
    Maps,
}

/// Tags in each owner's block.
pub const BLOCK: u16 = 100;

impl TagOwner {
    pub const ALL: [TagOwner; 17] = [
        TagOwner::Records,
        TagOwner::Identity,
        TagOwner::Integrity,
        TagOwner::Attendance,
        TagOwner::Location,
        TagOwner::Fuel,
        TagOwner::Face,
        TagOwner::Flags,
        TagOwner::Ledger,
        TagOwner::Rewards,
        TagOwner::Notify,
        TagOwner::Sync,
        TagOwner::Sensing,
        TagOwner::Workflow,
        TagOwner::Consent,
        TagOwner::Traffic,
        TagOwner::Maps,
    ];

    /// First tag of the block (the index in `ALL` times `BLOCK`).
    pub const fn first(self) -> u16 {
        (self as u16) * BLOCK
    }

    /// The owner of `tag`, or `None` for an unallocated tag.
    pub fn owner_of(tag: u16) -> Option<TagOwner> {
        Self::ALL.get(usize::from(tag / BLOCK)).copied()
    }
}

/// A record-type tag, valid by construction: inside its owner's block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tag(u16);

impl Tag {
    /// Tag number `offset` inside `owner`'s block; out of the block is a compile error in a `const`.
    pub const fn new(owner: TagOwner, offset: u16) -> Tag {
        assert!(offset < BLOCK, "tag offset outside the owner's block");
        Tag(owner.first() + offset)
    }

    pub const fn get(self) -> u16 {
        self.0
    }

    /// Accepts a wire value only if some owner's block holds it.
    pub fn from_wire(value: u16) -> Option<Tag> {
        TagOwner::owner_of(value).map(|_| Tag(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_disjoint_and_in_order() {
        for (i, owner) in TagOwner::ALL.iter().enumerate() {
            assert_eq!(*owner as usize, i);
            assert_eq!(TagOwner::owner_of(owner.first()), Some(*owner));
            assert_eq!(TagOwner::owner_of(owner.first() + BLOCK - 1), Some(*owner));
        }
        assert_eq!(TagOwner::owner_of(17 * BLOCK), None);
        assert_eq!(Tag::from_wire(17 * BLOCK), None);
        assert_eq!(Tag::new(TagOwner::Fuel, 7).get(), 507);
    }
}
