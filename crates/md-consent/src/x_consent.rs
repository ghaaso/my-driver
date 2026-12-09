//! Owner unit: md-x-core-consent
//! The wire side of md-consent: conversions between the domain structs (`ConsentLog`, `ContractRecord`,
//! `MonitoringWithdrawal`, `BreachRecord`) and the flat record kinds of md-x-record-kinds-2, one each way (a round trip
//! is tested), the breach-notice record kind (`TagOwner::Consent` offset 3, append-only), and the flattening of stored
//! envelopes into export rows. No second wire form: the record kinds are the only encoding.

use md_records::cbor::{Reader, Writer};
use md_records::envelope::Envelope;
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_opt, put_opt};
use md_types::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::exports::ExportRecord;
use crate::log::{ConsentError, ConsentLog, Decision};
use crate::monitoring::{CLAUSE_TEXT, CLAUSE_VERSION, ContractRecord, MonitoringWithdrawal, WithdrawalFlag};
use crate::notices::Purpose;
use crate::retention::BreachRecord;
use crate::x_record_kinds::{ConsentEntryRecord, ConsentWithdrawal, MonitoringContractSigned};

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConvError {
    #[error("unknown purpose code {0}")]
    Purpose(u8),
    #[error("unknown decision code {0}")]
    Decision(u8),
    #[error("the consent chain does not hold at entry {0}")]
    Chain(usize),
    #[error("the consent log refused an entry: {0}")]
    Consent(ConsentError),
    #[error("the contract text hash is not the clause of its version")]
    ClauseHash,
    #[error("the breach deadline is not detection plus 72 hours")]
    Breach,
}

/// SHA-256 of a text (a terms or contract text a record names by hash).
pub fn text_hash(text: &str) -> [u8; 32] {
    Sha256::digest(text.as_bytes()).into()
}

pub fn purpose_code(p: Purpose) -> u8 {
    p as u8
}

pub fn purpose_of(code: u8) -> Result<Purpose, ConvError> {
    Purpose::ALL.get(usize::from(code)).copied().ok_or(ConvError::Purpose(code))
}

/// The record of the log's newest entry (its `prev` is the entry before it, or zeros).
pub fn entry_record(log: &ConsentLog) -> Option<ConsentEntryRecord> {
    let entries = log.entries();
    let e = entries.last()?;
    let prev = entries.len().checked_sub(2).map_or([0; 32], |i| entries[i].hash());
    Some(ConsentEntryRecord {
        purpose: purpose_code(e.purpose()),
        decision: u8::from(e.decision() == Decision::Withdrawn),
        at: e.at(),
        event_no: e.event_no(),
        prev,
        hash: e.hash(),
    })
}

/// Replays entry records into a log; every `prev` and `hash` must be what the log computes, or nothing is returned.
pub fn log_from_records(records: &[ConsentEntryRecord]) -> Result<ConsentLog, ConvError> {
    let mut log = ConsentLog::new();
    for (i, r) in records.iter().enumerate() {
        let decision = match r.decision {
            0 => Decision::Given,
            1 => Decision::Withdrawn,
            d => return Err(ConvError::Decision(d)),
        };
        let prev = log.head();
        let hash = log.append(purpose_of(r.purpose)?, decision, r.at, r.event_no).map_err(ConvError::Consent)?.hash();
        if r.prev != prev || r.hash != hash {
            return Err(ConvError::Chain(i));
        }
    }
    Ok(log)
}

/// The signed-contract record of the current clause.
pub fn contract_signed(at: Timestamp) -> MonitoringContractSigned {
    MonitoringContractSigned { version: CLAUSE_VERSION, text_hash: text_hash(CLAUSE_TEXT), at }
}

/// The domain contract of a record; a current-version record must name the current clause text.
pub fn contract_of(r: &MonitoringContractSigned) -> Result<ContractRecord, ConvError> {
    if r.version == CLAUSE_VERSION && r.text_hash != text_hash(CLAUSE_TEXT) {
        return Err(ConvError::ClauseHash);
    }
    Ok(ContractRecord { clause_version: r.version, accepted_at: r.at })
}

/// A monitoring withdrawal as a record: with a duty running capture goes on until the duty ends (no effective time yet).
pub fn withdrawal_record(w: &MonitoringWithdrawal) -> ConsentWithdrawal {
    ConsentWithdrawal { purpose: purpose_code(w.flag.purpose), at: w.flag.at, effective_at: (!w.capture_until_duty_end).then_some(w.flag.at) }
}

pub fn withdrawal_of(r: &ConsentWithdrawal) -> Result<MonitoringWithdrawal, ConvError> {
    Ok(MonitoringWithdrawal { flag: WithdrawalFlag { purpose: purpose_of(r.purpose)?, at: r.at }, capture_until_duty_end: r.effective_at.is_none() })
}

/// The breach record as stored in a household log: detection, the deadline, and when the notices went out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreachNoticeRecord {
    pub detected_at: Timestamp,
    pub notify_by: Timestamp,
    pub notified_at: Option<Timestamp>,
}

record_kind!(BreachNoticeRecord, owner: TagOwner::Consent, offset: 3, version: 1, requires_place: false,
    encode: |b: &BreachNoticeRecord, w: &mut Writer| {
        w.array(3)?.i64(b.detected_at.unix_millis())?.i64(b.notify_by.unix_millis())?;
        put_opt(w, b.notified_at.as_ref(), |w, t| w.i64(t.unix_millis()).map(drop))
    },
    decode: |r: &mut Reader<'_>| {
        r.array(3)?;
        let detected_at = Timestamp::from_unix_millis(r.i64()?);
        let notify_by = Timestamp::from_unix_millis(r.i64()?);
        let notified_at = get_opt(r, |r| r.i64().map(Timestamp::from_unix_millis))?;
        Ok(BreachNoticeRecord { detected_at, notify_by, notified_at })
    });

pub fn breach_record(b: &BreachRecord) -> BreachNoticeRecord {
    BreachNoticeRecord { detected_at: b.detected_at, notify_by: b.notify_by, notified_at: b.notified_at }
}

/// The domain breach of a record; a deadline that is not detection plus 72 hours is refused.
pub fn breach_of(r: &BreachNoticeRecord) -> Result<BreachRecord, ConvError> {
    let open = BreachRecord::open(r.detected_at).map_err(|_| ConvError::Breach)?;
    if open.notify_by != r.notify_by {
        return Err(ConvError::Breach);
    }
    Ok(BreachRecord { notified_at: r.notified_at, ..open })
}

fn export_kind(tag: md_records::tags::Tag) -> String {
    match tag {
        t if t == <ConsentEntryRecord as md_records::kind::RecordKind>::TAG => "consent-entry".to_owned(),
        t if t == <MonitoringContractSigned as md_records::kind::RecordKind>::TAG => "monitoring-contract".to_owned(),
        t if t == <ConsentWithdrawal as md_records::kind::RecordKind>::TAG => "consent-withdrawal".to_owned(),
        t if t == <BreachNoticeRecord as md_records::kind::RecordKind>::TAG => "breach-notice".to_owned(),
        t => format!("record-{}", t.get()),
    }
}

/// One export row of a stored envelope: its kind, time, who wrote it and where in that device's chain.
pub fn export_record(env: &Envelope) -> ExportRecord {
    ExportRecord {
        household: env.household,
        kind: export_kind(env.tag),
        at: env.times.wall,
        fields: vec![
            ("device".to_owned(), format!("{:032x}", env.id.device().as_u128())),
            ("seq".to_owned(), env.id.seq().get().to_string()),
            ("bytes".to_owned(), env.payload.len().to_string()),
        ],
    }
}
