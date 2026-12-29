use crate::property;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::DBusPropertyName;

/// Bitflags over the twelve writable `io.smearor.Rotation1`
/// properties - which of them a `RotationBackend` honors. The four
/// read-only report properties (`SupportedProperties`, `RotationMode`,
/// `AllowedRotations`, `PreferredRotations`) need no flag: every
/// backend serves them.
///
/// `RotationCapabilities::ROTATION` is the minimal surface every
/// backend answers (a bare rotatable object); `RotationCapabilities::ALL`
/// is the `RotationWidget` path. The flag algebra, the
/// `SupportedProperties` listing and the introspection filter ride on
/// [`ContractCapabilities`] - this type contributes the flag constants
/// and the member tables.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct RotationCapabilities(u16);

impl RotationCapabilities {
    /// `Rotation` (d) - the minimal surface every backend honors.
    pub const ROTATION: Self = Self(1 << 0);
    /// `Fill` (b) - grow the child to fill the rotated allocation.
    pub const FILL: Self = Self(1 << 1);
    /// `FillStrategy` (s) - how the child scales into the allocation.
    pub const FILL_STRATEGY: Self = Self(1 << 2);
    /// `NaturalChildSize` (b) - measure the child at its natural size.
    pub const NATURAL_CHILD_SIZE: Self = Self(1 << 3);
    /// `MeasureRotatedBounds` (b) - report rotated bounds to the layout.
    pub const MEASURE_ROTATED_BOUNDS: Self = Self(1 << 4);
    /// `GestureRotation` (b) - enable touch rotation gestures.
    pub const GESTURE_ROTATION: Self = Self(1 << 5);
    /// `Animations` (b) - animate rotation transitions.
    pub const ANIMATIONS: Self = Self(1 << 6);
    /// `AnimationSpeedMs` (t) - transition duration in milliseconds.
    pub const ANIMATION_SPEED: Self = Self(1 << 7);
    /// `AnimationOvershoot` (d) - overshoot factor of the spring.
    pub const ANIMATION_OVERSHOOT: Self = Self(1 << 8);
    /// `AnimationZoom` (d) - zoom-out scale during animated rotations.
    pub const ANIMATION_ZOOM: Self = Self(1 << 9);
    /// `AnimationKind` (s) - which transition animation runs.
    pub const ANIMATION_KIND: Self = Self(1 << 10);
    /// `InputRegion` (b) - rotate the input region along with the view.
    pub const INPUT_REGION: Self = Self(1 << 11);

    /// Every contract property - the `RotationWidget` path.
    pub const ALL: Self = Self((1 << 12) - 1);

    /// `(flag, D-Bus name)` pairs in `io.smearor.Rotation1` declaration
    /// order - `supported_properties`' lookup table.
    const PROPERTY_FLAGS: [(Self, DBusPropertyName<'static>); 12] = [
        (Self::ROTATION, property::ROTATION),
        (Self::FILL, property::FILL),
        (Self::FILL_STRATEGY, property::FILL_STRATEGY),
        (Self::NATURAL_CHILD_SIZE, property::NATURAL_CHILD_SIZE),
        (Self::MEASURE_ROTATED_BOUNDS, property::MEASURE_ROTATED_BOUNDS),
        (Self::GESTURE_ROTATION, property::GESTURE_ROTATION),
        (Self::ANIMATIONS, property::ANIMATIONS),
        (Self::ANIMATION_SPEED, property::ANIMATION_SPEED_MS),
        (Self::ANIMATION_OVERSHOOT, property::ANIMATION_OVERSHOOT),
        (Self::ANIMATION_ZOOM, property::ANIMATION_ZOOM),
        (Self::ANIMATION_KIND, property::ANIMATION_KIND),
        (Self::INPUT_REGION, property::INPUT_REGION),
    ];

    /// `RotateBy` follows `ROTATION` - the one method outside the
    /// `Set`/`Get` convention.
    const METHOD_FLAGS: [(Self, &'static str); 1] = [(Self::ROTATION, "RotateBy")];

    /// `self | other` as a `const fn` - for `const` flag compositions
    /// where the `BitOr` impl is not callable.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl ContractCapabilities for RotationCapabilities {
    const ALL: Self = RotationCapabilities::ALL;
    const PROPERTY_FLAGS: &'static [(Self, DBusPropertyName<'static>)] = &RotationCapabilities::PROPERTY_FLAGS;
    const ALWAYS_DECLARED: &'static [DBusPropertyName<'static>] = &[
        property::SUPPORTED_PROPERTIES,
        property::ROTATION_MODE,
        property::ALLOWED_ROTATIONS,
        property::PREFERRED_ROTATIONS,
    ];
    const METHOD_FLAGS: &'static [(Self, &'static str)] = &RotationCapabilities::METHOD_FLAGS;

    fn from_bits(bits: u64) -> Self {
        Self(bits as u16)
    }

    fn to_bits(self) -> u64 {
        self.0 as u64
    }
}

