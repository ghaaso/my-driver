//! Owner unit: md-c-ports
//! Module `ports` of md-notify: the `Notifier` mirror and the `WakeChannel` port. Every method returns `Result` with the port's own error enum; no `From` impl from a foreign error.

use md_types::ids::DeviceId;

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
    /// Failure of a `Notifier`.
    NotifierError
);
port_error!(
    /// Failure of a `WakeChannel`.
    WakeChannelError
);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    pub title: String,
    pub body: String,
}

pub trait Notifier {
    fn notify(&self, notification: &Notification) -> Result<(), NotifierError>;
}

/// A wake-only push (FCM, APNs): it carries no content, only "come and sync".
pub trait WakeChannel {
    fn wake(&self, device: DeviceId) -> Result<(), WakeChannelError>;
}

// The fakes also run their contract tests in a plain `cargo test` (without feature `testkit`).
#[cfg(all(test, not(feature = "testkit")))]
#[path = "testkit.rs"]
#[allow(dead_code)]
mod testkit_for_tests;
