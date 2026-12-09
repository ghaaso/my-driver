//! Owner unit: md-c-ports
//! Module `ports` of md-ledger: the `PaymentRail` port. Every method returns `Result` with the port's own error enum; no `From` impl from a foreign error.

use md_types::ids::EventId;
use md_types::money::Money;

macro_rules! port_error {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
        pub enum $name {
            #[error("the facility is unavailable")]
            Unavailable,
            #[error("refused: {0}")]
            Refused(String),
        }
    };
}

port_error!(
    /// Failure of a `PaymentRail`.
    PaymentRailError
);

/// Proof that the rail took the payment named by `reference`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaymentReceipt {
    pub reference: EventId,
}

/// Moves money outside the app. Paying twice with one `reference` pays once (idempotent).
pub trait PaymentRail {
    fn pay(&self, payee: &str, amount: Money, reference: EventId) -> Result<PaymentReceipt, PaymentRailError>;
}

// The fakes also run their contract tests in a plain `cargo test` (without feature `testkit`).
#[cfg(all(test, not(feature = "testkit")))]
#[path = "testkit.rs"]
#[allow(dead_code)]
mod testkit_for_tests;
