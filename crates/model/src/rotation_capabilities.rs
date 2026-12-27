use crate::property;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_contract::DBusPropertyName;
use std::borrow::Cow;
use std::ops::BitAnd;
use std::ops::BitAndAssign;
use std::ops::BitOr;
use std::ops::BitOrAssign;

/// Bitflags over the twelve `io.smearor.Rotation1` properties - which
/// of them a `RotationBackend` honors.
///
/// `RotationCapabilities::ROTATION` is the minimal surface every
/// backend answers (a bare rotatable object); `RotationCapabilities::ALL`
/// is the `RotationWidget` path. [`Self::supported_properties`] maps a
/// flag set to the contract's D-Bus names - the basis of the
/// `SupportedProperties` report and the filtered `GetAll` surface.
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

    /// An empty capability set - no contract property honored.
    pub const fn empty() -> Self {
        Self(0)
    }

    /// All flags in `other` are set.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// No flag is set.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Adds `other`'s flags.
    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }

    /// `self | other` as a `const fn` - for `const` flag compositions
    /// where the `BitOr` impl is not callable.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Removes `other`'s flags.
    pub fn remove(&mut self, other: Self) {
        self.0 &= !other.0;
    }

    /// The `io.smearor.Rotation1` D-Bus names this flag set honors, in
    /// declaration order - `SupportedProperties`' content and the
    /// `GetAll`/`interface_xml` filter key.
    pub fn supported_properties(self) -> impl Iterator<Item = DBusPropertyName<'static>> {
        Self::PROPERTY_FLAGS
            .into_iter()
            .filter(move |(flag, _)| self.contains(*flag))
            .map(|(_, name)| name)
    }

    /// Whether this flag set honors the contract property `name` - the
    /// inverse of [`Self::supported_properties`], and the gating key for
    /// write-side dispatch and [`Self::interface_xml`].
    pub fn supports_property(self, name: DBusPropertyName) -> bool {
        self.supports_name(name.as_str())
    }

    /// `canonical` (the `io.smearor.Rotation1` introspection XML)
    /// restricted to the properties this flag set honors: each
    /// unsupported property drops its `Set`/`Get` method pair and its
    /// `<property>` node - `RotateBy` follows `ROTATION`. [`Self::ALL`]
    /// returns `canonical` verbatim.
    ///
    /// The filter cuts member nodes out of the document's lines rather
    /// than regenerating XML, so `ALL` stays byte-identical to the
    /// canonical file and subsets remain minimal diffs.
    pub fn interface_xml(self, canonical: &'static str) -> Cow<'static, str> {
        if self == Self::ALL {
            return Cow::Borrowed(canonical);
        }
        let mut xml = String::with_capacity(canonical.len());
        // Inside a dropped `<method>` node, resp. in the `<annotation>`
        // block trailing a dropped `<property/>` line.
        let mut dropping: Option<Member> = None;
        for line in canonical.lines() {
            let member = line.trim_start();
            match dropping {
                Some(Member::Method) => {
                    if member.starts_with("</method>") {
                        dropping = None;
                    }
                    continue;
                }
                Some(Member::Property) => {
                    if member.starts_with("<annotation") {
                        continue;
                    }
                    dropping = None;
                }
                None => {}
            }
            if let Some(name) = member_name(member, "method")
                && !self.supported_method(name)
            {
                // `<method .../>` self-closes - no `</method>` follows.
                if !member.ends_with("/>") {
                    dropping = Some(Member::Method);
                }
                continue;
            }
            if let Some(name) = member_name(member, "property")
                && !self.supports_name(name)
            {
                dropping = Some(Member::Property);
                continue;
            }
            xml.push_str(line);
            xml.push('\n');
        }
        Cow::Owned(xml)
    }

    /// Whether the property `name` is honored - the `&str` core of
    /// [`Self::supports_property`] for names coming off the XML.
    fn supports_name(self, name: &str) -> bool {
        Self::PROPERTY_FLAGS.iter().any(|(flag, dbus_name)| self.contains(*flag) && *dbus_name == name)
    }

    /// Whether a `Set`/`Get` property method resp. `RotateBy` survives
    /// this flag set; unknown method names are kept.
    fn supported_method(self, name: &str) -> bool {
        if name == "RotateBy" {
            return self.contains(Self::ROTATION);
        }
        name.strip_prefix("Set")
            .or_else(|| name.strip_prefix("Get"))
            .is_none_or(|property| self.supports_name(property))
    }
}

/// A node kind `interface_xml` is in the middle of dropping.
enum Member {
    /// A `<method>` block - dropped through its `</method>` line.
    Method,
    /// A `<property/>` line - drops the `<annotation>` lines trailing it.
    Property,
}

/// The `name` attribute of a `<method name="..">`/`<property name=".."`
/// opening tag, when `line` is one.
fn member_name<'a>(line: &'a str, tag: &str) -> Option<&'a str> {
    line.strip_prefix("<")?
        .strip_prefix(tag)?
        .trim_start()
        .strip_prefix("name=\"")?
        .split('"')
        .next()
}

impl BitOr for RotationCapabilities {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl BitOrAssign for RotationCapabilities {
    fn bitor_assign(&mut self, other: Self) {
        self.insert(other);
    }
}

impl BitAnd for RotationCapabilities {
    type Output = Self;

    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}

impl BitAndAssign for RotationCapabilities {
    fn bitand_assign(&mut self, other: Self) {
        self.0 &= other.0;
    }
}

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
            ]
        );
    }

    #[test]
    fn minimal_backend_reports_rotation_only() {
        let names: Vec<_> = RotationCapabilities::ROTATION.supported_properties().collect();
        assert_eq!(names, vec![property::ROTATION]);
    }

    #[test]
    fn union_selects_exactly_the_flagged_names() {
        let caps = RotationCapabilities::ROTATION | RotationCapabilities::GESTURE_ROTATION;
        let names: Vec<_> = caps.supported_properties().collect();
        assert_eq!(names, vec![property::ROTATION, property::GESTURE_ROTATION]);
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
