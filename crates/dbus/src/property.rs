use crate::names::INTERFACE_NAME;
use crate::names::OBJECT_PATH;
use crate::names::SIGNAL_ROTATION_CHANGED;
use crate::unknown_property::UnknownProperty;
use glib::Variant;
use glib::prelude::*;
use smearor_commons_contract::DBusPropertyName;
use smearor_commons_contract::PspecName;
use smearor_commons_daemon::glib_forward::ChangedProperties;
use smearor_commons_daemon::glib_forward::GlibContract;
use smearor_commons_geometry::Degrees;
use smearor_commons_geometry::ScaleFactor;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::env;
use smearor_rotation_model::property;
use smearor_wrot_rotation::RotationControlHandler;
use smearor_wrot_rotation::RotationWidget;
use smearor_wrot_rotation::SmearorRotation;
use smearor_wrot_rotation::property_name;
use std::str::FromStr;

/// A property declared by `io.smearor.Rotation1` (see
/// `io.smearor.Rotation1.xml`). Layout-level properties mirror GObject
/// properties on the widget's `RotatedLayout`, the rest mirror properties
/// on the `RotationWidget` itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RotationProperty {
    /// `Rotation` (d, readwrite) - current rotation in degrees; writes
    /// animate, like `SetRotation`.
    Rotation,
    /// `Fill` (b, readwrite) - stretch the child to fill the allocation.
    Fill,
    /// `FillStrategy` (s, readwrite) - `"fit"`, `"cover"` or `"clamp"`.
    FillStrategy,
    /// `NaturalChildSize` (b, readwrite) - allocate the measured natural
    /// size instead of the inverse-solve fit.
    NaturalChildSize,
    /// `MeasureRotatedBounds` (b, readwrite) - request the rotated bounding
    /// box as the widget's size.
    MeasureRotatedBounds,
    /// `GestureRotation` (b, readwrite) - rotate via two-finger gesture.
    GestureRotation,
    /// `Animations` (b, readwrite) - animate rotation transitions.
    Animations,
    /// `AnimationSpeedMs` (t, readwrite) - transition duration.
    AnimationSpeedMs,
    /// `AnimationOvershoot` (d, readwrite) - spring overshoot amount.
    AnimationOvershoot,
    /// `AnimationZoom` (d, readwrite) - scale at the dip of the zoom.
    AnimationZoom,
    /// `AnimationKind` (s, readwrite) - `"rotation-zoom"` or `"rotation"`.
    AnimationKind,
    /// `InputRegion` (b, readwrite) - clamp the surface input region to the
    /// rotated rect.
    InputRegion,
}

