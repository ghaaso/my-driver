//! Owner unit: md-x-record-kinds-2
//! Record kinds of md-fuel (`TagOwner::Fuel`, offsets 0-1, version 1). `FuelEventRecord` follows the public draft of
//! `FuelEvent` (events.rs, FUEL-016: the hash-chained fuel log replicated to the employer); `FuelEvidenceBundle` follows
//! FUEL-012 (FUEL-MILEAGE.md:296: readings, photos and hashes, trace summary, baseline/band/stratum, arithmetic, rule text
//! in English and Urdu).

use md_records::cbor::{CborError, Reader, Writer};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_list, get_opt, put_list, put_opt};
use md_types::geometry::{Latitude, Longitude};
use md_types::ids::EventId;
use md_types::money::Money;
use md_types::time::Timestamp;

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

/// One fill as the driver's phone recorded it. `fuel_type` is `FuelType::code` (1 to 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FuelEventRecord {
    pub id: EventId,
    pub vehicle: u128,
    pub driver: u128,
    pub millilitres: u32,
    pub amount: Money,
    pub fuel_type: u8,
    pub full: bool,
    pub odometer_km: u32,
    pub odometer_photo: [u8; 32],
    pub pump_photo: [u8; 32],
    pub receipt_photo: Option<[u8; 32]>,
    pub at: Timestamp,
    pub lat_e7: i32,
    pub lon_e7: i32,
    pub accuracy_m: u32,
    pub mock_location: bool,
}

record_kind!(FuelEventRecord, owner: TagOwner::Fuel, offset: 0, version: 1, requires_place: false,
    encode: |c: &FuelEventRecord, w: &mut Writer| {
        w.array(16)?.u128(c.id.as_u128())?.u128(c.vehicle)?.u128(c.driver)?.u64(u64::from(c.millilitres))?;
        w.i64(c.amount.minor())?.u64(u64::from(c.fuel_type))?.bool(c.full)?.u64(u64::from(c.odometer_km))?;
        w.bytes(&c.odometer_photo)?.bytes(&c.pump_photo)?;
        put_opt(w, c.receipt_photo.as_ref(), |w, h| w.bytes(h).map(drop))?;
        w.i64(c.at.unix_millis())?.i64(i64::from(c.lat_e7))?.i64(i64::from(c.lon_e7))?;
        w.u64(u64::from(c.accuracy_m))?.bool(c.mock_location)?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(16)?;
        let id = EventId::from_u128(r.u128()?);
        let (vehicle, driver, millilitres) = (r.u128()?, r.u128()?, r.u32()?);
        let amount = Money::from_minor(r.i64()?);
        let fuel_type = r.u64()?;
        if !(1..=4).contains(&fuel_type) {
            return Err(BAD("unknown fuel type"));
        }
        let (full, odometer_km) = (r.bool()?, r.u32()?);
        let (odometer_photo, pump_photo) = (r.hash()?, r.hash()?);
        let receipt_photo = get_opt(r, |r| r.hash())?;
        let at = Timestamp::from_unix_millis(r.i64()?);
        let lat_e7 = i32::try_from(r.i64()?).map_err(|_| CborError::Range("latitude"))?;
        let lon_e7 = i32::try_from(r.i64()?).map_err(|_| CborError::Range("longitude"))?;
        Latitude::from_e7(lat_e7).map_err(|_| BAD("latitude outside the globe"))?;
        Longitude::from_e7(lon_e7).map_err(|_| BAD("longitude outside the globe"))?;
        Ok(FuelEventRecord {
            id, vehicle, driver, millilitres, amount, fuel_type: fuel_type as u8, full, odometer_km,
            odometer_photo, pump_photo, receipt_photo, at, lat_e7, lon_e7,
            accuracy_m: r.u32()?, mock_location: r.bool()?,
        })
    });

/// The immutable bundle of one flag. Baseline and band in millilitres per 100 km.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FuelEvidenceBundle {
    pub event: EventId,
    pub raised_at: Timestamp,
    pub photos: Vec<[u8; 32]>,
    pub trace_summary: [u8; 32],
    pub baseline: i64,
    pub band_low: i64,
    pub band_high: i64,
    pub stratum: String,
    pub arithmetic: String,
    pub rule_en: String,
    pub rule_ur: String,
}

record_kind!(FuelEvidenceBundle, owner: TagOwner::Fuel, offset: 1, version: 1, requires_place: false,
    encode: |c: &FuelEvidenceBundle, w: &mut Writer| {
        w.array(11)?.u128(c.event.as_u128())?.i64(c.raised_at.unix_millis())?;
        put_list(w, &c.photos, |w, h| w.bytes(h).map(drop))?;
        w.bytes(&c.trace_summary)?.i64(c.baseline)?.i64(c.band_low)?.i64(c.band_high)?;
        w.text(&c.stratum)?.text(&c.arithmetic)?.text(&c.rule_en)?.text(&c.rule_ur)?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(11)?;
        let event = EventId::from_u128(r.u128()?);
        let raised_at = Timestamp::from_unix_millis(r.i64()?);
        let photos = get_list(r, |r| r.hash())?;
        let trace_summary = r.hash()?;
        let (baseline, band_low, band_high) = (r.i64()?, r.i64()?, r.i64()?);
        if band_low > band_high {
            return Err(BAD("band is upside down"));
        }
        let mut text = || r.text().map(str::to_owned);
        Ok(FuelEvidenceBundle {
            event, raised_at, photos, trace_summary, baseline, band_low, band_high,
            stratum: text()?, arithmetic: text()?, rule_en: text()?, rule_ur: text()?,
        })
    });
