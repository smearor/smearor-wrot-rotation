use crate::names::INTERFACE_NAME;
use crate::names::OBJECT_PATH;
use crate::names::SIGNAL_ROTATION_CHANGED;
use crate::unknown_property::UnknownProperty;
use glib::Variant;
use glib::prelude::*;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::DBusPropertyName;
use smearor_commons_contract::PspecName;
use smearor_commons_daemon::glib_forward::ChangedProperties;
use smearor_commons_daemon::glib_forward::Contract;
use smearor_commons_geometry::Degrees;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_timing::Milliseconds;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::env;
use smearor_rotation_model::property;
use smearor_wrot_rotation::RotationBackend;
use smearor_wrot_rotation::property_name;
use std::str::FromStr;

/// A property declared by `io.smearor.Rotation1` (see
/// `io.smearor.Rotation1.xml`). Reads and writes dispatch onto a
/// [`RotationBackend`] - a `RotationWidget`, a `RotationControl` or an
/// engine-side implementation; the capability flag of
/// [`RotationProperty::capability`] gates whether the backend declares
/// the property at all.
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
    /// `SupportedProperties` (as, read) - the property names the backend
    /// declares.
    SupportedProperties,
    /// `RotationMode` (s, read) - `"none"`, `"steps"` or `"free"`.
    RotationMode,
    /// `AllowedRotations` (ad, read) - the positions a `steps`-mode
    /// backend honors, in degrees like `Rotation`.
    AllowedRotations,
    /// `PreferredRotations` (ad, read) - the soft snap targets a
    /// `free`-mode backend suggests, in degrees like `Rotation`.
    PreferredRotations,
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
        Self::SupportedProperties,
        Self::RotationMode,
        Self::AllowedRotations,
        Self::PreferredRotations,
    ];

    /// Whether `Properties.Set`/`SetX`/`IO_SMEAROR_ROTATION_*`
    /// injection applies to this property - `SupportedProperties`,
    /// `RotationMode` and `AllowedRotations` are read-only
    /// meta-information.
    pub(crate) fn is_writable(&self) -> bool {
        !matches!(self, Self::SupportedProperties | Self::RotationMode | Self::AllowedRotations | Self::PreferredRotations)
    }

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
            Self::SupportedProperties => property::SUPPORTED_PROPERTIES,
            Self::RotationMode => property::ROTATION_MODE,
            Self::AllowedRotations => property::ALLOWED_ROTATIONS,
            Self::PreferredRotations => property::PREFERRED_ROTATIONS,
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
            Self::SupportedProperties | Self::RotationMode | Self::AllowedRotations | Self::PreferredRotations => "",
        }
    }

    /// Parses an `IO_SMEAROR_ROTATION_*` value into the wire-ready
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
            Self::SupportedProperties | Self::RotationMode | Self::AllowedRotations | Self::PreferredRotations => return None,
        })
    }

    /// Current value as a D-Bus variant, read live from `backend` -
    /// the shared dispatch for `Get`, `GetAll` and `PropertiesChanged`
    /// (as [`BackendSource`](crate::backend_source::BackendSource)'s
    /// `ContractSource` impl).
    pub(crate) fn variant(&self, backend: &dyn RotationBackend) -> Variant {
        match self {
            Self::Rotation => backend.rotation().degrees().to_variant(),
            Self::Fill => backend.fill().to_variant(),
            Self::FillStrategy => backend.fill_strategy().to_string().to_variant(),
            Self::NaturalChildSize => backend.natural_child_size().to_variant(),
            Self::MeasureRotatedBounds => backend.measure_rotated_bounds().to_variant(),
            Self::GestureRotation => backend.gesture_rotation().to_variant(),
            Self::Animations => backend.animations().to_variant(),
            Self::AnimationSpeedMs => backend.animation_speed_ms().to_variant(),
            Self::AnimationOvershoot => backend.animation_overshoot().to_variant(),
            Self::AnimationZoom => backend.animation_zoom().to_variant(),
            Self::AnimationKind => backend.animation_kind().to_string().to_variant(),
            Self::InputRegion => backend.input_region().to_variant(),
            Self::SupportedProperties => backend
                .capabilities()
                .supported_properties()
                .map(|name| name.as_str().to_string())
                .collect::<Vec<_>>()
                .to_variant(),
            Self::RotationMode => backend.rotation_mode().to_string().to_variant(),
            Self::AllowedRotations => backend.allowed_rotations().to_degrees_vec().to_variant(),
            Self::PreferredRotations => backend.preferred_rotations().to_degrees_vec().to_variant(),
        }
    }

    /// Applies a `org.freedesktop.DBus.Properties.Set` call to `backend`;
    /// `false` when the backend does not declare the property, the variant
    /// does not match the declared type or carries an unknown enum name
    /// (gio reports `InvalidArgs` to the caller).
    pub(crate) fn set(&self, backend: &dyn RotationBackend, value: &Variant) -> bool {
        if !self.is_writable() || !backend.capabilities().supports_property(self.dbus_name()) {
            return false;
        }
        match self {
            Self::Rotation => value.get::<Degrees>().is_some_and(|degrees| {
                backend.set_rotation(RotationRad::from_degrees(degrees));
                true
            }),
            Self::Fill => value.get::<bool>().is_some_and(|v| {
                backend.set_fill(v);
                true
            }),
            Self::FillStrategy => value.get::<String>().is_some_and(|v| {
                let Ok(strategy) = v.parse::<FillStrategy>() else {
                    return false;
                };
                backend.set_fill_strategy(strategy);
                true
            }),
            Self::NaturalChildSize => value.get::<bool>().is_some_and(|v| {
                backend.set_natural_child_size(v);
                true
            }),
            Self::MeasureRotatedBounds => value.get::<bool>().is_some_and(|v| {
                backend.set_measure_rotated_bounds(v);
                true
            }),
            Self::GestureRotation => value.get::<bool>().is_some_and(|v| {
                backend.set_gesture_rotation(v);
                true
            }),
            Self::Animations => value.get::<bool>().is_some_and(|v| {
                backend.set_animations(v);
                true
            }),
            Self::AnimationSpeedMs => value.get::<Milliseconds>().is_some_and(|v| {
                backend.set_animation_speed_ms(v);
                true
            }),
            Self::AnimationOvershoot => value.get::<Factor>().is_some_and(|v| {
                backend.set_animation_overshoot(v);
                true
            }),
            Self::AnimationZoom => value.get::<ScaleFactor>().is_some_and(|zoom| {
                backend.set_animation_zoom(zoom);
                true
            }),
            Self::AnimationKind => value.get::<String>().is_some_and(|v| {
                let Ok(kind) = v.parse::<AnimationKind>() else {
                    return false;
                };
                backend.set_animation_kind(kind);
                true
            }),
            Self::InputRegion => value.get::<bool>().is_some_and(|v| {
                backend.set_input_region(v);
                true
            }),
            Self::SupportedProperties | Self::RotationMode | Self::AllowedRotations | Self::PreferredRotations => false,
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

impl Contract for RotationProperty {
    const INTERFACE_NAME: &'static str = INTERFACE_NAME;
    const OBJECT_PATH: &'static str = OBJECT_PATH;
    const ALL: &'static [Self] = Self::ALL;

    fn dbus_name(&self) -> DBusPropertyName<'static> {
        self.dbus_name()
    }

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
            Self::SupportedProperties => property_name::SUPPORTED_PROPERTIES,
            Self::RotationMode => property_name::ROTATION_MODE,
            Self::AllowedRotations => property_name::ALLOWED_ROTATIONS,
            Self::PreferredRotations => property_name::PREFERRED_ROTATIONS,
        }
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
    use smearor_commons_daemon::glib_forward::Contract;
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
