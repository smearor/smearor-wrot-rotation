use crate::AllowedRotations;
use crate::AnimationKind;
use crate::FillStrategy;
use crate::InvalidRotationProperty;
use crate::RotationMode;
use crate::SupportedProperties;
use crate::property;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_contract::DBusProperty;
use smearor_commons_contract::DBusPropertyName;
#[cfg(feature = "zbus")]
use smearor_commons_contract::DBusVariantProperty;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_timing::Milliseconds;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// One `io.smearor.Rotation1` property together with its value - the
/// typed counterpart of the `(property-name, value)` pairs carried by
/// `Properties.GetAll`/`Set` and `a{sv}` reports.
///
/// [`RotationProperty::dbus_name`] maps to the interface's D-Bus name,
/// [`Display`] renders the value's wire-string form (the same spelling
/// `IO_SMEAROR_ROTATION_*` consumers accept);
/// [`RotationProperty::from_wire`] is the fallible inverse. Adding a
/// contract property is a compile error in every `match` over this
/// enum - there is no stringly-typed fallback path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum RotationProperty {
    /// `Rotation` (d) - view orientation in degrees.
    Rotation(f64),
    /// `Fill` (b) - grow the child to fill the rotated allocation.
    Fill(bool),
    /// `FillStrategy` (s) - how the child scales into the allocation.
    FillStrategy(FillStrategy),
    /// `NaturalChildSize` (b) - measure the child at its natural size.
    NaturalChildSize(bool),
    /// `MeasureRotatedBounds` (b) - report rotated bounds to the layout.
    MeasureRotatedBounds(bool),
    /// `GestureRotation` (b) - enable touch rotation gestures.
    GestureRotation(bool),
    /// `Animations` (b) - animate rotation transitions.
    Animations(bool),
    /// `AnimationSpeedMs` (t) - transition duration in milliseconds.
    AnimationSpeedMs(Milliseconds),
    /// `AnimationOvershoot` (d) - overshoot factor of the rotation spring.
    AnimationOvershoot(Factor),
    /// `AnimationZoom` (d) - zoom-out scale during animated rotations.
    AnimationZoom(ScaleFactor),
    /// `AnimationKind` (s) - which transition animation runs.
    AnimationKind(AnimationKind),
    /// `InputRegion` (b) - rotate the input region along with the view.
    InputRegion(bool),
    /// `SupportedProperties` (as) - the property names the backend
    /// declares. Read-only meta-information.
    SupportedProperties(SupportedProperties),
    /// `RotationMode` (s) - the rotation vocabulary the backend
    /// honors. Read-only meta-information.
    RotationMode(RotationMode),
    /// `AllowedRotations` (ad) - the rotation positions a `steps`-mode
    /// backend honors, in degrees like `Rotation`. Read-only
    /// meta-information.
    AllowedRotations(AllowedRotations),
    /// `PreferredRotations` (ad) - the positions a `free`-mode backend
    /// suggests as soft snap targets - hints controls may magnetize
    /// toward, never enforced by `set_rotation`. Read-only
    /// meta-information.
    PreferredRotations(AllowedRotations),
}

impl RotationProperty {
    /// Whether `Properties.Set` accepts this property - read-only
    /// report properties like `SupportedProperties` are skipped by
    /// writers (process manager forwarding) rather than rejected by
    /// each consumer.
    pub fn is_writable(&self) -> bool {
        !matches!(
            self,
            Self::SupportedProperties(_) | Self::RotationMode(_) | Self::AllowedRotations(_) | Self::PreferredRotations(_)
        )
    }
}

impl DBusProperty for RotationProperty {
    type Error = InvalidRotationProperty;

