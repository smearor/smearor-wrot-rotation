use crate::UnknownRotationMode;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::fmt::Display;
use std::str::FromStr;

/// The rotation vocabulary a backend honors - the payload of the
/// read-only `io.smearor.Rotation1` `RotationMode` property.
///
/// `Free` is the default every existing backend reports: any angle is
/// writable. `Steps` restricts `set_rotation` to the positions
/// `AllowedRotations` lists (an empty list means fixed - no rotation
/// at all). `None` reports a readable-but-unwritable orientation.
///
/// The `Display`/`FromStr` pair carries the wire name used by
/// `io.smearor.Rotation1`'s `RotationMode` (`"none"`, `"steps"` or
/// `"free"`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum), graphql(rename_items = "lowercase"))]
#[cfg_attr(feature = "glib", derive(glib::Enum), enum_type(name = "SmearorWrotRotationMode"))]
pub enum RotationMode {
    /// No rotation - the backend reports its (fixed) orientation
    /// read-only.
    #[serde(alias = "None", alias = "NONE")]
    None,
    /// `set_rotation` snaps to the positions `AllowedRotations` lists;
    /// an empty list means fixed.
    #[serde(alias = "Steps", alias = "STEPS")]
    Steps,
    /// Any angle is writable - the de-facto behavior of every backend
    /// before the vocabulary existed.
    #[serde(alias = "Free", alias = "FREE")]
    #[default]
    Free,
}

impl RotationMode {
    /// Every declared mode - `FromStr`'s lookup table.
    pub const ALL: &'static [Self] = &[Self::None, Self::Steps, Self::Free];
}

impl Display for RotationMode {
    /// Canonical string form: `"none"`, `"steps"` or `"free"`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::None => "none",
            Self::Steps => "steps",
            Self::Free => "free",
        })
    }
}

impl FromStr for RotationMode {
    type Err = UnknownRotationMode;

    /// Parses [`RotationMode`]'s `Display` form.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|mode| mode.to_string() == name)
            .ok_or_else(|| UnknownRotationMode { input: name.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::RotationMode;
    use std::str::FromStr;

    #[test]
    fn display_and_from_str_round_trip() {
        for mode in RotationMode::ALL {
            assert_eq!(RotationMode::from_str(&mode.to_string()), Ok(*mode));
        }
    }

    #[test]
    fn rejects_unknown_names() {
        assert!(RotationMode::from_str("quarter").is_err());
        assert!(RotationMode::from_str("").is_err());
    }
}
