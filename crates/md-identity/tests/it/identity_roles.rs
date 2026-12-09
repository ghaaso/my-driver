//! Owner unit: md-identity-roles. R1 tests PRV-002, PROF-001, PROF-002, PROF-007.

use md_identity::delegates::DelegateGrant;
use md_identity::households::{Household, MemberId};
use md_identity::profile::{CameraImage, ImageSource, JoinItems, JoinRequest, Licence, NicNumber, ProfileError};
use md_identity::roles::{CommandKind, Install, RecordRef, RecordType, Role, RoleError};
use md_types::ids::HouseholdId;
use md_types::time::Timestamp;

const OWNER: MemberId = MemberId::from_u128(1);
const DELEGATE: MemberId = MemberId::from_u128(2);
const DRIVER: MemberId = MemberId::from_u128(3);
const OTHER_DRIVER: MemberId = MemberId::from_u128(4);

fn img() -> CameraImage {
    CameraImage::new(ImageSource::AppCamera, vec![1, 2, 3]).unwrap()
}

fn licence(number: &str, expiry: i64) -> Licence {
    Licence::new(number, Timestamp::from_unix_millis(expiry), img(), img()).unwrap()
}

fn items() -> JoinItems {
    JoinItems {
        photos: vec![img()],
        nic_number: Some(NicNumber::new("1234567890123").unwrap()),
        nic_front: Some(img()),
        nic_back: Some(img()),
        licence: Some(licence("L-1", 1_000)),
        selfie: Some(img()),
    }
}

fn rt(s: &str) -> RecordType {
    RecordType::new(s).unwrap()
}

fn household() -> Household {
    Household::new(HouseholdId::from_u128(9), OWNER)
}

/// Access has three roles: employer (all household records), delegate (only the named record types), driver (all of their own data).
#[test]
fn prv_002() {
    let mut h = household();
    h.add_delegate(OWNER, DELEGATE, DelegateGrant::new([rt("fuel")])).unwrap();
    h.submit_join(DRIVER, JoinRequest::new(items()).unwrap()).unwrap();
    h.accept_join(OWNER, DRIVER).unwrap();
    h.submit_join(OTHER_DRIVER, JoinRequest::new(items()).unwrap()).unwrap();
    h.accept_join(OWNER, OTHER_DRIVER).unwrap();

    let fuel_mine = RecordRef { record_type: rt("fuel"), driver: Some(DRIVER) };
    let trips_mine = RecordRef { record_type: rt("trips"), driver: Some(DRIVER) };
    let trips_other = RecordRef { record_type: rt("trips"), driver: Some(OTHER_DRIVER) };
    let all = [(&fuel_mine, 1), (&trips_mine, 2), (&trips_other, 3)];

    assert_eq!(h.read_scope(OWNER).unwrap().filter(all), vec![1, 2, 3]);
    assert_eq!(h.read_scope(DELEGATE).unwrap().filter(all), vec![1]);
    assert_eq!(h.read_scope(DRIVER).unwrap().filter(all), vec![1, 2]);
    assert_eq!(h.read_scope(MemberId::from_u128(77)), Err(RoleError::UnknownMember));
    assert_eq!(h.role_of(DELEGATE), Some(Role::Delegate));
    // Only the owner changes roles or grants.
    let grant = DelegateGrant::new([rt("trips")]);
    assert_eq!(h.set_delegate_grant(DELEGATE, DELEGATE, grant), Err(RoleError::NotOwner));
    assert_eq!(h.add_delegate(DRIVER, MemberId::from_u128(8), DelegateGrant::default()), Err(RoleError::NotOwner));
}

/// A join request missing any item is refused and one with all items is submitted; a gallery image is refused for every item; an NIC number is accepted only as 13 digits.
#[test]
fn prof_001() {
    assert!(JoinRequest::new(items()).is_ok());
    let cuts: [fn(&mut JoinItems); 6] = [
        |i| i.photos.clear(),
        |i| i.nic_number = None,
        |i| i.nic_front = None,
        |i| i.nic_back = None,
        |i| i.licence = None,
        |i| i.selfie = None,
    ];
    for cut in cuts {
        let mut i = items();
        cut(&mut i);
        assert!(matches!(JoinRequest::new(i), Err(ProfileError::MissingItem(_))));
    }
    // Every image is a CameraImage, which cannot be built from the gallery.
    assert_eq!(CameraImage::new(ImageSource::Gallery, vec![1]), Err(ProfileError::GalleryImage));
    assert_eq!(CameraImage::new(ImageSource::AppCamera, vec![]), Err(ProfileError::EmptyImage));
    for bad in ["123456789012", "12345678901234", "12345-1234567-1", "123456789012a", "", "１２３４５６７８９０１２３"] {
        assert_eq!(NicNumber::new(bad), Err(ProfileError::BadNic), "{bad}");
    }
    let mut h = household();
    h.submit_join(DRIVER, JoinRequest::new(items()).unwrap()).unwrap();
    assert!(h.pending_request(DRIVER).is_some());
}

/// Before acceptance the driver cannot start duty; acceptance stores the profile; a renewed licence creates version 2 while version 1 stays unchanged and readable.
#[test]
fn prof_002() {
    let mut h = household();
    h.submit_join(DRIVER, JoinRequest::new(items()).unwrap()).unwrap();
    assert!(!h.may_start_duty(DRIVER));
    assert_eq!(h.accept_join(DRIVER, DRIVER), Err(ProfileError::Role(RoleError::NotOwner)));
    assert!(!h.may_start_duty(DRIVER));
    h.accept_join(OWNER, DRIVER).unwrap();
    assert!(h.may_start_duty(DRIVER));
    assert_eq!(h.role_of(DRIVER), Some(Role::Driver));

    assert_eq!(h.renew_licence(DRIVER, licence("L-2", 9_000)), Ok(2));
    let v = h.profile_versions(DRIVER).unwrap();
    assert_eq!(v.len(), 2);
    assert_eq!((v[0].number(), v[1].number()), (1, 2));
    assert_eq!(v[0].request().licence().expiry(), Timestamp::from_unix_millis(1_000));
    assert_eq!(v[1].request().licence().expiry(), Timestamp::from_unix_millis(9_000));
    assert_eq!(h.renew_licence(OTHER_DRIVER, licence("L-3", 1)), Err(ProfileError::NotAcceptedDriver));

    // A declined request never gets duty.
    h.submit_join(OTHER_DRIVER, JoinRequest::new(items()).unwrap()).unwrap();
    h.decline_join(OWNER, OTHER_DRIVER).unwrap();
    assert!(!h.may_start_duty(OTHER_DRIVER));
}

/// In an install signed up as driver every owner-only command is refused, and the reverse.
#[test]
fn prof_007() {
    let driver = Install::new(Role::Driver);
    let owner = Install::new(Role::Owner);
    assert_eq!(driver.authorize(CommandKind::OwnerOnly), Err(RoleError::Unreachable));
    assert_eq!(driver.authorize(CommandKind::DriverOnly), Ok(()));
    assert_eq!(owner.authorize(CommandKind::DriverOnly), Err(RoleError::Unreachable));
    assert_eq!(owner.authorize(CommandKind::OwnerOnly), Ok(()));
    // A delegate install reaches neither role's commands.
    let delegate = Install::new(Role::Delegate);
    assert!(delegate.authorize(CommandKind::OwnerOnly).is_err());
    assert!(delegate.authorize(CommandKind::DriverOnly).is_err());
}
