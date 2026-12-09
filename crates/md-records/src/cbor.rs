//! Owner unit: md-c-records
//! Canonical CBOR (RFC 8949 section 4.2) on `minicbor`'s encoder and decoder, no serde.
//! Canonical here means: shortest-form integers and definite lengths (both guaranteed by the
//! minicbor calls used), no floats, no maps. Records are positional arrays.
//! shortcut: no map support, positional arrays only; add sorted-key maps when a record kind needs them.

use core::convert::Infallible;

use minicbor::{Decoder, Encoder};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CborError {
    #[error("cbor encode failed: {0}")]
    Encode(String),
    #[error("cbor decode failed: {0}")]
    Decode(String),
    #[error("indefinite-length items are not canonical")]
    Indefinite,
    #[error("array length {found} where {expected} was required")]
    Length { expected: u64, found: u64 },
    #[error("{0} trailing bytes after the item")]
    Trailing(usize),
    #[error("value out of range for {0}")]
    Range(&'static str),
    #[error("{0}")]
    Invalid(&'static str),
}

impl From<minicbor::encode::Error<Infallible>> for CborError {
    fn from(e: minicbor::encode::Error<Infallible>) -> Self {
        CborError::Encode(e.to_string())
    }
}

impl From<minicbor::decode::Error> for CborError {
    fn from(e: minicbor::decode::Error) -> Self {
        CborError::Decode(e.to_string())
    }
}

/// Writes canonical CBOR into memory.
pub struct Writer {
    enc: Encoder<Vec<u8>>,
}

impl Default for Writer {
    fn default() -> Self {
        Self::new()
    }
}

impl Writer {
    pub fn new() -> Self {
        Self {
            enc: Encoder::new(Vec::new()),
        }
    }

    /// Starts a definite-length array of `len` items.
    pub fn array(&mut self, len: u64) -> Result<&mut Self, CborError> {
        self.enc.array(len)?;
        Ok(self)
    }

    pub fn u64(&mut self, x: u64) -> Result<&mut Self, CborError> {
        self.enc.u64(x)?;
        Ok(self)
    }

    pub fn i64(&mut self, x: i64) -> Result<&mut Self, CborError> {
        self.enc.i64(x)?;
        Ok(self)
    }

    pub fn bool(&mut self, x: bool) -> Result<&mut Self, CborError> {
        self.enc.bool(x)?;
        Ok(self)
    }

    pub fn bytes(&mut self, x: &[u8]) -> Result<&mut Self, CborError> {
        self.enc.bytes(x)?;
        Ok(self)
    }

    pub fn text(&mut self, x: &str) -> Result<&mut Self, CborError> {
        self.enc.str(x)?;
        Ok(self)
    }

    /// A 128-bit id as 16 big-endian bytes.
    pub fn u128(&mut self, x: u128) -> Result<&mut Self, CborError> {
        self.bytes(&x.to_be_bytes())
    }

    pub fn finish(self) -> Vec<u8> {
        self.enc.into_writer()
    }
}

/// Reads canonical CBOR; refuses indefinite lengths.
pub struct Reader<'b> {
    dec: Decoder<'b>,
    len: usize,
}

impl<'b> Reader<'b> {
    pub fn new(bytes: &'b [u8]) -> Self {
        Self {
            dec: Decoder::new(bytes),
            len: bytes.len(),
        }
    }

    /// Reads a definite array header and checks it holds exactly `expected` items.
    pub fn array(&mut self, expected: u64) -> Result<(), CborError> {
        match self.dec.array()? {
            None => Err(CborError::Indefinite),
            Some(found) if found == expected => Ok(()),
            Some(found) => Err(CborError::Length { expected, found }),
        }
    }

    /// Reads an array header of 0 or 1 items: `true` when one item follows.
    pub fn optional(&mut self) -> Result<bool, CborError> {
        match self.dec.array()? {
            None => Err(CborError::Indefinite),
            Some(0) => Ok(false),
            Some(1) => Ok(true),
            Some(found) => Err(CborError::Length { expected: 1, found }),
        }
    }

    pub fn u64(&mut self) -> Result<u64, CborError> {
        Ok(self.dec.u64()?)
    }

    pub fn u32(&mut self) -> Result<u32, CborError> {
        u32::try_from(self.dec.u64()?).map_err(|_| CborError::Range("u32"))
    }

    pub fn u16(&mut self) -> Result<u16, CborError> {
        u16::try_from(self.dec.u64()?).map_err(|_| CborError::Range("u16"))
    }

    pub fn i32(&mut self) -> Result<i32, CborError> {
        i32::try_from(self.dec.i64()?).map_err(|_| CborError::Range("i32"))
    }

    pub fn i64(&mut self) -> Result<i64, CborError> {
        Ok(self.dec.i64()?)
    }

    pub fn bool(&mut self) -> Result<bool, CborError> {
        Ok(self.dec.bool()?)
    }

    pub fn bytes(&mut self) -> Result<&'b [u8], CborError> {
        Ok(self.dec.bytes()?)
    }

    pub fn text(&mut self) -> Result<&'b str, CborError> {
        Ok(self.dec.str()?)
    }

    pub fn u128(&mut self) -> Result<u128, CborError> {
        let raw: [u8; 16] = self
            .bytes()?
            .try_into()
            .map_err(|_| CborError::Range("u128 bytes"))?;
        Ok(u128::from_be_bytes(raw))
    }

    pub fn hash(&mut self) -> Result<[u8; 32], CborError> {
        self.bytes()?
            .try_into()
            .map_err(|_| CborError::Range("32-byte hash"))
    }

    /// Succeeds only when every byte has been read.
    pub fn finish(self) -> Result<(), CborError> {
        match self.len - self.dec.position() {
            0 => Ok(()),
            rest => Err(CborError::Trailing(rest)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_shortest_form() {
        let mut w = Writer::new();
        w.array(3)
            .and_then(|w| w.u64(23))
            .and_then(|w| w.u64(24))
            .and_then(|w| w.text("اردو"))
            .unwrap();
        let bytes = w.finish();
        assert_eq!(&bytes[..4], &[0x83, 0x17, 0x18, 0x18]);
        let mut r = Reader::new(&bytes);
        r.array(3).unwrap();
        assert_eq!(
            (r.u64().unwrap(), r.u64().unwrap(), r.text().unwrap()),
            (23, 24, "اردو")
        );
        r.finish().unwrap();
    }

    #[test]
    fn indefinite_and_trailing_are_refused() {
        assert_eq!(
            Reader::new(&[0x9f, 0xff]).array(0),
            Err(CborError::Indefinite)
        );
        let mut r = Reader::new(&[0x80, 0x00]);
        r.array(0).unwrap();
        assert_eq!(r.finish(), Err(CborError::Trailing(1)));
    }
}
