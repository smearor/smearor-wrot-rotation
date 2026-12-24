use crate::unknown_fill_strategy::UnknownFillStrategy;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::fmt::Display;
use std::str::FromStr;

/// How the `fill` allocation resolves rotation angles where the exact
/// `unrotated_bounds` solve is infeasible: the bounding-box aspect a
/// rotated rectangle can produce is bounded by `tan θ`/`cot θ`, so a
/// viewport aspect outside that range admits no rect whose rotated
/// bounds exactly equal the allocation.
///
/// The `Display`/`FromStr` pair carries the wire name used by
/// `io.smearor.Rotation1`'s `FillStrategy` and by the
/// `IO_SMEAROR_ROTATION_FILL_STRATEGY` environment variable.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "glib", derive(glib::Enum), enum_type(name = "SmearorWrotFillStrategy"))]
pub enum FillStrategy {
    /// Aspect-preserving inscribed fit: the child keeps its natural
    /// aspect and shrinks to the largest rect whose rotated bounds fit
    /// inside the allocation (`unrotated_fit`). Letterboxes inside the
    /// infeasible band - the original `fill` fallback behavior.
    #[default]
    Fit,
    /// Aspect-preserving cover: the child keeps its natural aspect and
    /// grows to the smallest rect whose rotated bounds contain the
    /// allocation - the `max`-sided counterpart of `unrotated_fit`.
    /// Covers without collapsing, but snaps at the band edge and
    /// overhangs the allocation on one axis.
    Cover,
    /// Aspect-clamped cover: the child aspect follows the exact solve's
    /// aspect clamped to a bounded range around its natural aspect.
    /// Covering with the exact aspect reproduces the exact solve
    /// wherever it is feasible, so the allocation stays continuous
    /// across the whole rotation - the child morphs bar-to-square-to-bar
    /// instead of jumping. Always covers the allocation.
    Clamp,
}

impl FillStrategy {
    /// Every declared strategy - `FromStr`'s lookup table.
    pub const ALL: &'static [Self] = &[Self::Fit, Self::Cover, Self::Clamp];
}

impl Display for FillStrategy {
    /// Canonical string form: `"fit"`, `"cover"` or `"clamp"`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Fit => "fit",
            Self::Cover => "cover",
            Self::Clamp => "clamp",
        })
    }
}

impl FromStr for FillStrategy {
    type Err = UnknownFillStrategy;

    /// Parses [`FillStrategy`]'s `Display` form.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|strategy| strategy.to_string() == name)
            .ok_or_else(|| UnknownFillStrategy { input: name.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::FillStrategy;
    use std::str::FromStr;

    #[test]
    fn display_and_from_str_round_trip() {
        for strategy in FillStrategy::ALL {
            assert_eq!(FillStrategy::from_str(&strategy.to_string()), Ok(*strategy));
        }
    }

    #[test]
    fn rejects_unknown_names() {
        assert!(FillStrategy::from_str("stretch").is_err());
        assert!(FillStrategy::from_str("").is_err());
    }
}
