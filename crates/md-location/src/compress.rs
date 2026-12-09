//! Owner unit: md-location
//! Module `compress`: lossless compact encoding of a trail (delta-encoded integer coordinates, zigzag varints). MOV-036 storage form.

use crate::clean::{Fix, Gnss, Provider};
use md_types::geometry::{GeoError, LatLon, Latitude, Longitude, Metres};
use md_types::time::Timestamp;

const VERSION: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CompressError {
    #[error("the encoded trail ends early")]
    Truncated,
    #[error("unknown encoding version {0}")]
    BadVersion(u8),
    #[error("a number in the encoded trail is out of range")]
    OutOfRange,
    #[error("a coordinate in the encoded trail is invalid: {0}")]
    BadCoordinate(#[from] GeoError),
}

fn zig(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}

fn unzig(v: u64) -> i64 {
    ((v >> 1) as i64) ^ -((v & 1) as i64)
}

fn put(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8 & 0x7f) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8, CompressError> {
        let (&b, rest) = self.0.split_first().ok_or(CompressError::Truncated)?;
        self.0 = rest;
        Ok(b)
    }

    fn var(&mut self) -> Result<u64, CompressError> {
        let mut v = 0u64;
        for shift in (0..70).step_by(7) {
            let b = self.byte()?;
            if shift == 63 && b > 1 {
                return Err(CompressError::OutOfRange);
            }
            v |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(CompressError::OutOfRange)
    }

    fn signed(&mut self) -> Result<i64, CompressError> {
        self.var().map(unzig)
    }

    fn narrow<T: TryFrom<u64>>(&mut self) -> Result<T, CompressError> {
        T::try_from(self.var()?).map_err(|_| CompressError::OutOfRange)
    }

    fn narrow_signed<T: TryFrom<i64>>(&mut self) -> Result<T, CompressError> {
        T::try_from(self.signed()?).map_err(|_| CompressError::OutOfRange)
    }
}

const PROVIDERS: [Provider; 4] = [Provider::Fused, Provider::Gps, Provider::Network, Provider::Other];

fn provider_code(p: Provider) -> u8 {
    PROVIDERS.iter().position(|&q| q == p).map_or(3, |i| i as u8)
}

/// Encodes fixes in the given order.
pub fn encode(fixes: &[Fix]) -> Vec<u8> {
    let mut out = vec![VERSION];
    put(&mut out, fixes.len() as u64);
    let (mut el, mut cap, mut lat, mut lon) = (0u64, 0i64, 0i64, 0i64);
    for f in fixes {
        let flags = u8::from(f.is_mock)
            | u8::from(f.speed_cm_s.is_some()) << 1
            | u8::from(f.speed_accuracy_cm_s.is_some()) << 2
            | u8::from(f.gnss.is_some()) << 3
            | u8::from(f.integrity_level.is_some()) << 4
            | provider_code(f.provider) << 5;
        out.push(flags);
        put(&mut out, zig(f.elapsed_ms.wrapping_sub(el) as i64));
        put(&mut out, zig(f.captured_at.unix_millis().wrapping_sub(cap)));
        put(&mut out, zig(f.received_at.unix_millis().wrapping_sub(f.captured_at.unix_millis())));
        put(&mut out, zig(i64::from(f.position.lat().e7()) - lat));
        put(&mut out, zig(i64::from(f.position.lon().e7()) - lon));
        put(&mut out, u64::from(f.accuracy.get()));
        put(&mut out, u64::from(f.age_ms));
        put(&mut out, u64::from(f.clock_discontinuities));
        for v in [f.speed_cm_s, f.speed_accuracy_cm_s].into_iter().flatten() {
            put(&mut out, u64::from(v));
        }
        if let Some(g) = f.gnss {
            out.extend([g.satellites, g.constellations]);
            put(&mut out, u64::from(g.cn0_spread_dbhz_x10));
            put(&mut out, zig(i64::from(g.agc_db_x10)));
            put(&mut out, u64::from(g.multipath_permille));
        }
        if let Some(level) = f.integrity_level {
            out.push(level);
        }
        (el, cap) = (f.elapsed_ms, f.captured_at.unix_millis());
        (lat, lon) = (i64::from(f.position.lat().e7()), i64::from(f.position.lon().e7()));
    }
    out
}

/// Decodes what `encode` wrote. Never panics on bad input.
pub fn decode(bytes: &[u8]) -> Result<Vec<Fix>, CompressError> {
    let mut r = Reader(bytes);
    match r.byte()? {
        VERSION => {}
        v => return Err(CompressError::BadVersion(v)),
    }
    let count: usize = r.narrow()?;
    // Every fix takes at least 9 bytes, so a bogus count cannot reserve more than the input allows.
    let mut out = Vec::with_capacity(count.min(bytes.len() / 9));
    let (mut el, mut cap, mut lat, mut lon) = (0u64, 0i64, 0i64, 0i64);
    for _ in 0..count {
        let flags = r.byte()?;
        el = el.wrapping_add(r.signed()? as u64);
        cap = cap.wrapping_add(r.signed()?);
        let rec = cap.wrapping_add(r.signed()?);
        lat += r.signed()?;
        lon += r.signed()?;
        let position = LatLon::new(
            Latitude::from_e7(i32::try_from(lat).map_err(|_| CompressError::OutOfRange)?)?,
            Longitude::from_e7(i32::try_from(lon).map_err(|_| CompressError::OutOfRange)?)?,
        );
        let accuracy = Metres::new(r.narrow()?);
        let age_ms = r.narrow()?;
        let clock_discontinuities = r.narrow()?;
        let speed_cm_s = if flags & 2 != 0 { Some(r.narrow()?) } else { None };
        let speed_accuracy_cm_s = if flags & 4 != 0 { Some(r.narrow()?) } else { None };
        let gnss = if flags & 8 != 0 {
            Some(Gnss {
                satellites: r.byte()?,
                constellations: r.byte()?,
                cn0_spread_dbhz_x10: r.narrow()?,
                agc_db_x10: r.narrow_signed()?,
                multipath_permille: r.narrow()?,
            })
        } else {
            None
        };
        let integrity_level = if flags & 16 != 0 { Some(r.byte()?) } else { None };
        out.push(Fix {
            captured_at: Timestamp::from_unix_millis(cap),
            received_at: Timestamp::from_unix_millis(rec),
            elapsed_ms: el,
            position,
            accuracy,
            provider: PROVIDERS[usize::from(flags >> 5 & 3)],
            speed_cm_s,
            speed_accuracy_cm_s,
            is_mock: flags & 1 != 0,
            age_ms,
            clock_discontinuities,
            gnss,
            integrity_level,
        });
    }
    Ok(out)
}
