//! Owner unit: md-x-int-client
//! `ClientError`: every way a `Device` call can fail. No `From` impls: each call site names what failed (ARCH section 8 item 7).

use md_core::ports::{NetTransportError, SecureKeyStoreError};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ClientError {
    /// Kept for callers of the skeleton; no operation answers it any more.
    #[error("not built")]
    NotBuilt,
    #[error("the transport failed: {0}")]
    Transport(NetTransportError),
    #[error("the key store failed: {0}")]
    Key(SecureKeyStoreError),
    /// The server answered with a status other than the one the call expects.
    #[error("the server answered status {0}")]
    Status(u16),
    /// An answer or a stored value does not have the expected shape.
    #[error("a malformed answer: {0}")]
    Malformed(String),
    /// The device folder (key, tokens, ids, `records.db`) could not be read or written.
    #[error("the device folder failed: {0}")]
    Folder(String),
    /// The call itself is refused before anything is sent (for example plain http to a non-loopback address).
    #[error("refused: {0}")]
    Refused(String),
}
