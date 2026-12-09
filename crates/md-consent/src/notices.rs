//! Owner unit: md-consent
//! Versioned, hashed notice texts (English primary, Urdu) and the Play monitoring-app package checklist (PRV-004, PRV-021).

use sha2::{Digest, Sha256};

pub type Hash = [u8; 32];

/// What a runtime permission or consent is for. Every purpose has its own notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Purpose {
    Location,
    Motion,
    Camera,
    FaceCheck,
    Notifications,
    Phone,
    /// On-duty monitoring (PRV-006, PRV-024).
    Monitoring,
}

impl Purpose {
    pub const ALL: [Purpose; 7] = [
        Purpose::Location,
        Purpose::Motion,
        Purpose::Camera,
        Purpose::FaceCheck,
        Purpose::Notifications,
        Purpose::Phone,
        Purpose::Monitoring,
    ];

    /// Stable tag byte, used in the consent-log hash.
    pub(crate) const fn tag(self) -> u8 {
        self as u8
    }

    const fn texts(self) -> (&'static str, &'static str) {
        match self {
            Purpose::Location => (
                "My Driver records your location while you are on duty, to build the trip record for your employer.",
                "مائی ڈرائیور ڈیوٹی کے دوران آپ کا مقام ریکارڈ کرتا ہے تاکہ آپ کے آجر کے لیے سفر کا ریکارڈ بنایا جا سکے۔",
            ),
            Purpose::Motion => (
                "My Driver reads the phone's motion sensors while you are on duty, to score the driving.",
                "مائی ڈرائیور ڈیوٹی کے دوران فون کے حرکتی سینسر پڑھتا ہے تاکہ ڈرائیونگ کا اسکور بنایا جا سکے۔",
            ),
            Purpose::Camera => (
                "My Driver uses the camera to take the photos you are asked for, such as meter and receipt photos.",
                "مائی ڈرائیور کیمرہ ان تصاویر کے لیے استعمال کرتا ہے جو آپ سے مانگی جائیں، جیسے میٹر اور رسید کی تصاویر۔",
            ),
            Purpose::FaceCheck => (
                "My Driver stores a face template to check that you are the person on duty. You can withdraw at any time; the template is then deleted and you check in manually.",
                "مائی ڈرائیور چہرے کا نمونہ محفوظ کرتا ہے تاکہ تصدیق ہو کہ ڈیوٹی پر آپ ہی ہیں۔ آپ کسی بھی وقت دستبردار ہو سکتے ہیں؛ نمونہ حذف ہو جائے گا اور آپ دستی حاضری لگائیں گے۔",
            ),
            Purpose::Notifications => (
                "My Driver sends you notifications about duty, errands and pay.",
                "مائی ڈرائیور آپ کو ڈیوٹی، کاموں اور ادائیگی کے بارے میں اطلاعات بھیجتا ہے۔",
            ),
            Purpose::Phone => (
                "My Driver uses the phone state to tell whether a call is in progress.",
                "مائی ڈرائیور فون کی حالت دیکھتا ہے تاکہ معلوم ہو کہ کال جاری ہے یا نہیں۔",
            ),
            Purpose::Monitoring => (
                "While you are on duty your employer's household can see your location and checks. Flags and face checks are evidence, never an automatic decision.",
                "ڈیوٹی کے دوران آپ کے آجر کا گھرانہ آپ کا مقام اور جانچ دیکھ سکتا ہے۔ جھنڈے اور چہرے کی جانچ ثبوت ہیں، خودکار فیصلہ نہیں۔",
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    English,
    Urdu,
}

/// Current notice version of every purpose. Bump when any text changes.
pub const NOTICE_VERSION: u32 = 1;

/// A notice as shown to the user: version and text in both languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notice {
    pub purpose: Purpose,
    pub version: u32,
    pub english: &'static str,
    pub urdu: &'static str,
}

impl Notice {
    pub fn current(purpose: Purpose) -> Self {
        let (english, urdu) = purpose.texts();
        Notice { purpose, version: NOTICE_VERSION, english, urdu }
    }

    pub fn text(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::English => self.english,
            Lang::Urdu => self.urdu,
        }
    }

    /// SHA-256 over purpose, version and both texts (length-prefixed, so no two notices collide by concatenation).
    pub fn hash(&self) -> Hash {
        let mut h = Sha256::new();
        h.update([self.purpose.tag()]);
        h.update(self.version.to_be_bytes());
        for t in [self.english, self.urdu] {
            h.update((t.len() as u64).to_be_bytes());
            h.update(t.as_bytes());
        }
        h.finalize().into()
    }
}

/// The proof that a notice was shown before a permission request: its version and hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoticeShown {
    pub purpose: Purpose,
    pub version: u32,
    pub hash: Hash,
}

impl NoticeShown {
    pub fn of(notice: &Notice) -> Self {
        NoticeShown { purpose: notice.purpose, version: notice.version, hash: notice.hash() }
    }

    /// True when the version and hash match the stored current text.
    pub fn matches_stored(&self) -> bool {
        *self == NoticeShown::of(&Notice::current(self.purpose))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PermissionError {
    #[error("the notice for this permission was not shown first")]
    NoticeNotShown,
}

/// A runtime permission request may go out only after its matching notice was shown.
pub fn request_permission(purpose: Purpose, shown: Option<&NoticeShown>) -> Result<Notice, PermissionError> {
    match shown {
        Some(s) if s.purpose == purpose && s.matches_stored() => Ok(Notice::current(purpose)),
        _ => Err(PermissionError::NoticeNotShown),
    }
}

/// The five items of the Play monitoring-app package (PRV-021). Nothing defaults to present.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayPackage {
    pub flag: bool,
    pub listing: bool,
    pub disclosure: bool,
    pub declaration_with_video: bool,
    pub data_safety: bool,
}

impl PlayPackage {
    /// Names of the items still missing.
    pub fn missing(&self) -> Vec<&'static str> {
        [
            (self.flag, "flag"),
            (self.listing, "listing"),
            (self.disclosure, "disclosure"),
            (self.declaration_with_video, "declaration with video"),
            (self.data_safety, "Data safety"),
        ]
        .into_iter()
        .filter(|(present, _)| !present)
        .map(|(_, n)| n)
        .collect()
    }

    pub fn is_complete(&self) -> bool {
        self.missing().is_empty()
    }
}
