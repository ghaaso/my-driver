//! Owner unit: md-c-records
//! The sealed `RecordKind` trait. A kind is declared only through `record_kind!`, which takes its
//! tag from its crate's block (`tags`), so no crate can mint a tag outside its own range.

use crate::cbor::{CborError, Reader, Writer};
use crate::tags::Tag;

#[doc(hidden)]
pub mod sealed {
    /// Implemented only by `record_kind!`.
    pub trait Sealed {}
}

/// One kind of record payload: its tag, schema version and canonical CBOR form.
pub trait RecordKind: sealed::Sealed + Sized {
    const TAG: Tag;
    /// Written into the envelope; an older value is read through an upcaster.
    const SCHEMA_VERSION: u16;
    /// WF-03: a kind that needs a place cannot be stored without a location fix.
    const REQUIRES_PLACE: bool;

    fn encode(&self, w: &mut Writer) -> Result<(), CborError>;
    fn decode(r: &mut Reader<'_>) -> Result<Self, CborError>;
}

/// Declares `impl RecordKind for $ty`: the tag comes from `owner`'s block at `offset`, and `encode` and
/// `decode` are closures `|&Self, &mut Writer| -> Result<(), CborError>` and `|&mut Reader| -> Result<Self, CborError>`.
#[macro_export]
macro_rules! record_kind {
    ($ty:ty, owner: $owner:expr, offset: $offset:expr, version: $version:expr, requires_place: $place:expr,
     encode: $enc:expr, decode: $dec:expr $(,)?) => {
        impl $crate::kind::sealed::Sealed for $ty {}
        impl $crate::kind::RecordKind for $ty {
            const TAG: $crate::tags::Tag = $crate::tags::Tag::new($owner, $offset);
            const SCHEMA_VERSION: u16 = $version;
            const REQUIRES_PLACE: bool = $place;

            fn encode(&self, w: &mut $crate::cbor::Writer) -> Result<(), $crate::cbor::CborError> {
                ($enc)(self, w)
            }

            fn decode(r: &mut $crate::cbor::Reader<'_>) -> Result<Self, $crate::cbor::CborError> {
                ($dec)(r)
            }
        }
    };
}
