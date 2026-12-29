use serde::Deserialize;
use serde::Serialize;
use smearor_commons_contract::DBusPropertyName;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

/// The `io.smearor.Rotation1` properties the serving backend declares -
/// the payload of the `SupportedProperties` meta-property (`as`).
///
/// Built from `caps.supported_properties()` on the serving side and
/// decoded from `GetAll`/`a{sv}` reports on the consumer side; entries
/// are sorted and deduplicated. Read-only meta-information: it has no
/// `IO_SMEAROR_ROTATION_*` variable - the `;`-joined `Display`/
/// `FromStr` form exists for the `from_wire` string codec only.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SupportedProperties(Vec<String>);

impl SupportedProperties {
    /// The sorted, deduplicated list of `names`.
    pub fn from_names(names: impl IntoIterator<Item = DBusPropertyName<'static>>) -> Self {
        let mut names = names.into_iter().map(|name| name.as_str().to_string()).collect::<Vec<_>>();
        names.sort();
        names.dedup();
        Self(names)
    }

    /// The declared property names, sorted.
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }

    /// Consumes the wrapper into the name list.
    pub fn into_vec(self) -> Vec<String> {
        self.0
    }
}

impl From<Vec<String>> for SupportedProperties {
    fn from(mut names: Vec<String>) -> Self {
        names.sort();
        names.dedup();
        Self(names)
    }
}

impl fmt::Display for SupportedProperties {
    /// `Name;Name2` - the wire-string form of the `as` list.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0.join(";"))
    }
}

impl FromStr for SupportedProperties {
    type Err = Infallible;

    /// Parses the `Display` form; empty segments are skipped, an empty
    /// input yields an empty list.
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(raw.split(';').filter(|name| !name.is_empty()).map(str::to_string).collect::<Vec<_>>()))
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for SupportedProperties {
    type Error = zbus::Error;

    /// Decodes the `as` wire form.
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        use smearor_commons_dbus::VariantExt;
        value.strings().map(Self::from).ok_or(zbus::Error::IncorrectType)
    }
}

#[cfg(test)]
mod tests {
    use super::SupportedProperties;
    use crate::property;
    use std::str::FromStr;

    #[test]
    fn from_names_sorts_and_dedups() {
        let names = SupportedProperties::from_names([property::ROTATION, property::FILL, property::ROTATION]);
        assert_eq!(names.as_slice(), &["Fill", "Rotation"]);
    }

    #[test]
    fn display_and_from_str_round_trip() {
        let names = SupportedProperties::from(vec!["Rotation".to_string(), "Fill".to_string()]);
        assert_eq!(names.to_string(), "Fill;Rotation");
        assert_eq!(SupportedProperties::from_str("Fill;Rotation"), Ok(names));
        assert_eq!(SupportedProperties::from_str(""), Ok(SupportedProperties::default()));
    }

    /// The `as` wire form decodes through `TryFrom` - sorted and
    /// deduplicated like `from_names`.
    #[cfg(feature = "zbus")]
    #[test]
    fn try_from_decodes_the_as_wire_form() {
        let variant = zbus::Variant::from(vec!["Rotation", "Fill", "Rotation"]);
        let owned = zbus::OwnedVariant::try_from(variant).expect("owned variant");
        let names = SupportedProperties::try_from(&owned).expect("as decodes");
        assert_eq!(names.as_slice(), &["Fill", "Rotation"]);
        // A non-`as` variant reports `IncorrectType`, not a panic.
        let scalar = zbus::OwnedVariant::try_from(zbus::Variant::from(42_u64)).expect("owned variant");
        assert!(SupportedProperties::try_from(&scalar).is_err());
    }
}
