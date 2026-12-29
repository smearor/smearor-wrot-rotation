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

/// Signal declared by `io.smearor.Rotation1`, emitted when the rotation
/// settles (see `SIGNAL_SETTLE_DELAY`).
pub(crate) const SIGNAL_ROTATION_CHANGED: &str = "RotationChanged";

/// The introspection XML of `io.smearor.Rotation1` - the canonical
/// document [`RotationCapabilities::interface_xml`] restricts per
/// backend.
pub(crate) const INTERFACE_XML: &str = include_str!("io.smearor.Rotation1.xml");

#[cfg(test)]
mod tests {
    use super::INTERFACE_NAME;
    use super::INTERFACE_XML;
    use crate::method::RotationMethod;
    use crate::property::RotationProperty;
    use gtk4::gio::DBusNodeInfo;
    use smearor_commons_contract::ContractCapabilities;
    use smearor_rotation_model::RotationCapabilities;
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
            assert!(interface.lookup_property(name.as_str()).is_some(), "missing property {name}");
            let methods: &[String] = if property.is_writable() {
                &[format!("Set{name}"), format!("Get{name}")]
            } else {
                &[format!("Get{name}")]
            };
            for method in methods {
                assert!(interface.lookup_method(method).is_some(), "missing method {method}");
            }
        }
        // And the other direction: the declared names the service will
        // actually see must parse.
        for method in ["SetRotation", "GetRotation", "RotateBy", "SetFill", "GetFillStrategy"] {
            assert!(RotationMethod::from_str(method).is_ok(), "declared method {method} does not parse");
        }
    }

    #[test]
    fn interface_xml_is_canonical_for_all_capabilities() {
        assert_eq!(&*RotationCapabilities::ALL.interface_xml(INTERFACE_XML), INTERFACE_XML);
    }

    #[test]
    fn filtered_xml_drops_unsupported_members() {
        let xml = (RotationCapabilities::ROTATION | RotationCapabilities::GESTURE_ROTATION).interface_xml(INTERFACE_XML);
        let node = DBusNodeInfo::for_xml(&xml).expect("filtered XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Rotation1 must exist");
        assert!(interface.lookup_property("Rotation").is_some());
        assert!(interface.lookup_property("GestureRotation").is_some());
        assert!(interface.lookup_method("SetRotation").is_some());
        assert!(interface.lookup_method("GetGestureRotation").is_some());
        assert!(interface.lookup_method("RotateBy").is_some());
        assert!(interface.lookup_signal("RotationChanged").is_some());
        for dropped in ["Fill", "FillStrategy", "AnimationSpeedMs", "InputRegion"] {
            assert!(interface.lookup_property(dropped).is_none(), "{dropped} should be filtered");
            assert!(interface.lookup_method(&format!("Set{dropped}")).is_none());
            assert!(interface.lookup_method(&format!("Get{dropped}")).is_none());
        }
        // The read-only report properties are always declared -
        // meta-information, not capability-gated surface.
        for name in ["SupportedProperties", "RotationMode", "AllowedRotations", "PreferredRotations"] {
            assert!(interface.lookup_property(name).is_some(), "{name} is always declared");
            assert!(interface.lookup_method(&format!("Get{name}")).is_some());
            assert!(interface.lookup_method(&format!("Set{name}")).is_none());
        }
        // Dropped members must not leave orphaned annotations behind:
        // `Rotation`, `GestureRotation` and the four always-declared
        // report properties keep theirs.
        assert_eq!(xml.matches("EmitsChangedSignal").count(), 6);
    }
}
