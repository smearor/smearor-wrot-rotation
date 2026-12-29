use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::RotationRad;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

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
    /// The declared positions.
    pub fn as_slice(&self) -> &[RotationRad] {
        &self.0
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
