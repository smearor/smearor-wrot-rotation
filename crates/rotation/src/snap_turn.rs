//! `SnapTurn` - the quantity bound of [`SnapTurnBackend`](crate::SnapTurnBackend):
//! every value the backend snaps to knows its angle.

use smearor_commons_geometry::EighthTurn;
use smearor_commons_geometry::QuarterTurn;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::SixthTurn;
use smearor_commons_geometry::Turn;
use std::fmt::Debug;

/// A value whose angles `SnapTurnBackend` snaps to - every `*Turn`
/// quantity type of `smearor-commons-geometry` (`QuarterTurn`,
/// `SixthTurn`, `EighthTurn`, ...) and `RotationRad` itself for
/// arbitrary position sets (a clock's five-minute raster, a dial's
/// hundred positions) that name no turn family.
pub trait SnapTurn: Copy + PartialEq + Debug {
    /// The position's angle - snap distance and the
    /// `AllowedRotations` report both read it.
    fn to_rotation_rad(self) -> RotationRad;
}

impl SnapTurn for QuarterTurn {
    fn to_rotation_rad(self) -> RotationRad {
        Turn::to_rotation_rad(self)
    }
}

impl SnapTurn for SixthTurn {
    fn to_rotation_rad(self) -> RotationRad {
        Turn::to_rotation_rad(self)
    }
}

impl SnapTurn for EighthTurn {
    fn to_rotation_rad(self) -> RotationRad {
        Turn::to_rotation_rad(self)
    }
}

impl SnapTurn for RotationRad {
    fn to_rotation_rad(self) -> RotationRad {
        self
    }
}
