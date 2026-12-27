use smearor_commons_contract::DBusPropertyName;

/// The failure modes of parsing a `io.smearor.Rotation1`
/// `property`/`value` pair - either the interface has no property of
/// that name, or the value does not match the property's type.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum InvalidRotationProperty {
    /// `io.smearor.Rotation1` has no property of this name.
    #[error("unknown io.smearor.Rotation1 property '{0}'")]
    UnknownName(String),
    /// The property exists but `value` does not parse into its type.
    #[error("invalid value '{value}' for io.smearor.Rotation1.{property}")]
    InvalidValue {
        /// The rejected property's D-Bus name.
        property: DBusPropertyName<'static>,
        /// The rejected value.
        value: String,
    },
}