impl RotationProperty {
    /// Every declared property - the lookup table `FromStr`,
    /// `from_pspec_name` and the XML-parity test share.
    pub(crate) const ALL: &'static [Self] = &[
        Self::Rotation,
        Self::Fill,
        Self::FillStrategy,
        Self::NaturalChildSize,
        Self::MeasureRotatedBounds,
        Self::GestureRotation,
        Self::Animations,
        Self::AnimationSpeedMs,
        Self::AnimationOvershoot,
        Self::AnimationZoom,
        Self::AnimationKind,
        Self::InputRegion,
    ];

    /// The D-Bus property name declared in the interface XML.
    pub(crate) fn dbus_name(&self) -> DBusPropertyName<'static> {
        match self {
            Self::Rotation => property::ROTATION,
            Self::Fill => property::FILL,
            Self::FillStrategy => property::FILL_STRATEGY,
            Self::NaturalChildSize => property::NATURAL_CHILD_SIZE,
            Self::MeasureRotatedBounds => property::MEASURE_ROTATED_BOUNDS,
            Self::GestureRotation => property::GESTURE_ROTATION,
            Self::Animations => property::ANIMATIONS,
            Self::AnimationSpeedMs => property::ANIMATION_SPEED_MS,
            Self::AnimationOvershoot => property::ANIMATION_OVERSHOOT,
            Self::AnimationZoom => property::ANIMATION_ZOOM,
            Self::AnimationKind => property::ANIMATION_KIND,
            Self::InputRegion => property::INPUT_REGION,
        }
    }

    /// The GObject property name emitted by `notify` -
    /// `smearor_wrot_rotation::property_name`, kebab-case on the
    /// `RotatedLayout` resp. the `RotationWidget`.
    fn pspec_name(&self) -> PspecName<'static> {
        match self {
            Self::Rotation => property_name::ROTATION,
            Self::Fill => property_name::FILL,
            Self::FillStrategy => property_name::FILL_STRATEGY,
            Self::NaturalChildSize => property_name::NATURAL_CHILD_SIZE,
            Self::MeasureRotatedBounds => property_name::MEASURE_ROTATED_BOUNDS,
            Self::GestureRotation => property_name::GESTURE_ROTATION_ENABLED,
            Self::Animations => property_name::ANIMATIONS_ENABLED,
            Self::AnimationSpeedMs => property_name::ANIMATION_SPEED_MS,
            Self::AnimationOvershoot => property_name::ANIMATION_OVERSHOOT,
            Self::AnimationZoom => property_name::ANIMATION_ZOOM,
            Self::AnimationKind => property_name::ANIMATION_KIND,
            Self::InputRegion => property_name::INPUT_REGION_ENABLED,
        }
    }

    /// Environment variable the process manager injects for this
    /// property at spawn - the shared `smearor_rotation_model::env`
    /// names (`IO_SMEAROR_ROTATION_FILL`,
    /// `IO_SMEAROR_ROTATION_ANIMATION_SPEED_MS`, ...).
    pub(crate) fn env_name(&self) -> &'static str {
        match self {
            Self::Rotation => env::IO_SMEAROR_ROTATION_ROTATION,
            Self::Fill => env::IO_SMEAROR_ROTATION_FILL,
            Self::FillStrategy => env::IO_SMEAROR_ROTATION_FILL_STRATEGY,
            Self::NaturalChildSize => env::IO_SMEAROR_ROTATION_NATURAL_CHILD_SIZE,
            Self::MeasureRotatedBounds => env::IO_SMEAROR_ROTATION_MEASURE_ROTATED_BOUNDS,
            Self::GestureRotation => env::IO_SMEAROR_ROTATION_GESTURE_ROTATION,
            Self::Animations => env::IO_SMEAROR_ROTATION_ANIMATIONS,
            Self::AnimationSpeedMs => env::IO_SMEAROR_ROTATION_ANIMATION_SPEED_MS,
            Self::AnimationOvershoot => env::IO_SMEAROR_ROTATION_ANIMATION_OVERSHOOT,
            Self::AnimationZoom => env::IO_SMEAROR_ROTATION_ANIMATION_ZOOM,
            Self::AnimationKind => env::IO_SMEAROR_ROTATION_ANIMATION_KIND,
            Self::InputRegion => env::IO_SMEAROR_ROTATION_INPUT_REGION,
        }
    }

    /// Parses a `IO_SMEAROR_ROTATION_*` environment value into the
    /// variant `Self::set` consumes; `None` for unparsable input.
    /// Booleans accept `true`/`false`, `1`/`0` and `on`/`off`
    /// (case-insensitive), enums use their `FromStr` names.
    pub(crate) fn parse_env(&self, raw: &str) -> Option<Variant> {
        Some(match self {
            Self::Rotation | Self::AnimationOvershoot | Self::AnimationZoom => raw.parse::<f64>().ok()?.to_variant(),
            Self::AnimationSpeedMs => raw.parse::<u64>().ok()?.to_variant(),
            Self::FillStrategy => FillStrategy::from_str(raw).ok()?.to_string().to_variant(),
            Self::AnimationKind => AnimationKind::from_str(raw).ok()?.to_string().to_variant(),
            Self::Fill | Self::NaturalChildSize | Self::MeasureRotatedBounds | Self::GestureRotation | Self::Animations | Self::InputRegion => {
                parse_env_bool(raw)?.to_variant()
            }
        })
    }

    /// Whether the mirrored GObject property lives on the widget itself
    /// (`true`) or on its `RotatedLayout` (`false`) - selects the object
    /// the `notify` handler is attached to.
    pub(crate) fn is_widget_property(&self) -> bool {
        matches!(
            self,
            Self::GestureRotation
                | Self::Animations
                | Self::AnimationSpeedMs
                | Self::AnimationOvershoot
                | Self::AnimationZoom
                | Self::AnimationKind
                | Self::InputRegion
        )
    }

    /// Current value as a D-Bus variant, read from `widget`.
    pub(crate) fn variant(&self, widget: &RotationWidget) -> Variant {
        match self {
            Self::Rotation => widget.rotation().degrees().to_variant(),
            Self::Fill => widget.fill_enabled().to_variant(),
            Self::FillStrategy => widget.fill_strategy().to_string().to_variant(),
            Self::NaturalChildSize => widget.natural_child_size_enabled().to_variant(),
            Self::MeasureRotatedBounds => widget.measure_rotated_bounds_enabled().to_variant(),
            Self::GestureRotation => widget.gesture_rotation_enabled().to_variant(),
            Self::Animations => widget.animations_enabled().to_variant(),
            Self::AnimationSpeedMs => widget.animation_speed().to_variant(),
            Self::AnimationOvershoot => widget.animation_overshoot().to_variant(),
            Self::AnimationZoom => widget.animation_zoom().to_variant(),
            Self::AnimationKind => widget.animation_kind().to_string().to_variant(),
            Self::InputRegion => widget.input_region_enabled().to_variant(),
        }
    }

    /// Applies a `org.freedesktop.DBus.Properties.Set` call to `widget`;
    /// `false` when the variant does not match the declared type or carries
    /// an unknown enum name (gio reports `InvalidArgs` to the caller).
    pub(crate) fn set(&self, widget: &RotationWidget, value: &Variant) -> bool {
        match self {
            Self::Rotation => value.get::<Degrees>().is_some_and(|degrees| {
                widget.set_rotation_with_animation(SmearorRotation::new(degrees).into());
                true
            }),
            Self::Fill => value.get::<bool>().is_some_and(|v| {
                widget.set_fill_enabled(v);
                true
            }),
            Self::FillStrategy => value.get::<String>().is_some_and(|v| {
                let Ok(strategy) = v.parse::<FillStrategy>() else {
                    return false;
                };
                widget.set_fill_strategy(strategy);
                true
            }),
            Self::NaturalChildSize => value.get::<bool>().is_some_and(|v| {
                widget.set_natural_child_size_enabled(v);
                true
            }),
            Self::MeasureRotatedBounds => value.get::<bool>().is_some_and(|v| {
                widget.set_measure_rotated_bounds_enabled(v);
                true
            }),
            Self::GestureRotation => value.get::<bool>().is_some_and(|v| {
                widget.set_gesture_rotation_enabled(v);
                true
            }),
            Self::Animations => value.get::<bool>().is_some_and(|v| {
                widget.set_animations_enabled(v);
                true
            }),
            Self::AnimationSpeedMs => value.get::<u64>().is_some_and(|v| {
                widget.set_animation_speed(v);
                true
            }),
            Self::AnimationOvershoot => value.get::<f64>().is_some_and(|v| {
                widget.set_animation_overshoot(v);
                true
            }),
            Self::AnimationZoom => value.get::<ScaleFactor>().is_some_and(|zoom| {
                widget.set_animation_zoom(zoom);
                true
            }),
            Self::AnimationKind => value.get::<String>().is_some_and(|v| {
                let Ok(kind) = v.parse::<AnimationKind>() else {
                    return false;
                };
                widget.set_animation_kind(kind);
                true
            }),
            Self::InputRegion => value.get::<bool>().is_some_and(|v| {
                widget.set_input_region_enabled(v);
                true
            }),
        }
    }
}

