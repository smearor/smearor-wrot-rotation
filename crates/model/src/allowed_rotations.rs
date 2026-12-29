use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Turn;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

/// The membership tolerance of [`AllowedRotations::contains`] - the
/// epsilon the rotation backends compare positions with.
const MEMBERSHIP_EPSILON: f64 = 0.0001;

/// The rotation positions a `steps`-mode backend honors - the payload
/// of the read-only `io.smearor.Rotation1` `AllowedRotations`
/// property (`ad`, degrees on the wire like `Rotation`).
///
/// Angles are stored as [`RotationRad`] (the backend-side unit);
/// the wire and string forms carry degrees, matching `Rotation`'s `d`
/// signature. An empty list is meaningful in both directions: under
/// `steps` it reports a fixed orientation, and backends in `free` or
/// `none` mode leave it empty because the list carries no information
/// there.
///
/// Read-only meta-information: it has no `IO_SMEAROR_ROTATION_*`
/// variable - the `;`-joined `Display`/`FromStr` form exists for the
/// `from_wire` string codec only.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AllowedRotations(Vec<RotationRad>);

impl AllowedRotations {
    /// Every position of a [`Turn`] family - `QuarterTurn` for
    /// table-side picks, `SixthTurn` for hexagonal snaps; the family
    /// carries which angles its positions mean, not the caller.
    pub fn of<T: Turn>() -> Self {
        T::ALL.iter().map(|turn| turn.to_rotation_rad()).collect()
    }

    /// A subset of a [`Turn`] family's positions - `[Deg0, Deg90]`
    /// for landscape/portrait orientation picks.
    pub fn of_subset<T: Turn>(turns: &[T]) -> Self {
        turns.iter().map(|turn| turn.to_rotation_rad()).collect()
    }

    /// The declared positions.
    pub fn as_slice(&self) -> &[RotationRad] {
        &self.0
    }

    /// Whether the vocabulary declares no positions - a fixed
    /// orientation under `steps`, an empty report elsewhere.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The index of the vocabulary position `rotation` is circularly
    /// closest to - `None` for an empty vocabulary, ties go to the
    /// earlier entry. The one snap-distance definition every `steps`
    /// backend and view snap delegates to.
    pub fn nearest_index(&self, rotation: RotationRad) -> Option<usize> {
        self.0
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                rotation
                    .signed_delta_to(**a)
                    .abs()
                    .as_f64()
                    .total_cmp(&rotation.signed_delta_to(**b).abs().as_f64())
            })
            .map(|(index, _)| index)
    }

    /// The vocabulary position `rotation` is circularly closest to -
    /// `None` for an empty vocabulary.
    pub fn nearest(&self, rotation: RotationRad) -> Option<RotationRad> {
        self.nearest_index(rotation).map(|index| self.0[index])
    }

    /// Whether `rotation` is a vocabulary position - within the
    /// [`MEMBERSHIP_EPSILON`] degree tolerance.
    pub fn contains(&self, rotation: RotationRad) -> bool {
        self.nearest(rotation)
            .is_some_and(|position| rotation.signed_delta_to(position).abs() < RotationRad::from_degrees(MEMBERSHIP_EPSILON))
    }

    /// The positions in degrees - the `ad` wire form.
    pub fn to_degrees_vec(&self) -> Vec<f64> {
        self.0.iter().map(|angle| angle.to_degrees()).collect()
    }

    /// Consumes the wrapper into the angle list.
    pub fn into_vec(self) -> Vec<RotationRad> {
        self.0
    }
}

impl From<Vec<RotationRad>> for AllowedRotations {
    fn from(angles: Vec<RotationRad>) -> Self {
        Self(angles)
    }
}

impl From<&[RotationRad]> for AllowedRotations {
    fn from(angles: &[RotationRad]) -> Self {
        Self(angles.to_vec())
    }
}

impl<const N: usize> From<&[RotationRad; N]> for AllowedRotations {
    fn from(angles: &[RotationRad; N]) -> Self {
        Self(angles.to_vec())
    }
}

impl FromIterator<RotationRad> for AllowedRotations {
    fn from_iter<T: IntoIterator<Item = RotationRad>>(angles: T) -> Self {
        Self(angles.into_iter().collect())
    }
}

impl fmt::Display for AllowedRotations {
    /// `0;90` - the `;`-joined degree list (the wire-string form of the
    /// `ad` list).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let joined = self.0.iter().map(|angle| angle.to_degrees().to_string()).collect::<Vec<_>>().join(";");
        formatter.write_str(&joined)
    }
}

impl FromStr for AllowedRotations {
    type Err = Infallible;

