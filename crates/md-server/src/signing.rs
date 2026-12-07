//! Owner unit: md-server-api
//! Module `signing` of md-server: the server's Ed25519 key signs tree heads (through the `ServerSigner` port) and time
//! anchors (INT-09). Each signature covers a domain tag first, so a signature of one kind never verifies as the other.

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use md_records::chain::Hash;
use md_records::merkle::TreeHead;
use md_records::ports::{ServerSigner, ServerSignerError};
use md_types::time::Timestamp;

const HEAD_DOMAIN: &[u8] = b"md-tree-head-v1";
const ANCHOR_DOMAIN: &[u8] = b"md-time-anchor-v1";

/// A signed statement "at server time T (plus or minus `radius_ms`) the chain head was `nonce`".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeAnchor {
    pub nonce: Hash,
    pub server_time: Timestamp,
    pub radius_ms: u32,
    pub signature: Vec<u8>,
}

fn head_bytes(head: &TreeHead) -> Vec<u8> {
    [HEAD_DOMAIN, &head.size.to_be_bytes(), &head.root].concat()
}

fn anchor_bytes(nonce: &Hash, at: Timestamp, radius_ms: u32) -> Vec<u8> {
    [ANCHOR_DOMAIN, nonce, &at.unix_millis().to_be_bytes(), &radius_ms.to_be_bytes()].concat()
}

/// The server key. The seed comes from the secret store of the deployment, never from source.
pub struct Ed25519Signer(SigningKey);

impl Ed25519Signer {
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        Self(SigningKey::from_bytes(seed))
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        self.0.verifying_key()
    }

    /// INT-09: the anchor's nonce is the submitted head hash, unchanged.
    pub fn sign_anchor(&self, nonce: Hash, server_time: Timestamp, radius_ms: u32) -> TimeAnchor {
        let signature = self.0.sign(&anchor_bytes(&nonce, server_time, radius_ms)).to_bytes().to_vec();
        TimeAnchor { nonce, server_time, radius_ms, signature }
    }
}

fn verify(key: &VerifyingKey, message: &[u8], signature: &[u8]) -> bool {
    Signature::from_slice(signature).is_ok_and(|s| key.verify(message, &s).is_ok())
}

pub fn verify_anchor(key: &VerifyingKey, anchor: &TimeAnchor) -> bool {
    verify(key, &anchor_bytes(&anchor.nonce, anchor.server_time, anchor.radius_ms), &anchor.signature)
}

pub fn verify_tree_head(key: &VerifyingKey, head: &TreeHead, signature: &[u8]) -> bool {
    verify(key, &head_bytes(head), signature)
}

impl ServerSigner for Ed25519Signer {
    fn sign_tree_head(&self, head: &TreeHead) -> Result<Vec<u8>, ServerSignerError> {
        Ok(self.0.sign(&head_bytes(head)).to_bytes().to_vec())
    }
}
