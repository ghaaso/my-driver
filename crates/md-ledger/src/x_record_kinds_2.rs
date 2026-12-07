//! Owner unit: md-x-record-kinds-2
//! Record kinds of md-ledger (`TagOwner::Ledger`, offsets 1-3, version 1; offset 0 is `FinalPayRecord`). Fields follow
//! DEFINITION.md:449 (PAY-026: version, payload, prev hash, gapless sequence) and `Account`/`Side`/`Amount` in book.rs
//! (PAY-006: replicas merge by union of ids); :467 and :159 (PAY-044, D-42: "Confirmed" or "Not confirmed", no free
//! text); :461 (PAY-038: one pure pay-run function, so a differing figure is a mismatch event).

use md_records::cbor::{CborError, Reader, Writer};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_list, put_list};
use md_types::ids::EventId;
use md_types::money::Money;
use md_types::time::Timestamp;

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

fn at(r: &mut Reader<'_>) -> Result<Timestamp, CborError> {
    r.i64().map(Timestamp::from_unix_millis)
}

/// One pay-book transaction: entries of (account code, side 0 debit / 1 credit, amount above zero). Codes 0-5 are the
/// household accounts in `Account` order; 6-11 (appended by md-x-core-pay) are OpeningEquity and the household driver's five
/// per-driver accounts (WagesPayable, AdvancesReceivable, LoansReceivable, ExpenseFloat, UnallocatedCredit).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayBookTransaction {
    pub id: EventId,
    pub sequence: u64,
    pub chain_version: u8,
    pub prev: [u8; 32],
    pub entries: Vec<(u8, u8, Money)>,
    pub at: Timestamp,
}

record_kind!(PayBookTransaction, owner: TagOwner::Ledger, offset: 1, version: 1, requires_place: false,
    encode: |c: &PayBookTransaction, w: &mut Writer| {
        w.array(6)?.u128(c.id.as_u128())?.u64(c.sequence)?.u64(u64::from(c.chain_version))?.bytes(&c.prev)?;
        put_list(w, &c.entries, |w, (a, s, m)| {
            w.array(3)?.u64(u64::from(*a))?.u64(u64::from(*s))?.i64(m.minor()).map(drop)
        })?;
        w.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(6)?;
        let id = EventId::from_u128(r.u128()?);
        let sequence = r.u64()?;
        let chain_version = u8::try_from(r.u64()?).map_err(|_| CborError::Range("chain version"))?;
        let prev = r.hash()?;
        let entries = get_list(r, |r| {
            r.array(3)?;
            let (a, s, m) = (r.u64()?, r.u64()?, r.i64()?);
            if a > 11 || s > 1 || m <= 0 {
                return Err(BAD("a pay-book entry has a known account and side and an amount above zero"));
            }
            Ok((a as u8, s as u8, Money::from_minor(m)))
        })?;
        if entries.len() < 2 {
            return Err(BAD("a transaction needs at least two entries"));
        }
        Ok(PayBookTransaction { id, sequence, chain_version, prev, entries, at: at(r)? })
    });

/// The driver's answer to a period statement; no text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatementAnswer {
    pub period_start: Timestamp,
    pub period_end: Timestamp,
    pub statement: [u8; 32],
    pub confirmed: bool,
    pub at: Timestamp,
}

record_kind!(StatementAnswer, owner: TagOwner::Ledger, offset: 2, version: 1, requires_place: false,
    encode: |c: &StatementAnswer, w: &mut Writer| {
        w.array(5)?.i64(c.period_start.unix_millis())?.i64(c.period_end.unix_millis())?.bytes(&c.statement)?;
        w.bool(c.confirmed)?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(5)?;
        Ok(StatementAnswer { period_start: at(r)?, period_end: at(r)?, statement: r.hash()?, confirmed: r.bool()?, at: at(r)? })
    });

/// A pay run whose recomputed payable differs from the signed one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MismatchEvent {
    pub run: EventId,
    pub signed: Money,
    pub recomputed: Money,
    pub at: Timestamp,
}

record_kind!(MismatchEvent, owner: TagOwner::Ledger, offset: 3, version: 1, requires_place: false,
    encode: |c: &MismatchEvent, w: &mut Writer| {
        w.array(4)?.u128(c.run.as_u128())?.i64(c.signed.minor())?.i64(c.recomputed.minor())?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(4)?;
        let run = EventId::from_u128(r.u128()?);
        let (signed, recomputed) = (Money::from_minor(r.i64()?), Money::from_minor(r.i64()?));
        if signed == recomputed {
            return Err(BAD("a mismatch needs two different figures"));
        }
        Ok(MismatchEvent { run, signed, recomputed, at: at(r)? })
    });