    /// Parses the `Display` form - `;`-separated degrees; segments
    /// that are empty or not a number are skipped, an empty input
    /// yields an empty list.
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            raw.split(';')
                .filter_map(|angle| angle.trim().parse::<f64>().ok())
                .map(RotationRad::from_degrees)
                .collect(),
        ))
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for AllowedRotations {
    type Error = zbus::Error;

    /// Decodes the `ad` wire form (degrees).
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        use smearor_commons_dbus::VariantExt;
        value
            .values::<f64>()
            .map(|degrees| Self(degrees.into_iter().map(RotationRad::from_degrees).collect()))
            .ok_or(zbus::Error::IncorrectType)
    }
}

#[cfg(test)]
mod tests {
    use super::AllowedRotations;
    use smearor_commons_geometry::QuarterTurn;
    use smearor_commons_geometry::RotationRad;
    use std::str::FromStr;

    #[test]
    fn display_and_from_str_round_trip() {
        let angles = AllowedRotations::from(vec![RotationRad::from_degrees(0.0), RotationRad::from_degrees(90.0)]);
        assert_eq!(angles.to_string(), "0;90");
        assert_eq!(AllowedRotations::from_str("0;90"), Ok(angles));
        assert_eq!(AllowedRotations::from_str(""), Ok(AllowedRotations::default()));
        assert_eq!(AllowedRotations::from_str("0;north;180"), Ok(angles_at(&[0.0, 180.0])));
    }

    #[test]
    fn to_degrees_vec_carries_the_wire_form() {
        let angles = angles_at(&[0.0, 90.0, 180.0]);
        assert_eq!(angles.to_degrees_vec(), vec![0.0, 90.0, 180.0]);
    }

    fn angles_at(degrees: &[f64]) -> AllowedRotations {
        degrees.iter().copied().map(RotationRad::from_degrees).collect()
    }

    /// `of`/`of_subset` derive the vocabulary from a `Turn` family.
    #[test]
    fn turn_families_supply_the_vocabulary() {
        assert_eq!(AllowedRotations::of::<QuarterTurn>().to_degrees_vec(), vec![0.0, 90.0, 180.0, 270.0]);
        assert_eq!(AllowedRotations::of_subset(&[QuarterTurn::Deg0, QuarterTurn::Deg90]).to_degrees_vec(), vec![0.0, 90.0]);
    }

    /// `nearest` picks the circularly closest position, ties go to
    /// the earlier entry, an empty vocabulary yields `None`.
    #[test]
    fn nearest_snaps_by_circular_distance() {
        let angles = angles_at(&[0.0, 90.0]);
        assert_eq!(angles.nearest(RotationRad::from_degrees(200.0)), Some(RotationRad::from_degrees(90.0)));
        assert_eq!(angles.nearest(RotationRad::from_degrees(300.0)), Some(RotationRad::from_degrees(0.0)));
        // 45 degrees is equidistant - the earlier entry wins.
        assert_eq!(angles.nearest(RotationRad::from_degrees(45.0)), Some(RotationRad::from_degrees(0.0)));
        assert_eq!(AllowedRotations::default().nearest(RotationRad::from_degrees(45.0)), None);
    }

    /// `contains` accepts positions within the epsilon and rejects
    /// off-vocabulary angles - also across the wrap-around.
    #[test]
    fn contains_checks_membership_within_epsilon() {
        let angles = angles_at(&[0.0, 90.0]);
        assert!(angles.contains(RotationRad::from_degrees(90.0)));
        assert!(angles.contains(RotationRad::from_degrees(360.0)));
        assert!(angles.contains(RotationRad::from_degrees(90.00005)));
        assert!(!angles.contains(RotationRad::from_degrees(45.0)));
        assert!(!AllowedRotations::default().contains(RotationRad::from_degrees(0.0)));
    }

    /// The `ad` wire form decodes through `TryFrom` (degrees).
    #[cfg(feature = "zbus")]
    #[test]
    fn try_from_decodes_the_ad_wire_form() {
        let variant = zbus::Variant::from(vec![0.0_f64, 90.0]);
        let owned = zbus::OwnedVariant::try_from(variant).expect("owned variant");
        let angles = AllowedRotations::try_from(&owned).expect("ad decodes");
        assert_eq!(angles.as_slice(), &[RotationRad::from_degrees(0.0), RotationRad::from_degrees(90.0)]);
        // A non-`ad` variant reports `IncorrectType`, not a panic.
        let scalar = zbus::OwnedVariant::try_from(zbus::Variant::from("free")).expect("owned variant");
        assert!(AllowedRotations::try_from(&scalar).is_err());
    }
}