smearor_commons_contract::impl_contract_capability_ops!(RotationCapabilities);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_properties_of_all_lists_every_contract_name() {
        let names: Vec<_> = RotationCapabilities::ALL.supported_properties().collect();
        assert_eq!(
            names,
            vec![
                property::ROTATION,
                property::FILL,
                property::FILL_STRATEGY,
                property::NATURAL_CHILD_SIZE,
                property::MEASURE_ROTATED_BOUNDS,
                property::GESTURE_ROTATION,
                property::ANIMATIONS,
                property::ANIMATION_SPEED_MS,
                property::ANIMATION_OVERSHOOT,
                property::ANIMATION_ZOOM,
                property::ANIMATION_KIND,
                property::INPUT_REGION,
                property::SUPPORTED_PROPERTIES,
                property::ROTATION_MODE,
                property::ALLOWED_ROTATIONS,
                property::PREFERRED_ROTATIONS,
            ]
        );
    }

    #[test]
    fn minimal_backend_reports_rotation_only() {
        let names: Vec<_> = RotationCapabilities::ROTATION.supported_properties().collect();
        assert_eq!(
            names,
            vec![
                property::ROTATION,
                property::SUPPORTED_PROPERTIES,
                property::ROTATION_MODE,
                property::ALLOWED_ROTATIONS,
                property::PREFERRED_ROTATIONS
            ]
        );
    }

    #[test]
    fn union_selects_exactly_the_flagged_names() {
        let caps = RotationCapabilities::ROTATION | RotationCapabilities::GESTURE_ROTATION;
        let names: Vec<_> = caps.supported_properties().collect();
        assert_eq!(
            names,
            vec![
                property::ROTATION,
                property::GESTURE_ROTATION,
                property::SUPPORTED_PROPERTIES,
                property::ROTATION_MODE,
                property::ALLOWED_ROTATIONS,
                property::PREFERRED_ROTATIONS
            ]
        );
    }

    #[test]
    fn flag_operations() {
        let mut caps = RotationCapabilities::ROTATION | RotationCapabilities::ANIMATIONS;
        assert!(caps.contains(RotationCapabilities::ROTATION));
        assert!(!caps.contains(RotationCapabilities::FILL));
        assert!(!caps.is_empty());

        caps &= RotationCapabilities::ANIMATIONS;
        assert_eq!(caps, RotationCapabilities::ANIMATIONS);

        caps.remove(RotationCapabilities::ANIMATIONS);
        assert!(caps.is_empty());
        assert_eq!(caps, RotationCapabilities::empty());
    }

    /// A minimal document shaped like `io.smearor.Rotation1.xml`:
    /// method blocks of three lines, properties with a trailing
    /// annotation each.
    const DOC: &str = concat!(
        "<node>\n",
        "  <interface name=\"io.smearor.Rotation1\">\n",
        "    <method name=\"SetRotation\">\n",
        "      <arg name=\"value\" type=\"d\" direction=\"in\"/>\n",
        "    </method>\n",
        "    <method name=\"GetFill\">\n",
        "      <arg name=\"value\" type=\"b\" direction=\"out\"/>\n",
        "    </method>\n",
        "    <method name=\"RotateBy\">\n",
        "      <arg name=\"delta\" type=\"d\" direction=\"in\"/>\n",
        "    </method>\n",
        "    <property name=\"Rotation\" type=\"d\" access=\"readwrite\"/>\n",
        "      <annotation name=\"a\" value=\"1\"/>\n",
        "    <property name=\"Fill\" type=\"b\" access=\"readwrite\"/>\n",
        "      <annotation name=\"a\" value=\"1\"/>\n",
        "    <signal name=\"RotationChanged\">\n",
        "      <arg name=\"degrees\" type=\"d\"/>\n",
        "    </signal>\n",
        "  </interface>\n",
        "</node>\n",
    );

    #[test]
    fn interface_xml_is_canonical_for_all() {
        assert_eq!(&*RotationCapabilities::ALL.interface_xml(DOC), DOC);
    }

    #[test]
    fn interface_xml_drops_unsupported_members() {
        let xml = RotationCapabilities::ROTATION.interface_xml(DOC);
        assert!(xml.contains("SetRotation"));
        assert!(xml.contains("<property name=\"Rotation\""));
        assert!(xml.contains("RotateBy"));
        assert!(xml.contains("<signal name=\"RotationChanged\">"));
        assert!(!xml.contains("GetFill"));
        assert!(!xml.contains("<property name=\"Fill\""));
        // The dropped property's annotation goes with it.
        assert_eq!(xml.matches("<annotation").count(), 1);
    }

    #[test]
    fn interface_xml_gates_rotate_by_on_rotation() {
        let xml = RotationCapabilities::FILL.interface_xml(DOC);
        assert!(!xml.contains("RotateBy"));
        assert!(xml.contains("GetFill"));
        assert!(xml.contains("<property name=\"Fill\""));
    }

    #[test]
    fn supports_property_inverts_supported_properties() {
        let caps = RotationCapabilities::ROTATION | RotationCapabilities::GESTURE_ROTATION;
        for (flag, name) in RotationCapabilities::PROPERTY_FLAGS {
            assert_eq!(caps.supports_property(name), caps.contains(flag), "{name}");
        }
    }
}
