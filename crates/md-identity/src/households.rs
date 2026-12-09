//! Owner unit: md-identity-roles
//! Module `households` of md-identity: a household's members, roles and driver join flow. Every change is checked against the acting member's role.

use std::collections::BTreeMap;

use md_types::ids::HouseholdId;

use crate::delegates::DelegateGrant;
use crate::profile::{DriverProfile, JoinRequest, Licence, ProfileError, ProfileVersion};
use crate::roles::{ReadScope, Role, RoleError};

/// A person in a household (not a device: a person may get a new phone).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MemberId(u128);

impl MemberId {
    pub const fn from_u128(value: u128) -> Self {
        Self(value)
    }
}

#[derive(Debug)]
pub struct Household {
    id: HouseholdId,
    owner: MemberId,
    delegates: BTreeMap<MemberId, DelegateGrant>,
    drivers: BTreeMap<MemberId, DriverProfile>,
    pending: BTreeMap<MemberId, JoinRequest>,
}

impl Household {
    pub fn new(id: HouseholdId, owner: MemberId) -> Self {
        Self { id, owner, delegates: BTreeMap::new(), drivers: BTreeMap::new(), pending: BTreeMap::new() }
    }

    pub fn id(&self) -> HouseholdId {
        self.id
    }

    pub fn role_of(&self, member: MemberId) -> Option<Role> {
        if member == self.owner {
            Some(Role::Owner)
        } else if self.delegates.contains_key(&member) {
            Some(Role::Delegate)
        } else if self.drivers.contains_key(&member) {
            Some(Role::Driver)
        } else {
            None
        }
    }

    fn require_owner(&self, actor: MemberId) -> Result<(), RoleError> {
        if actor == self.owner { Ok(()) } else { Err(RoleError::NotOwner) }
    }

    /// Owner only: make `member` a delegate with the named record types.
    pub fn add_delegate(&mut self, actor: MemberId, member: MemberId, grant: DelegateGrant) -> Result<(), RoleError> {
        self.require_owner(actor)?;
        if self.role_of(member).is_some() || self.pending.contains_key(&member) {
            return Err(RoleError::AlreadyMember);
        }
        self.delegates.insert(member, grant);
        Ok(())
    }

    /// Owner only: replace a delegate's named record types.
    pub fn set_delegate_grant(&mut self, actor: MemberId, member: MemberId, grant: DelegateGrant) -> Result<(), RoleError> {
        self.require_owner(actor)?;
        *self.delegates.get_mut(&member).ok_or(RoleError::NotDelegate)? = grant;
        Ok(())
    }

    /// What `member` may read (PRV-002).
    pub fn read_scope(&self, member: MemberId) -> Result<ReadScope, RoleError> {
        match self.role_of(member).ok_or(RoleError::UnknownMember)? {
            Role::Owner => Ok(ReadScope::All),
            Role::Delegate => Ok(ReadScope::Types(self.delegates[&member].record_types().clone())),
            Role::Driver => Ok(ReadScope::OwnData(member)),
        }
    }

    /// A driver's request to join; the request is checked complete when built, so it carries every PROF-001 item.
    pub fn submit_join(&mut self, member: MemberId, request: JoinRequest) -> Result<(), ProfileError> {
        if self.role_of(member).is_some() || self.pending.contains_key(&member) {
            return Err(ProfileError::AlreadyMember);
        }
        self.pending.insert(member, request);
        Ok(())
    }

    /// The submitted profile the employer sees before deciding.
    pub fn pending_request(&self, member: MemberId) -> Option<&JoinRequest> {
        self.pending.get(&member)
    }

    /// Owner only: accept; the profile becomes version 1 and the driver may start duty.
    pub fn accept_join(&mut self, actor: MemberId, member: MemberId) -> Result<(), ProfileError> {
        self.require_owner(actor)?;
        let request = self.pending.remove(&member).ok_or(ProfileError::NoPendingRequest)?;
        self.drivers.insert(member, DriverProfile::accepted(request));
        Ok(())
    }

    /// Owner only: decline; the request is dropped.
    pub fn decline_join(&mut self, actor: MemberId, member: MemberId) -> Result<(), ProfileError> {
        self.require_owner(actor)?;
        self.pending.remove(&member).map(|_| ()).ok_or(ProfileError::NoPendingRequest)
    }

    /// PROF-002: only an accepted driver may start duty for this household.
    pub fn may_start_duty(&self, member: MemberId) -> bool {
        self.drivers.contains_key(&member)
    }

    /// The driver renews the licence: a new version; earlier versions stay unchanged.
    pub fn renew_licence(&mut self, driver: MemberId, licence: Licence) -> Result<u32, ProfileError> {
        let profile = self.drivers.get_mut(&driver).ok_or(ProfileError::NotAcceptedDriver)?;
        Ok(profile.renew_licence(licence))
    }

    pub fn profile_versions(&self, driver: MemberId) -> Option<&[ProfileVersion]> {
        self.drivers.get(&driver).map(DriverProfile::versions)
    }
}
