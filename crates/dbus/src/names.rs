//! Well-known names of the `io.smearor.Rotation1` D-Bus contract.

/// D-Bus interface every smearor-integrated application implements.
pub const INTERFACE_NAME: &str = "io.smearor.Rotation1";

/// Object path the interface is served at, below the application's own
/// well-known bus name.
pub const OBJECT_PATH: &str = "/io/smearor/Rotation";

/// Prefix shared by all `io.smearor.Rotation1` environment variables -
/// the interface name uppercased. One variable per property; see
/// `io.smearor.Rotation1.xml` for the property names.
pub const ENV_PREFIX: &str = "IO_SMEAROR_ROTATION";

/// Environment variable the process manager injects at spawn, carrying the
/// initial rotation in degrees (`IO_SMEAROR_ROTATION_ROTATION=90`).
pub const ENV_ROTATION: &str = "IO_SMEAROR_ROTATION_ROTATION";

/// `org.freedesktop.DBus.Error.InvalidArgs` - returned when a method call's
/// parameters don't match the interface signature.
pub(crate) const ERROR_INVALID_ARGS: &str = "org.freedesktop.DBus.Error.InvalidArgs";

/// `org.freedesktop.DBus.Error.UnknownMethod` - returned for method names
/// the interface does not declare.
pub(crate) const ERROR_UNKNOWN_METHOD: &str = "org.freedesktop.DBus.Error.UnknownMethod";

/// The standard `org.freedesktop.DBus.Properties` interface - source of the
/// `PropertiesChanged` signal emitted alongside `RotationChanged`.
pub(crate) const PROPERTIES_INTERFACE: &str = "org.freedesktop.DBus.Properties";

/// Signal declared by `io.smearor.Rotation1`, emitted when the rotation
/// settles (see `SIGNAL_SETTLE_DELAY`).
pub(crate) const SIGNAL_ROTATION_CHANGED: &str = "RotationChanged";

/// `org.freedesktop.DBus.Properties.PropertiesChanged` - emitted on the
/// [`PROPERTIES_INTERFACE`] carrying every property changed inside the
/// settle window.
pub(crate) const SIGNAL_PROPERTIES_CHANGED: &str = "PropertiesChanged";

/// The introspection XML of `io.smearor.Rotation1`.
pub(crate) const INTERFACE_XML: &str = include_str!("io.smearor.Rotation1.xml");

#[cfg(test)]
mod tests {
    use super::INTERFACE_NAME;
    use super::INTERFACE_XML;
    use crate::method::RotationMethod;
    use crate::property::RotationProperty;
    use gtk4::gio::DBusNodeInfo;
    use std::str::FromStr;

    #[test]
    fn interface_xml_parses_and_contains_rotation1() {
        let node = DBusNodeInfo::for_xml(INTERFACE_XML).expect("interface XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Rotation1 must exist");
        assert_eq!(interface.name(), INTERFACE_NAME);
        for method in ["SetRotation", "RotateBy", "GetRotation"] {
            assert!(interface.lookup_method(method).is_some(), "missing method {method}");
        }
        assert!(interface.lookup_property("Rotation").is_some());
        assert!(interface.lookup_signal("RotationChanged").is_some());
    }

    /// Guards the XML <-> enum contract: every property must be declared
    /// together with its `Set`/`Get` method pair (the `Set`/`Get` names
    /// parse by construction once the property parses). gio exposes only
    /// `lookup_*`, so the check walks the enum side.
    #[test]
    fn declared_names_match_the_dispatch_enums() {
        let node = DBusNodeInfo::for_xml(INTERFACE_XML).expect("interface XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Rotation1 must exist");
        assert!(interface.lookup_method("RotateBy").is_some());
        for property in RotationProperty::ALL {
            let name = property.dbus_name();
            assert!(interface.lookup_property(name).is_some(), "missing property {name}");
            for method in [format!("Set{name}"), format!("Get{name}")] {
                assert!(interface.lookup_method(&method).is_some(), "missing method {method}");
            }
        }
        // And the other direction: the declared names the service will
        // actually see must parse.
        for method in ["SetRotation", "GetRotation", "RotateBy", "SetFill", "GetFillStrategy"] {
            assert!(RotationMethod::from_str(method).is_ok(), "declared method {method} does not parse");
        }
    }
}
