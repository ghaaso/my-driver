//! Owner unit: md-c-ports
//! Module `testkit` of md-face (feature `testkit`, additive): in-memory fakes of `FaceMatcher` and `CameraFrames` with contract functions.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A scripted queue: the test pushes readings, the port pops them.
#[derive(Debug)]
pub struct Scripted<T>(Mutex<VecDeque<T>>);

impl<T> Default for Scripted<T> {
    fn default() -> Self {
        Self(Mutex::new(VecDeque::new()))
    }
}

impl<T> Scripted<T> {
    pub fn push(&self, item: T) {
        lock(&self.0).push_back(item);
    }

    pub fn pop(&self) -> Option<T> {
        lock(&self.0).pop_front()
    }
}

use crate::ports::*;

macro_rules! scripted_fake {
    ($fake:ident, $item:ty, $trait:ident, $err:ty, $method:ident) => {
        #[derive(Debug, Default)]
        pub struct $fake(pub Scripted<$item>);

        impl $trait for $fake {
            fn $method(&self) -> Result<Option<$item>, $err> {
                Ok(self.0.pop())
            }
        }
    };
}

scripted_fake!(FakeCameraFrames, Frame, CameraFrames, CameraFramesError, next_frame);

/// Scores 1000 for equal embeddings and 0 otherwise; an empty embedding is refused.
#[derive(Debug, Default)]
pub struct FakeFaceMatcher;

impl FaceMatcher for FakeFaceMatcher {
    fn score(&self, probe: &[u8], reference: &[u8]) -> Result<u16, FaceMatcherError> {
        if probe.is_empty() || reference.is_empty() {
            return Err(FaceMatcherError::Refused("empty embedding".into()));
        }
        Ok(if probe == reference { 1000 } else { 0 })
    }
}

pub fn contract_face_matcher<M: FaceMatcher>(matcher: &M) {
    assert_eq!(matcher.score(b"a", b"a"), Ok(1000));
    assert_eq!(matcher.score(b"a", b"b"), Ok(0));
    assert!(matches!(matcher.score(b"", b"a"), Err(FaceMatcherError::Refused(_))));
}

pub fn contract_camera_frames<S: CameraFrames>(src: &S, feed: impl Fn(Frame), frame: Frame) {
    assert_eq!(src.next_frame(), Ok(None));
    feed(frame.clone());
    assert_eq!(src.next_frame(), Ok(Some(frame)));
    assert_eq!(src.next_frame(), Ok(None));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fakes_pass_their_contracts() {
        contract_face_matcher(&FakeFaceMatcher);
        let cam = FakeCameraFrames::default();
        contract_camera_frames(&cam, |f| cam.0.push(f), Frame { width: 1, height: 1, pixels: vec![0] });
    }
}
