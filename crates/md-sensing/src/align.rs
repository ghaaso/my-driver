//! Owner unit: md-sensing-detect
//! Module `align` of md-sensing: phone-to-car alignment. From a still period (gravity) and a straight acceleration (forward) it
//! builds the rotation that turns raw phone-axis samples into car-axis longitudinal and lateral milli-g. Pure; raw samples are never kept.

use crate::ports::MotionSample;
use md_types::time::Timestamp;

/// Gravity magnitude accepted from a still phone, in milli-g.
const GRAVITY_MIN_MG: f64 = 800.0;
const GRAVITY_MAX_MG: f64 = 1_200.0;
/// A forward-acceleration period must push at least this hard (horizontal, milli-g) to give a direction.
const FORWARD_MIN_MG: f64 = 50.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AlignError {
    #[error("no samples to align from")]
    NoSamples,
    #[error("the still samples do not read as 1 g (the phone moved or the sensor is off)")]
    NotStill,
    #[error("the acceleration period is too weak or too vertical to give a forward direction")]
    NoForward,
}

/// One sample in car axes. Positive longitudinal is forward acceleration, negative is braking; positive lateral is to the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarMotion {
    pub at: Timestamp,
    pub longitudinal_mg: i32,
    pub lateral_mg: i32,
}

type V = [f64; 3];

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}

fn scale(a: V, k: f64) -> V {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn vec(s: &MotionSample) -> V {
    [f64::from(s.x_mg), f64::from(s.y_mg), f64::from(s.z_mg)]
}

fn mean(samples: &[MotionSample]) -> Option<V> {
    if samples.is_empty() {
        return None;
    }
    let sum = samples.iter().map(vec).fold([0.0; 3], |acc, v| [acc[0] + v[0], acc[1] + v[1], acc[2] + v[2]]);
    // shortcut: sample counts are far below 2^52, the cast is exact; no upgrade needed.
    #[allow(clippy::cast_precision_loss)]
    let n = samples.len() as f64;
    Some(scale(sum, 1.0 / n))
}

/// Phone-to-car rotation: unit vectors of "up", "forward" and "left" in phone axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Alignment {
    up: V,
    forward: V,
    left: V,
}

impl Alignment {
    /// `still`: samples while the car stands (gravity only). `accelerating`: samples during a straight forward acceleration
    /// (the caller picks the period from GPS speed rising with no turn). Both are used once and not kept.
    pub fn estimate(still: &[MotionSample], accelerating: &[MotionSample]) -> Result<Self, AlignError> {
        let g = mean(still).ok_or(AlignError::NoSamples)?;
        let a = mean(accelerating).ok_or(AlignError::NoSamples)?;
        let g_len = norm(g);
        if !(GRAVITY_MIN_MG..=GRAVITY_MAX_MG).contains(&g_len) {
            return Err(AlignError::NotStill);
        }
        let up = scale(g, 1.0 / g_len);
        // Remove gravity, then the vertical part: what is left is the horizontal push, which points forward.
        let linear = sub(a, g);
        let horizontal = sub(linear, scale(up, dot(linear, up)));
        let h_len = norm(horizontal);
        if h_len < FORWARD_MIN_MG {
            return Err(AlignError::NoForward);
        }
        let forward = scale(horizontal, 1.0 / h_len);
        // Gravity reads +up in phone axes; forward x up is to the left of a car whose up and forward are these.
        let left = cross(up, forward);
        Ok(Self { up, forward, left })
    }

    /// Car-axis longitudinal and lateral milli-g of one raw sample (gravity removed by projecting off "up").
    pub fn project(&self, s: &MotionSample) -> CarMotion {
        let v = vec(s);
        // shortcut: rounds to the nearest milli-g, values are bounded by sensor range (a few thousand mg).
        #[allow(clippy::cast_possible_truncation)]
        let r = |x: f64| x.round() as i32;
        CarMotion { at: s.at, longitudinal_mg: r(dot(v, self.forward)), lateral_mg: r(dot(v, self.left)) }
    }

    /// Vertical milli-g (including gravity), for a caller that wants bump rejection.
    pub fn vertical_mg(&self, s: &MotionSample) -> i32 {
        #[allow(clippy::cast_possible_truncation)]
        let v = dot(vec(s), self.up).round() as i32;
        v
    }
}