    /// The property's D-Bus name on `io.smearor.Rotation1`.
    fn dbus_name(&self) -> DBusPropertyName<'static> {
        match self {
            Self::Rotation(_) => property::ROTATION,
            Self::Fill(_) => property::FILL,
            Self::FillStrategy(_) => property::FILL_STRATEGY,
            Self::NaturalChildSize(_) => property::NATURAL_CHILD_SIZE,
            Self::MeasureRotatedBounds(_) => property::MEASURE_ROTATED_BOUNDS,
            Self::GestureRotation(_) => property::GESTURE_ROTATION,
            Self::Animations(_) => property::ANIMATIONS,
            Self::AnimationSpeedMs(_) => property::ANIMATION_SPEED_MS,
            Self::AnimationOvershoot(_) => property::ANIMATION_OVERSHOOT,
            Self::AnimationZoom(_) => property::ANIMATION_ZOOM,
            Self::AnimationKind(_) => property::ANIMATION_KIND,
            Self::InputRegion(_) => property::INPUT_REGION,
            Self::SupportedProperties(_) => property::SUPPORTED_PROPERTIES,
            Self::RotationMode(_) => property::ROTATION_MODE,
            Self::AllowedRotations(_) => property::ALLOWED_ROTATIONS,
            Self::PreferredRotations(_) => property::PREFERRED_ROTATIONS,
        }
    }

    /// Parses a `property`/`value` pair into the typed property - the
    /// inverse of [`Self::dbus_name`] + [`Display`]. Booleans accept
    /// `true`/`false`, `1`/`0`, `on`/`off` (case-insensitive) - the same
    /// spellings `IO_SMEAROR_ROTATION_*` consumers accept.
    fn from_wire(property_name: &DBusPropertyName<'_>, value: &str) -> Result<Self, Self::Error> {
        let invalid = |name: DBusPropertyName<'static>| InvalidRotationProperty::InvalidValue {
            property: name,
            value: value.to_string(),
        };
        match *property_name {
            property::ROTATION => value.parse::<f64>().map(Self::Rotation).map_err(|_| invalid(property::ROTATION)),
            property::FILL => parse_flag(value).map(Self::Fill).ok_or_else(|| invalid(property::FILL)),
            property::FILL_STRATEGY => FillStrategy::from_str(value)
                .map(Self::FillStrategy)
                .map_err(|_| invalid(property::FILL_STRATEGY)),
            property::NATURAL_CHILD_SIZE => parse_flag(value)
                .map(Self::NaturalChildSize)
                .ok_or_else(|| invalid(property::NATURAL_CHILD_SIZE)),
            property::MEASURE_ROTATED_BOUNDS => parse_flag(value)
                .map(Self::MeasureRotatedBounds)
                .ok_or_else(|| invalid(property::MEASURE_ROTATED_BOUNDS)),
            property::GESTURE_ROTATION => parse_flag(value).map(Self::GestureRotation).ok_or_else(|| invalid(property::GESTURE_ROTATION)),
            property::ANIMATIONS => parse_flag(value).map(Self::Animations).ok_or_else(|| invalid(property::ANIMATIONS)),
            property::ANIMATION_SPEED_MS => value
                .parse::<Milliseconds>()
                .map(Self::AnimationSpeedMs)
                .map_err(|_| invalid(property::ANIMATION_SPEED_MS)),
            property::ANIMATION_OVERSHOOT => value
                .parse::<Factor>()
                .map(Self::AnimationOvershoot)
                .map_err(|_| invalid(property::ANIMATION_OVERSHOOT)),
            property::ANIMATION_ZOOM => value
                .parse::<ScaleFactor>()
                .map(Self::AnimationZoom)
                .map_err(|_| invalid(property::ANIMATION_ZOOM)),
            property::ANIMATION_KIND => AnimationKind::from_str(value)
                .map(Self::AnimationKind)
                .map_err(|_| invalid(property::ANIMATION_KIND)),
            property::INPUT_REGION => parse_flag(value).map(Self::InputRegion).ok_or_else(|| invalid(property::INPUT_REGION)),
            property::SUPPORTED_PROPERTIES => Ok(Self::SupportedProperties(value.parse().unwrap_or_default())),
            property::ROTATION_MODE => RotationMode::from_str(value)
                .map(Self::RotationMode)
                .map_err(|_| invalid(property::ROTATION_MODE)),
            property::ALLOWED_ROTATIONS => Ok(Self::AllowedRotations(value.parse().unwrap_or_default())),
            property::PREFERRED_ROTATIONS => Ok(Self::PreferredRotations(value.parse().unwrap_or_default())),
            _ => Err(InvalidRotationProperty::UnknownName(property_name.as_str().to_string())),
        }
    }
}

impl Display for RotationProperty {
    /// The value's wire-string form - the same spelling
    /// `IO_SMEAROR_ROTATION_*` consumers accept.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rotation(degrees) => degrees.fmt(f),
            Self::Fill(flag)
            | Self::NaturalChildSize(flag)
            | Self::MeasureRotatedBounds(flag)
            | Self::GestureRotation(flag)
            | Self::Animations(flag)
            | Self::InputRegion(flag) => flag.fmt(f),
            Self::FillStrategy(strategy) => strategy.fmt(f),
            Self::AnimationSpeedMs(milliseconds) => milliseconds.fmt(f),
            Self::AnimationOvershoot(factor) => factor.fmt(f),
            Self::AnimationZoom(factor) => factor.fmt(f),
            Self::AnimationKind(kind) => kind.fmt(f),
            Self::SupportedProperties(names) => names.fmt(f),
            Self::RotationMode(mode) => mode.fmt(f),
            Self::AllowedRotations(angles) => angles.fmt(f),
            Self::PreferredRotations(angles) => angles.fmt(f),
        }
    }
}

