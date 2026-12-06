//! Owner unit: md-skeleton
//! Geometry newtypes: validated latitude and longitude (degrees times 10^7, so no float) and whole metres.

const LAT_LIMIT_E7: i32 = 900_000_000;
const LON_LIMIT_E7: i32 = 1_800_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Latitude(i32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Longitude(i32);

/// A point on the earth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LatLon {
    lat: Latitude,
    lon: Longitude,
}

/// A distance or an accuracy radius, in whole metres.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Metres(u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum GeoError {
    #[error("latitude {0} (degrees x 10^7) is outside -90..=90 degrees")]
    LatitudeOutOfRange(i32),
    #[error("longitude {0} (degrees x 10^7) is outside -180..=180 degrees")]
    LongitudeOutOfRange(i32),
}

impl Latitude {
    pub fn from_e7(degrees_e7: i32) -> Result<Self, GeoError> {
        if (-LAT_LIMIT_E7..=LAT_LIMIT_E7).contains(&degrees_e7) {
            Ok(Self(degrees_e7))
        } else {
            Err(GeoError::LatitudeOutOfRange(degrees_e7))
        }
    }

    pub const fn e7(self) -> i32 {
        self.0
    }
}

impl Longitude {
    pub fn from_e7(degrees_e7: i32) -> Result<Self, GeoError> {
        if (-LON_LIMIT_E7..=LON_LIMIT_E7).contains(&degrees_e7) {
            Ok(Self(degrees_e7))
        } else {
            Err(GeoError::LongitudeOutOfRange(degrees_e7))
        }
    }

    pub const fn e7(self) -> i32 {
        self.0
    }
}

impl LatLon {
    pub const fn new(lat: Latitude, lon: Longitude) -> Self {
        Self { lat, lon }
    }

    pub const fn lat(self) -> Latitude {
        self.lat
    }

    pub const fn lon(self) -> Longitude {
        self.lon
    }
}

impl Metres {
    pub const fn new(metres: u32) -> Self {
        Self(metres)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_edges() {
        assert!(Latitude::from_e7(900_000_000).is_ok());
        assert_eq!(Latitude::from_e7(900_000_001), Err(GeoError::LatitudeOutOfRange(900_000_001)));
        assert!(Longitude::from_e7(-1_800_000_000).is_ok());
        assert_eq!(Longitude::from_e7(i32::MIN), Err(GeoError::LongitudeOutOfRange(i32::MIN)));
    }

    #[test]
    fn a_point_keeps_its_parts() {
        let p = LatLon::new(Latitude::from_e7(311_000_000).unwrap(), Longitude::from_e7(743_000_000).unwrap());
        assert_eq!((p.lat().e7(), p.lon().e7()), (311_000_000, 743_000_000));
    }
}
