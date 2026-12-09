//! Owner unit: md-mapbuild
//! Module `speed_limits` of md-mapbuild: the speed-limit defaults table and the OSM `maxspeed` reading (ADR-003 D6).
//! A tagged limit is `Tagged`; a class default is `Default`, so the reader can tell a posted limit from a guess.

use crate::road_pack::Class;

/// Confidence codes as stored in the pack (the md-maps `SpeedConfidence` order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Confidence {
    Default = 0,
    Inferred = 1,
    Tagged = 2,
}

/// Default limit in km/h per class, each with its confidence.
pub const DEFAULTS: [(Class, u16, Confidence); 8] = [
    (Class::Motorway, 120, Confidence::Default),
    (Class::Trunk, 100, Confidence::Default),
    (Class::Primary, 80, Confidence::Default),
    (Class::Secondary, 70, Confidence::Default),
    (Class::Tertiary, 60, Confidence::Default),
    (Class::Residential, 40, Confidence::Default),
    (Class::Service, 20, Confidence::Default),
    (Class::Track, 20, Confidence::Default),
];

/// The OSM `maxspeed` value in km/h: "50", "50 km/h" or "30 mph". Anything else ("none", "signals") is no limit.
pub fn parse_maxspeed(value: &str) -> Option<u16> {
    let v = value.trim();
    let (num, mph) = match v.strip_suffix("mph") {
        Some(n) => (n, true),
        None => (v.strip_suffix("km/h").unwrap_or(v), false),
    };
    let n: f64 = num.trim().parse().ok()?;
    let kmh = if mph { n * 1.609_344 } else { n };
    (kmh.is_finite() && (1.0..=200.0).contains(&kmh)).then(|| kmh.round() as u16)
}

/// The limit stored for a way: its `maxspeed` tag where present and readable, else the class default.
pub fn limit_for(class: Class, maxspeed_tag: Option<&str>) -> (u16, Confidence) {
    if let Some(kmh) = maxspeed_tag.and_then(parse_maxspeed) {
        return (kmh, Confidence::Tagged);
    }
    let (_, kmh, conf) = DEFAULTS.iter().copied().find(|(c, _, _)| *c == class).unwrap_or((class, 20, Confidence::Default));
    (kmh, conf)
}
