//! `RotationDial` - the free-rotation knob: a rim, snap markers and
//! a needle bound live to a `RotationBackend`.

#[allow(clippy::module_inception)]
pub mod dial;
mod state;

pub use dial::RotationDial;
