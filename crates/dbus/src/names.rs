//! Well-known names of the `io.smearor.Rotation1` D-Bus contract.

/// D-Bus interface every smearor-integrated application implements.
pub const INTERFACE_NAME: &str = "io.smearor.Rotation1";

/// Object path the interface is served at, below the application's own
/// well-known bus name.
pub const OBJECT_PATH: &str = "/io/smearor/Rotation";

/// Environment variable the process manager injects at spawn, carrying the
/// initial rotation in degrees (`PROCESS_MANAGER_ROTATION=90`).
pub const ENV_ROTATION: &str = "PROCESS_MANAGER_ROTATION";

/// `org.freedesktop.DBus.Error.InvalidArgs` - returned when a method call's
/// parameters don't match the interface signature.
pub(crate) const ERROR_INVALID_ARGS: &str = "org.freedesktop.DBus.Error.InvalidArgs";

/// `org.freedesktop.DBus.Error.UnknownMethod` - returned for method names
/// the interface does not declare.
pub(crate) const ERROR_UNKNOWN_METHOD: &str = "org.freedesktop.DBus.Error.UnknownMethod";

/// The standard `org.freedesktop.DBus.Properties` interface - source of the
/// `PropertiesChanged` signal emitted alongside `RotationChanged`.
pub(crate) const PROPERTIES_INTERFACE: &str = "org.freedesktop.DBus.Properties";

/// The introspection XML of `io.smearor.Rotation1`.
pub(crate) const INTERFACE_XML: &str = include_str!("io.smearor.Rotation1.xml");

#[cfg(test)]
mod tests {
    use super::INTERFACE_NAME;
    use super::INTERFACE_XML;
    use gtk4::gio::DBusNodeInfo;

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
}
