//! Owner unit: md-x-record-kinds-2
//! Record kinds of md-rewards (`TagOwner::Rewards`, offsets 0-3, version 1). `RewardEntry` follows DEFINITION.md:480
//! (RWD-06: one pending entry per earned reward, payable after week close plus the flag-review window); `BudgetPublished`
//! follows :481 (RWD-07: budget, per-period cap and rules stored before the period starts); `GoalProposed` and
//! `GoalAccepted` follow `GoalProposal` and `AcceptedGoal` (goals.rs, RWD-22; metric 0 weekly score, 1 clean days).

use md_records::cbor::{CborError, Reader, Writer};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_list, get_opt, put_list, put_opt};
use md_types::ids::EventId;
use md_types::money::Money;
use md_types::time::Timestamp;

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

fn at(r: &mut Reader<'_>) -> Result<Timestamp, CborError> {
    r.i64().map(Timestamp::from_unix_millis)
}

/// A pending reward: the goal it came from (when it came from one), the amount, and when it becomes payable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RewardEntry {
    pub id: EventId,
    pub goal: Option<u64>,
    pub amount: Money,
    pub earned_at: Timestamp,
    pub payable_after: Timestamp,
}

record_kind!(RewardEntry, owner: TagOwner::Rewards, offset: 0, version: 1, requires_place: false,
    encode: |c: &RewardEntry, w: &mut Writer| {
        w.array(5)?.u128(c.id.as_u128())?;
        put_opt(w, c.goal.as_ref(), |w, g| w.u64(*g).map(drop))?;
        w.i64(c.amount.minor())?.i64(c.earned_at.unix_millis())?.i64(c.payable_after.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(5)?;
        let id = EventId::from_u128(r.u128()?);
        let goal = get_opt(r, |r| r.u64())?;
        let amount = Money::from_minor(r.i64()?);
        let (earned_at, payable_after) = (at(r)?, at(r)?);
        if payable_after < earned_at {
            return Err(BAD("payable before it was earned"));
        }
        Ok(RewardEntry { id, goal, amount, earned_at, payable_after })
    });

/// The period's cap and its rules (rule id, metric code, threshold, reward), published before `period_start`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BudgetPublished {
    pub id: EventId,
    pub period_start: Timestamp,
    pub period_end: Timestamp,
    /// The period's whole budget (added by md-x-core-pay: `RewardBudget::fund` needs it, RWD-08).
    pub budget: Money,
    pub cap: Money,
    pub rules: Vec<(u64, u8, u32, Money)>,
    pub published_at: Timestamp,
}

record_kind!(BudgetPublished, owner: TagOwner::Rewards, offset: 1, version: 1, requires_place: false,
    encode: |c: &BudgetPublished, w: &mut Writer| {
        w.array(7)?.u128(c.id.as_u128())?.i64(c.period_start.unix_millis())?.i64(c.period_end.unix_millis())?;
        w.i64(c.budget.minor())?.i64(c.cap.minor())?;
        put_list(w, &c.rules, |w, (id, metric, threshold, reward)| {
            w.array(4)?.u64(*id)?.u64(u64::from(*metric))?.u64(u64::from(*threshold))?.i64(reward.minor()).map(drop)
        })?;
        w.i64(c.published_at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(7)?;
        let id = EventId::from_u128(r.u128()?);
        let (period_start, period_end) = (at(r)?, at(r)?);
        let (budget, cap) = (Money::from_minor(r.i64()?), Money::from_minor(r.i64()?));
        let rules = get_list(r, |r| {
            r.array(4)?;
            let (id, metric, threshold) = (r.u64()?, r.u64()?, r.u32()?);
            if metric > 1 {
                return Err(BAD("unknown metric"));
            }
            Ok((id, metric as u8, threshold, Money::from_minor(r.i64()?)))
        })?;
        let published_at = at(r)?;
        if period_end <= period_start || published_at > period_start {
            return Err(BAD("a budget is published before its period starts"));
        }
        Ok(BudgetPublished { id, period_start, period_end, budget, cap, rules, published_at })
    });

/// The employer's proposal; a goal exists only once it is accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoalProposed {
    pub goal: u64,
    pub metric: u8,
    pub target: u32,
    pub at: Timestamp,
}

record_kind!(GoalProposed, owner: TagOwner::Rewards, offset: 2, version: 1, requires_place: false,
    encode: |c: &GoalProposed, w: &mut Writer| {
        w.array(4)?.u64(c.goal)?.u64(u64::from(c.metric))?.u64(u64::from(c.target))?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(4)?;
        let (goal, metric, target) = (r.u64()?, r.u64()?, r.u32()?);
        if metric > 1 || target == 0 {
            return Err(BAD("a goal needs a known metric and a non-zero target"));
        }
        Ok(GoalProposed { goal, metric: metric as u8, target, at: at(r)? })
    });

/// The driver's acceptance of goal `goal`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoalAccepted {
    pub goal: u64,
    pub at: Timestamp,
}

record_kind!(GoalAccepted, owner: TagOwner::Rewards, offset: 3, version: 1, requires_place: false,
    encode: |c: &GoalAccepted, w: &mut Writer| {
        w.array(2)?.u64(c.goal)?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(2)?;
        Ok(GoalAccepted { goal: r.u64()?, at: at(r)? })
    });