/// `true`/`false`, `1`/`0` or `on`/`off`, case-insensitive.
fn parse_env_bool(raw: &str) -> Option<bool> {
    match raw.to_ascii_lowercase().as_str() {
        "true" | "1" | "on" => Some(true),
        "false" | "0" | "off" => Some(false),
        _ => None,
    }
}

impl GlibContract<RotationWidget> for RotationProperty {
    const INTERFACE_NAME: &'static str = INTERFACE_NAME;
    const OBJECT_PATH: &'static str = OBJECT_PATH;
    const ALL: &'static [Self] = Self::ALL;

    fn dbus_name(&self) -> DBusPropertyName<'static> {
        self.dbus_name()
    }

    fn variant(&self, source: &RotationWidget) -> Variant {
        self.variant(source)
    }
    fn pspec_name(&self) -> PspecName<'static> {
        self.pspec_name()
    }

    /// `RotationChanged` carries the settled degrees whenever
    /// `Rotation` is among the window's changes.
    fn extra_signals(changed: &ChangedProperties) -> Vec<(DBusPropertyName<'static>, Variant)> {
        changed
            .get(property::ROTATION)
            .and_then(|variant| variant.get::<f64>())
            .map(|rotation| (DBusPropertyName::new(SIGNAL_ROTATION_CHANGED), (rotation,).to_variant()))
            .into_iter()
            .collect()
    }
}

impl FromStr for RotationProperty {
    type Err = UnknownProperty;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|property| property.dbus_name() == name)
            .ok_or_else(|| UnknownProperty(name.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::RotationProperty;
    use smearor_commons_contract::PspecName;
    use smearor_commons_daemon::glib_forward::GlibContract;
    use std::str::FromStr;

    #[test]
    fn parses_declared_property_names() {
        assert_eq!(RotationProperty::from_str("Rotation"), Ok(RotationProperty::Rotation));
        assert_eq!(RotationProperty::from_str("FillStrategy"), Ok(RotationProperty::FillStrategy));
        assert_eq!(RotationProperty::from_str("InputRegion"), Ok(RotationProperty::InputRegion));
    }

    #[test]
    fn rejects_unknown_property_names() {
        assert!(RotationProperty::from_str("fill").is_err());
        assert!(RotationProperty::from_str("").is_err());
    }

    #[test]
    fn maps_notify_pspec_names() {
        assert_eq!(RotationProperty::from_pspec_name(&PspecName::new("rotation")), Some(RotationProperty::Rotation));
        assert_eq!(RotationProperty::from_pspec_name(&PspecName::new("fill-strategy")), Some(RotationProperty::FillStrategy));
        assert_eq!(
            RotationProperty::from_pspec_name(&PspecName::new("gesture-rotation-enabled")),
            Some(RotationProperty::GestureRotation)
        );
        assert_eq!(RotationProperty::from_pspec_name(&PspecName::new("width-request")), None);
    }
}