#[cfg(feature = "zbus")]
#[cfg(feature = "zbus")]
impl DBusVariantProperty for RotationProperty {
    /// Decodes a `GetAll`/`PropertiesChanged` `(name, value)` pair
    /// into the typed variant - the `OwnedVariant` counterpart of
    /// [`Self::from_wire`]; unknown names and undecodable values yield
    /// `None`.
    fn from_variant(name: &DBusPropertyName<'_>, value: &zbus::OwnedVariant) -> Option<Self> {
        use smearor_commons_dbus::VariantExt;
        Some(match *name {
            property::ROTATION => Self::Rotation(value.float()?),
            property::FILL => Self::Fill(value.flag()?),
            property::FILL_STRATEGY => Self::FillStrategy(value.parsed()?),
            property::NATURAL_CHILD_SIZE => Self::NaturalChildSize(value.flag()?),
            property::MEASURE_ROTATED_BOUNDS => Self::MeasureRotatedBounds(value.flag()?),
            property::GESTURE_ROTATION => Self::GestureRotation(value.flag()?),
            property::ANIMATIONS => Self::Animations(value.flag()?),
            property::ANIMATION_SPEED_MS => Self::AnimationSpeedMs(Milliseconds::try_from(value).ok()?),
            property::ANIMATION_OVERSHOOT => Self::AnimationOvershoot(Factor::try_from(value).ok()?),
            property::ANIMATION_ZOOM => Self::AnimationZoom(ScaleFactor::try_from(value).ok()?),
            property::ANIMATION_KIND => Self::AnimationKind(value.parsed()?),
            property::INPUT_REGION => Self::InputRegion(value.flag()?),
            property::SUPPORTED_PROPERTIES => Self::SupportedProperties(SupportedProperties::try_from(value).ok()?),
            property::ROTATION_MODE => Self::RotationMode(value.parsed()?),
            property::ALLOWED_ROTATIONS => Self::AllowedRotations(AllowedRotations::try_from(value).ok()?),
            property::PREFERRED_ROTATIONS => Self::PreferredRotations(AllowedRotations::try_from(value).ok()?),
            _ => return None,
        })
    }
}

/// The boolean spellings `io.smearor.*` consumers accept:
/// `true`/`false`, `1`/`0`, `on`/`off`, case-insensitive.
fn parse_flag(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "on" => Some(true),
        "false" | "0" | "off" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `dbus_name`/`Display` round-trip through `from_wire`.
    #[test]
    fn test_from_wire_round_trip() {
        for property in [
            RotationProperty::Rotation(90.0),
            RotationProperty::Fill(true),
            RotationProperty::FillStrategy(FillStrategy::Cover),
            RotationProperty::NaturalChildSize(true),
            RotationProperty::MeasureRotatedBounds(true),
            RotationProperty::GestureRotation(true),
            RotationProperty::Animations(true),
            RotationProperty::AnimationSpeedMs(Milliseconds::new(400)),
            RotationProperty::AnimationOvershoot(Factor::new(1.2)),
            RotationProperty::AnimationZoom(ScaleFactor::new(0.9)),
            RotationProperty::AnimationKind(AnimationKind::Rotation),
            RotationProperty::InputRegion(true),
        ] {
            let parsed = RotationProperty::from_wire(&property.dbus_name(), &property.to_string()).expect("parses");
            assert_eq!(parsed, property);
        }
    }

    /// Unknown names and malformed values are rejected distinctly.
    #[test]
    fn test_from_wire_rejects() {
        assert_eq!(
            RotationProperty::from_wire(&DBusPropertyName::new("NoSuchProperty"), "x"),
            Err(InvalidRotationProperty::UnknownName("NoSuchProperty".to_string()))
        );
        assert_eq!(
            RotationProperty::from_wire(&property::ROTATION, "sideways"),
            Err(InvalidRotationProperty::InvalidValue {
                property: property::ROTATION,
                value: "sideways".to_string()
            })
        );
    }
}
