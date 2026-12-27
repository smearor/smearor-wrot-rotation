use crate::property;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_contract::DBusPropertyName;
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
}
