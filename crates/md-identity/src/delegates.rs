//! Owner unit: md-identity-roles
//! Module `delegates` of md-identity: a delegate's grant, the record types the owner named (PRV-002).

use std::collections::BTreeSet;

use crate::roles::RecordType;

/// The record types one delegate may read; empty means nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DelegateGrant {
    types: BTreeSet<RecordType>,
}

impl DelegateGrant {
    pub fn new(types: impl IntoIterator<Item = RecordType>) -> Self {
        Self { types: types.into_iter().collect() }
    }

    pub fn record_types(&self) -> &BTreeSet<RecordType> {
        &self.types
    }
}
