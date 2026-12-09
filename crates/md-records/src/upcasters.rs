//! Owner unit: md-records-log
//! Reading old payload versions: a registry of upcasters lifts a stored payload to the current
//! version in memory. The stored record, its hash and the chain are never touched (no in-place migration, G-21).

use crate::cbor::{CborError, Reader};
use crate::envelope::Envelope;
use crate::kind::RecordKind;
use crate::upcast::{UpcastError, Upcaster, upcast_to};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReadError {
    #[error(transparent)]
    Upcast(#[from] UpcastError),
    #[error(transparent)]
    Cbor(#[from] CborError),
    #[error("record tag {found} where kind tag {expected} was required")]
    WrongKind { expected: u16, found: u16 },
}

#[derive(Default)]
pub struct UpcasterSet(Vec<Box<dyn Upcaster>>);

impl UpcasterSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, upcaster: Box<dyn Upcaster>) {
        self.0.push(upcaster);
    }

    /// The payload of `record` lifted to `current`; `record` is not changed.
    pub fn lift(&self, record: &Envelope, current: u16) -> Result<Vec<u8>, UpcastError> {
        let refs: Vec<&dyn Upcaster> = self.0.iter().map(|u| &**u).collect();
        upcast_to(
            &refs,
            record.tag,
            record.schema_version,
            current,
            record.payload.clone(),
        )
    }

    /// Reads `record` as the current version of kind `K`.
    pub fn read_as<K: RecordKind>(&self, record: &Envelope) -> Result<K, ReadError> {
        if record.tag != K::TAG {
            return Err(ReadError::WrongKind {
                expected: K::TAG.get(),
                found: record.tag.get(),
            });
        }
        let payload = self.lift(record, K::SCHEMA_VERSION)?;
        let mut r = Reader::new(&payload);
        let kind = K::decode(&mut r)?;
        r.finish()?;
        Ok(kind)
    }
}
