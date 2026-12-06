//! Owner unit: md-c-ports
//! Module `testkit` of md-ledger (feature `testkit`, additive): in-memory fake of `PaymentRail` with its contract function.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use md_types::ids::EventId;
use md_types::money::Money;

use crate::ports::*;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Remembers each payment by reference, so a repeat pays once.
#[derive(Debug, Default)]
pub struct FakePaymentRail(Mutex<BTreeMap<u128, (String, Money)>>);

impl FakePaymentRail {
    pub fn payments(&self) -> usize {
        lock(&self.0).len()
    }
}

impl PaymentRail for FakePaymentRail {
    fn pay(&self, payee: &str, amount: Money, reference: EventId) -> Result<PaymentReceipt, PaymentRailError> {
        if payee.is_empty() {
            return Err(PaymentRailError::Refused("empty payee".into()));
        }
        lock(&self.0).entry(reference.as_u128()).or_insert_with(|| (payee.to_owned(), amount));
        Ok(PaymentReceipt { reference })
    }
}

pub fn contract_payment_rail<P: PaymentRail>(rail: &P, payments: impl Fn() -> usize, amount: Money) {
    let r = EventId::from_u128(1);
    assert!(matches!(rail.pay("", amount, r), Err(PaymentRailError::Refused(_))));
    assert_eq!(rail.pay("driver", amount, r), Ok(PaymentReceipt { reference: r }));
    assert_eq!(rail.pay("driver", amount, r), Ok(PaymentReceipt { reference: r }));
    assert_eq!(payments(), 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_passes_its_contract() {
        let rail = FakePaymentRail::default();
        contract_payment_rail(&rail, || rail.payments(), Money::from_minor(500));
    }
}
