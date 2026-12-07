//! Owner unit: md-identity-roles
//! Module `roles` of md-identity: the three roles, what each may read (PRV-002) and what one install may do (PROF-007).

use std::collections::BTreeSet;

use crate::households::MemberId;

/// The three household roles. A delegate is created only by the owner naming record types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    Owner,
    Delegate,
    Driver,
}

/// A kind of household record (for example "fuel"); the owner names these for a delegate.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RecordType(String);

impl RecordType {
    pub fn new(name: &str) -> Result<Self, RoleError> {
        if name.trim().is_empty() {
            return Err(RoleError::EmptyRecordType);
        }
        Ok(Self(name.to_owned()))
    }
}

/// What a record is, for read decisions: its type and the driver whose data it is (if any).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordRef {
    pub record_type: RecordType,
    pub driver: Option<MemberId>,
}

/// What a member may read. Built only by `Household::read_scope`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadScope {
    /// Employer: every household record.
    All,
    /// Delegate: only the named record types.
    Types(BTreeSet<RecordType>),
    /// Driver: only that driver's own data.
    OwnData(MemberId),
}

impl ReadScope {
    pub fn permits(&self, record: &RecordRef) -> bool {
        match self {
            ReadScope::All => true,
            ReadScope::Types(types) => types.contains(&record.record_type),
            ReadScope::OwnData(me) => record.driver == Some(*me),
        }
    }

    /// A query result reduced to what this scope may see.
    pub fn filter<'a, T>(&self, items: impl IntoIterator<Item = (&'a RecordRef, T)>) -> Vec<T> {
        items.into_iter().filter(|(r, _)| self.permits(r)).map(|(_, t)| t).collect()
    }
}

/// Commands of the one Android app, split by the role that may reach them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandKind {
    OwnerOnly,
    DriverOnly,
}

/// One install, signed up as owner or driver; the other role's commands are unreachable in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Install {
    role: Role,
}

impl Install {
    pub fn new(role: Role) -> Self {
        Self { role }
    }

    pub fn authorize(&self, command: CommandKind) -> Result<(), RoleError> {
        match (self.role, command) {
            (Role::Owner, CommandKind::OwnerOnly) | (Role::Driver, CommandKind::DriverOnly) => Ok(()),
            _ => Err(RoleError::Unreachable),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RoleError {
    #[error("record type name is empty")]
    EmptyRecordType,
    #[error("the command is not reachable in this install")]
    Unreachable,
    #[error("only the owner may do this")]
    NotOwner,
    #[error("unknown member")]
    UnknownMember,
    #[error("member already has a role in this household")]
    AlreadyMember,
    #[error("the member is not a delegate")]
    NotDelegate,
}
