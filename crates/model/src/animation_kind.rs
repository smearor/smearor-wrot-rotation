use crate::unknown_animation_kind::UnknownAnimationKind;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::fmt::Display;
use std::str::FromStr;

/// The animation applied by `RotationWidget::set_rotation_with_animation`.
///
/// The `Display`/`FromStr` pair carries the wire name used by
/// `io.smearor.Rotation1`'s `AnimationKind` and by the
/// `IO_SMEAROR_ROTATION_ANIMATION_KIND` environment variable.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "glib", derive(glib::Enum), enum_type(name = "SmearorWrotAnimationKind"))]
pub enum AnimationKind {
    /// Rotate on the shortest arc while zooming out, holding and
    /// zooming back in - a `RotationZoomAnimation`.
    #[default]
    RotationZoom,
    /// Rotate on the shortest arc without zoom - a `RotationAnimation`.
    Rotation,
}

impl AnimationKind {
    /// Every declared kind - `FromStr`'s lookup table.
    pub const ALL: &'static [Self] = &[Self::RotationZoom, Self::Rotation];
}

impl Display for AnimationKind {
    /// Canonical string form: `"rotation-zoom"` or `"rotation"`.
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
        Self::ALL
            .iter()
            .copied()
            .find(|kind| kind.to_string() == name)
            .ok_or_else(|| UnknownAnimationKind { input: name.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::AnimationKind;
    use std::str::FromStr;

    #[test]
    fn display_and_from_str_round_trip() {
        for kind in AnimationKind::ALL {
            assert_eq!(AnimationKind::from_str(&kind.to_string()), Ok(*kind));
        }
    }

    #[test]
    fn rejects_unknown_names() {
        assert!(AnimationKind::from_str("zoom").is_err());
        assert!(AnimationKind::from_str("").is_err());
    }
}
