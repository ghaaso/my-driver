//! Owner unit: md-x-record-kinds
//! Shared helpers for the domain record kinds that owner crates declare (md-attendance, md-face, md-flags, md-ledger):
//! lists and optional items on top of the fixed-length `Reader::array`. A list is `[count, bytes]`, where the bytes
//! hold `count` items written one after another; the count is checked against the bytes before any item is read.

use crate::cbor::{CborError, Reader, Writer};

/// Writes `items` as `[count, bytes]`.
pub fn put_list<T>(
    w: &mut Writer,
    items: &[T],
    mut put: impl FnMut(&mut Writer, &T) -> Result<(), CborError>,
) -> Result<(), CborError> {
    let mut inner = Writer::new();
    for item in items {
        put(&mut inner, item)?;
    }
    w.array(2)?.u64(items.len() as u64)?.bytes(&inner.finish())?;
    Ok(())
}

/// Reads a list written by `put_list`; refuses a count larger than the bytes and bytes left over.
pub fn get_list<T>(
    r: &mut Reader<'_>,
    mut get: impl FnMut(&mut Reader<'_>) -> Result<T, CborError>,
) -> Result<Vec<T>, CborError> {
    r.array(2)?;
    let count = r.u64()?;
    let bytes = r.bytes()?;
    if count > bytes.len() as u64 {
        return Err(CborError::Range("list count"));
    }
    let mut inner = Reader::new(bytes);
    let mut out = Vec::new();
    for _ in 0..count {
        out.push(get(&mut inner)?);
    }
    inner.finish()?;
    Ok(out)
}

/// Writes `None` as an empty array and `Some` as a one-item array.
pub fn put_opt<T>(
    w: &mut Writer,
    item: Option<&T>,
    put: impl FnOnce(&mut Writer, &T) -> Result<(), CborError>,
) -> Result<(), CborError> {
    match item {
        None => w.array(0).map(drop),
        Some(v) => {
            w.array(1)?;
            put(w, v)
        }
    }
}

/// Reads what `put_opt` wrote.
pub fn get_opt<T>(
    r: &mut Reader<'_>,
    get: impl FnOnce(&mut Reader<'_>) -> Result<T, CborError>,
) -> Result<Option<T>, CborError> {
    if r.optional()? { get(r).map(Some) } else { Ok(None) }
}
