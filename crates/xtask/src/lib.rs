//! xtask: tooling and the workspace invariant checks (ARCHITECTURE section 8 items marked [test]).
//! The checks live in `tests/it`; the helpers they share live here. Owner unit: md-skeleton.

pub mod lock;
pub mod manifest;
pub mod modules;
pub mod source;
pub mod workspace;
