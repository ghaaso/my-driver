//! Owner unit: md-fuel
//! The price check (FUEL-018): a stored official notified price list that the employer or an operator updates.
//! Pure data and arithmetic: the crate has no network dependency, so there is no price-API call to make.

use std::collections::BTreeMap;

use md_types::money::Money;
use md_types::time::Timestamp;

use crate::events::{FuelError, FuelEvent, Millilitres};
use crate::vehicles::FuelType;

/// Per fuel type, the notified price per litre and the moment each took effect.
#[derive(Clone, Debug, Default)]
pub struct PriceList(BTreeMap<FuelType, BTreeMap<Timestamp, Money>>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriceVerdict {
    /// The list has no price for this fuel type at that time.
    NoList,
    Within,
    Above {
        notified: Money,
    },
}

impl PriceList {
    /// Records a notified price per litre (paisa) from `effective_from`; a later update for the same moment replaces it.
    pub fn update(
        &mut self,
        fuel_type: FuelType,
        effective_from: Timestamp,
        per_litre: Money,
    ) -> Result<(), FuelError> {
        if per_litre.minor() <= 0 {
            return Err(FuelError::NonPositiveAmount);
        }
        self.0
            .entry(fuel_type)
            .or_default()
            .insert(effective_from, per_litre);
        Ok(())
    }

    /// The price in force at `at`: the latest entry that took effect at or before it.
    pub fn notified_price(&self, fuel_type: FuelType, at: Timestamp) -> Option<Money> {
        self.0
            .get(&fuel_type)?
            .range(..=at)
            .next_back()
            .map(|(_, price)| *price)
    }

    pub fn check(&self, event: &FuelEvent) -> PriceVerdict {
        match self.notified_price(event.fuel_type(), event.capture().at) {
            None => PriceVerdict::NoList,
            Some(notified) if above_notified(event.amount(), event.litres(), notified) => {
                PriceVerdict::Above { notified }
            }
            Some(_) => PriceVerdict::Within,
        }
    }
}

/// True when `amount` for `litres` is more per litre than `notified`; exact, by cross-multiplication.
pub fn above_notified(amount: Money, litres: Millilitres, notified: Money) -> bool {
    i128::from(amount.minor()) * 1000 > i128::from(notified.minor()) * i128::from(litres.get())
}
