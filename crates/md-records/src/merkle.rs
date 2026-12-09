//! Owner unit: md-c-records
//! Pure RFC 9162 Merkle tree hashing: leaf `H(0x00 || data)`, node `H(0x01 || left || right)`,
//! inclusion proofs (RFC 9162 2.1.3) and consistency proofs between two tree sizes. No IO.

use sha2::{Digest, Sha256};

use crate::chain::{Hash, sha256};

/// A tree head: how many leaves and their root hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeHead {
    pub size: u64,
    pub root: Hash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MerkleError {
    #[error("the consistency proof does not connect the two heads")]
    BadProof,
    #[error("the older head is larger than the newer one")]
    SizeOrder,
    #[error("size {0} is outside the leaves given")]
    SizeRange(u64),
}

pub fn leaf_hash(data: &[u8]) -> Hash {
    Sha256::new()
        .chain_update([0u8])
        .chain_update(data)
        .finalize()
        .into()
}

pub fn node_hash(left: &Hash, right: &Hash) -> Hash {
    Sha256::new()
        .chain_update([1u8])
        .chain_update(left)
        .chain_update(right)
        .finalize()
        .into()
}

/// The root of the leaf hashes (RFC 9162 MTH); the empty tree is `SHA-256("")`.
pub fn root(leaves: &[Hash]) -> Hash {
    match leaves {
        [] => sha256(&[]),
        [one] => *one,
        _ => {
            let (l, r) = leaves.split_at(split(leaves.len()));
            node_hash(&root(l), &root(r))
        }
    }
}

/// The largest power of two strictly below `n` (`n >= 2`).
fn split(n: usize) -> usize {
    1 << (usize::BITS - 1 - (n - 1).leading_zeros())
}

/// The audit path of leaf `index` in `leaves` (RFC 9162 2.1.3.1), bottom-up.
pub fn inclusion_proof(leaves: &[Hash], index: u64) -> Result<Vec<Hash>, MerkleError> {
    match usize::try_from(index) {
        Ok(m) if m < leaves.len() => Ok(path(m, leaves)),
        _ => Err(MerkleError::SizeRange(index)),
    }
}

fn path(m: usize, d: &[Hash]) -> Vec<Hash> {
    if d.len() <= 1 {
        return Vec::new();
    }
    let k = split(d.len());
    if m < k {
        let mut p = path(m, &d[..k]);
        p.push(root(&d[k..]));
        p
    } else {
        let mut p = path(m - k, &d[k..]);
        p.push(root(&d[..k]));
        p
    }
}

/// Accepts only if `proof` links `leaf` at `index` to `head` (RFC 9162 2.1.3.2).
pub fn verify_inclusion(
    leaf: Hash,
    index: u64,
    head: TreeHead,
    proof: &[Hash],
) -> Result<(), MerkleError> {
    if index >= head.size {
        return Err(MerkleError::SizeRange(index));
    }
    let (mut f, mut s) = (index, head.size - 1);
    let mut r = leaf;
    for p in proof {
        if s == 0 {
            return Err(MerkleError::BadProof);
        }
        if f & 1 == 1 || f == s {
            r = node_hash(p, &r);
            while f & 1 == 0 && f != 0 {
                f >>= 1;
                s >>= 1;
            }
        } else {
            r = node_hash(&r, p);
        }
        f >>= 1;
        s >>= 1;
    }
    if s == 0 && r == head.root {
        Ok(())
    } else {
        Err(MerkleError::BadProof)
    }
}

/// Builds the proof that the first `old_size` leaves are a prefix of `leaves` (RFC 9162 2.1.4.1).
pub fn consistency_proof(leaves: &[Hash], old_size: u64) -> Result<Vec<Hash>, MerkleError> {
    let m = usize::try_from(old_size).map_err(|_| MerkleError::SizeRange(old_size))?;
    if m > leaves.len() {
        return Err(MerkleError::SizeRange(old_size));
    }
    if m == 0 || m == leaves.len() {
        return Ok(Vec::new());
    }
    Ok(subproof(m, leaves, true))
}

