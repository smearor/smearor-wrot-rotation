use crate::unknown_animation_kind::UnknownAnimationKind;
use std::fmt;
use std::fmt::Display;
use std::str::FromStr;

/// The animation applied by
/// [`RotationWidget::set_rotation_with_animation`](crate::RotationWidget::set_rotation_with_animation).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, glib::Enum)]
#[enum_type(name = "SmearorWrotAnimationKind")]
pub enum AnimationKind {
    /// Rotate on the shortest arc while zooming out, holding and
    /// zooming back in - a `RotationZoomAnimation`.
    #[default]
    RotationZoom,
    /// Rotate on the shortest arc without zoom - a
    /// `RotationAnimation`.
    Rotation,
}

impl Display for AnimationKind {
    /// Canonical string form: `"rotation-zoom"` or `"rotation"` - the
    /// wire name used by `io.smearor.Rotation1`'s `AnimationKind`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::RotationZoom => "rotation-zoom",
            Self::Rotation => "rotation",
        })
    }
}

impl FromStr for AnimationKind {
    type Err = UnknownAnimationKind;

    /// Parses [`AnimationKind`]'s `Display` form.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "rotation-zoom" => Ok(Self::RotationZoom),
            "rotation" => Ok(Self::Rotation),
            other => Err(UnknownAnimationKind { input: other.to_string() }),
        }
    }
}
