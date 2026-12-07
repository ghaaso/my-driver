//! Owner unit: md-identity-roles
//! Module `profile` of md-identity: the driver profile (PROF-001, PROF-002): a complete join request, and a versioned profile where a change is a new version, never an edit.

use md_types::time::Timestamp;

use crate::roles::RoleError;

/// Where an image came from. Only the app's own camera is accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageSource {
    AppCamera,
    Gallery,
}

/// A photo taken with the app's own camera (a signed capture elsewhere); content is never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CameraImage(Vec<u8>);

impl CameraImage {
    pub fn new(source: ImageSource, content: Vec<u8>) -> Result<Self, ProfileError> {
        if source != ImageSource::AppCamera {
            return Err(ProfileError::GalleryImage);
        }
        if content.is_empty() {
            return Err(ProfileError::EmptyImage);
        }
        Ok(Self(content))
    }
}

/// A national identity card number: exactly 13 digits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NicNumber(String);

impl NicNumber {
    pub fn new(s: &str) -> Result<Self, ProfileError> {
        if s.len() == 13 && s.bytes().all(|b| b.is_ascii_digit()) {
            Ok(Self(s.to_owned()))
        } else {
            Err(ProfileError::BadNic)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Licence {
    number: String,
    expiry: Timestamp,
    front: CameraImage,
    back: CameraImage,
}

impl Licence {
    pub fn new(number: &str, expiry: Timestamp, front: CameraImage, back: CameraImage) -> Result<Self, ProfileError> {
        if number.trim().is_empty() {
            return Err(ProfileError::MissingItem("licence number"));
        }
        Ok(Self { number: number.to_owned(), expiry, front, back })
    }

    pub fn expiry(&self) -> Timestamp {
        self.expiry
    }
}

/// The items of a join request. `None` means not supplied; `JoinRequest::new` refuses any missing item.
#[derive(Clone, Debug, Default)]
pub struct JoinItems {
    pub photos: Vec<CameraImage>,
    pub nic_number: Option<NicNumber>,
    pub nic_front: Option<CameraImage>,
    pub nic_back: Option<CameraImage>,
    pub licence: Option<Licence>,
    pub selfie: Option<CameraImage>,
}

/// A complete join request (PROF-001): at least one photo, NIC number and both sides, licence, selfie.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JoinRequest {
    photos: Vec<CameraImage>,
    nic_number: NicNumber,
    nic_front: CameraImage,
    nic_back: CameraImage,
    licence: Licence,
    selfie: CameraImage,
}

impl JoinRequest {
    pub fn new(items: JoinItems) -> Result<Self, ProfileError> {
        if items.photos.is_empty() {
            return Err(ProfileError::MissingItem("driver photo"));
        }
        let missing = ProfileError::MissingItem;
        Ok(Self {
            photos: items.photos,
            nic_number: items.nic_number.ok_or(missing("NIC number"))?,
            nic_front: items.nic_front.ok_or(missing("NIC front"))?,
            nic_back: items.nic_back.ok_or(missing("NIC back"))?,
            licence: items.licence.ok_or(missing("licence"))?,
            selfie: items.selfie.ok_or(missing("selfie"))?,
        })
    }

    pub fn licence(&self) -> &Licence {
        &self.licence
    }
}

/// One immutable version of a profile; `number` starts at 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileVersion {
    number: u32,
    request: JoinRequest,
}

impl ProfileVersion {
    pub fn number(&self) -> u32 {
        self.number
    }

    pub fn request(&self) -> &JoinRequest {
        &self.request
    }
}

/// An accepted driver's profile: append-only versions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverProfile {
    versions: Vec<ProfileVersion>,
}

impl DriverProfile {
    pub(crate) fn accepted(request: JoinRequest) -> Self {
        Self { versions: vec![ProfileVersion { number: 1, request }] }
    }

    pub(crate) fn renew_licence(&mut self, licence: Licence) -> u32 {
        let mut request = self.versions[self.versions.len() - 1].request.clone();
        request.licence = licence;
        let number = self.versions.len() as u32 + 1;
        self.versions.push(ProfileVersion { number, request });
        number
    }

    pub fn versions(&self) -> &[ProfileVersion] {
        &self.versions
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    #[error("missing item: {0}")]
    MissingItem(&'static str),
    #[error("gallery images are refused; use the app's camera")]
    GalleryImage,
    #[error("the image is empty")]
    EmptyImage,
    #[error("an NIC number is exactly 13 digits")]
    BadNic,
    #[error("the person already has a role or a pending request here")]
    AlreadyMember,
    #[error("no pending join request")]
    NoPendingRequest,
    #[error("not an accepted driver of this household")]
    NotAcceptedDriver,
    #[error(transparent)]
    Role(#[from] RoleError),
}