fn subproof(m: usize, d: &[Hash], complete: bool) -> Vec<Hash> {
    let n = d.len();
    if m == n {
        return if complete { Vec::new() } else { vec![root(d)] };
    }
    let k = split(n);
    if m <= k {
        let mut p = subproof(m, &d[..k], complete);
        p.push(root(&d[k..]));
        p
    } else {
        let mut p = subproof(m - k, &d[k..], false);
        p.push(root(&d[..k]));
        p
    }
}

/// Accepts `new` only if `proof` shows `old` is its prefix (RFC 9162 2.1.4.2).
pub fn verify_consistency(old: TreeHead, new: TreeHead, proof: &[Hash]) -> Result<(), MerkleError> {
    if old.size > new.size {
        return Err(MerkleError::SizeOrder);
    }
    if old.size == new.size {
        return if proof.is_empty() && old.root == new.root {
            Ok(())
        } else {
            Err(MerkleError::BadProof)
        };
    }
    if old.size == 0 {
        return if proof.is_empty() {
            Ok(())
        } else {
            Err(MerkleError::BadProof)
        };
    }
    let mut path: Vec<Hash> = Vec::with_capacity(proof.len() + 1);
    if old.size.is_power_of_two() {
        path.push(old.root);
    }
    path.extend_from_slice(proof);
    let (mut f, mut s) = (old.size - 1, new.size - 1);
    while f & 1 == 1 {
        f >>= 1;
        s >>= 1;
    }
    let Some((first, rest)) = path.split_first() else {
        return Err(MerkleError::BadProof);
    };
    let (mut fr, mut sr) = (*first, *first);
    for c in rest {
        if s == 0 {
            return Err(MerkleError::BadProof);
        }
        if f & 1 == 1 || f == s {
            fr = node_hash(c, &fr);
            sr = node_hash(c, &sr);
            while f & 1 == 0 && f != 0 {
                f >>= 1;
                s >>= 1;
            }
        } else {
            sr = node_hash(&sr, c);
        }
        f >>= 1;
        s >>= 1;
    }
    if fr == old.root && sr == new.root && s == 0 {
        Ok(())
    } else {
        Err(MerkleError::BadProof)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaves(n: usize) -> Vec<Hash> {
        (0..n).map(|i| leaf_hash(&[i as u8])).collect()
    }

    #[test]
    fn every_leaf_proves_included_and_wrong_input_fails() {
        for n in 1..=20usize {
            let all = leaves(n);
            let head = TreeHead { size: n as u64, root: root(&all) };
            for (i, l) in all.iter().enumerate() {
                let p = inclusion_proof(&all, i as u64).unwrap();
                assert_eq!(verify_inclusion(*l, i as u64, head, &p), Ok(()));
                assert!(verify_inclusion(leaf_hash(b"x"), i as u64, head, &p).is_err());
            }
            assert!(inclusion_proof(&all, n as u64).is_err());
        }
    }

    #[test]
    fn every_prefix_proves_consistent_and_tampering_fails() {
        for n in 1..=24usize {
            let all = leaves(n);
            let new = TreeHead {
                size: n as u64,
                root: root(&all),
            };
            for m in 1..=n {
                let old = TreeHead {
                    size: m as u64,
                    root: root(&all[..m]),
                };
                let proof = consistency_proof(&all, m as u64).unwrap();
                assert_eq!(verify_consistency(old, new, &proof), Ok(()), "m={m} n={n}");
                if let Some(first) = proof.first() {
                    let mut bad = proof.clone();
                    bad[0] = node_hash(first, first);
                    assert_eq!(
                        verify_consistency(old, new, &bad),
                        Err(MerkleError::BadProof)
                    );
                }
                let forged = TreeHead {
                    size: m as u64,
                    root: leaf_hash(b"forged"),
                };
                assert!(verify_consistency(forged, new, &proof).is_err());
            }
        }
    }
}
