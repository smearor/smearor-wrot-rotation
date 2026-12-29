use crate::AllowedRotations;
use crate::RotationMode;
use crate::RotationProperty;
use serde::Deserialize;
use serde::Serialize;

/// The read-only live mirror of `io.smearor.Rotation1` - filled from
/// `GetAll`/`PropertiesChanged` so consumers see the declared backend
/// surface without a second probe.
///
/// [`RotationConfig`](crate::RotationConfig) carries the writable
/// desired state; this report carries the meta-information the live
/// backend publishes. The split keeps profiles and spawn configs free
/// of runtime state they cannot own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[must_use]
pub struct RotationReport {
    /// `SupportedProperties` - the `io.smearor.Rotation1` properties
    /// the backend declares; empty until reported.
    pub supported_properties: Vec<String>,
    /// `RotationMode` - the rotation vocabulary the backend honors;
    /// `None` until reported.
    pub rotation_mode: Option<RotationMode>,
    /// `AllowedRotations` - the positions a `steps`-mode backend
    /// honors; empty until reported.
    pub allowed_rotations: AllowedRotations,
    /// `PreferredRotations` - the soft snap targets a `free`-mode
    /// backend suggests; empty until reported.
    pub preferred_rotations: AllowedRotations,
}

impl RotationReport {
    /// Applies one read-only `io.smearor.Rotation1` property. Writable
    /// variants are desired state and ignored here; they belong to
    /// [`RotationConfig::apply`](crate::RotationConfig::apply).
    pub fn apply(&mut self, property: RotationProperty) {
        match property {
            RotationProperty::SupportedProperties(names) => self.supported_properties = names.into_vec(),
            RotationProperty::RotationMode(mode) => self.rotation_mode = Some(mode),
            RotationProperty::AllowedRotations(angles) => self.allowed_rotations = angles,
            RotationProperty::PreferredRotations(angles) => self.preferred_rotations = angles,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SupportedProperties;

    /// `apply` fills only the mirrored live fields.
    #[test]
    fn test_apply() {
        let mut report = RotationReport::default();
        report.apply(RotationProperty::SupportedProperties(SupportedProperties::from(vec![
            "Rotation".to_string(),
            "Fill".to_string(),
        ])));
        assert_eq!(report.supported_properties, vec!["Fill", "Rotation"]);
        report.apply(RotationProperty::Rotation(90.0));
        assert_eq!(report.supported_properties, vec!["Fill", "Rotation"]);
    }
}
