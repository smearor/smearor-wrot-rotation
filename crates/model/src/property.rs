//! The `io.smearor.Rotation1` D-Bus property names.
//!
//! One canonical name per property of the interface: the serving side
//! (`smearor-rotation-dbus`) maps them to `ParamSpec`s, proxy callers
//! (process manager, `gdbus`) address them by these literals. Sharing
//! the names prevents drift between server and clients.

use smearor_commons_contract::DBusPropertyName;

/// `Rotation` (d) - view orientation in degrees.
pub const ROTATION: DBusPropertyName<'static> = DBusPropertyName::new("Rotation");

/// `Fill` (b) - grow the child to fill the rotated allocation.
pub const FILL: DBusPropertyName<'static> = DBusPropertyName::new("Fill");

/// `FillStrategy` (s) - [`crate::FillStrategy`]'s `Display` form.
pub const FILL_STRATEGY: DBusPropertyName<'static> = DBusPropertyName::new("FillStrategy");

/// `NaturalChildSize` (b) - measure the child at its natural size.
pub const NATURAL_CHILD_SIZE: DBusPropertyName<'static> = DBusPropertyName::new("NaturalChildSize");

/// `MeasureRotatedBounds` (b) - report rotated bounds to the layout.
pub const MEASURE_ROTATED_BOUNDS: DBusPropertyName<'static> = DBusPropertyName::new("MeasureRotatedBounds");

/// `GestureRotation` (b) - enable touch rotation gestures.
pub const GESTURE_ROTATION: DBusPropertyName<'static> = DBusPropertyName::new("GestureRotation");

/// `Animations` (b) - animate rotation transitions.
pub const ANIMATIONS: DBusPropertyName<'static> = DBusPropertyName::new("Animations");

/// `AnimationSpeedMs` (t) - transition duration in milliseconds.
pub const ANIMATION_SPEED_MS: DBusPropertyName<'static> = DBusPropertyName::new("AnimationSpeedMs");

/// `AnimationOvershoot` (d) - overshoot factor of the rotation spring.
pub const ANIMATION_OVERSHOOT: DBusPropertyName<'static> = DBusPropertyName::new("AnimationOvershoot");

/// `AnimationZoom` (d) - zoom-out scale during animated rotations.
pub const ANIMATION_ZOOM: DBusPropertyName<'static> = DBusPropertyName::new("AnimationZoom");

/// `AnimationKind` (s) - [`crate::AnimationKind`]'s `Display` form.
pub const ANIMATION_KIND: DBusPropertyName<'static> = DBusPropertyName::new("AnimationKind");

/// `InputRegion` (b) - rotate the input region along with the view.
pub const INPUT_REGION: DBusPropertyName<'static> = DBusPropertyName::new("InputRegion");

/// `SupportedProperties` (as, read) - the property names the backend
/// declares. Read-only meta-information: no `IO_SMEAROR_ROTATION_*`
/// variable exists.
pub const SUPPORTED_PROPERTIES: DBusPropertyName<'static> = DBusPropertyName::new("SupportedProperties");

/// `RotationMode` (s, read) - [`crate::RotationMode`]'s `Display` form:
/// `none`, `steps` or `free`. Read-only meta-information: no
/// `IO_SMEAROR_ROTATION_*` variable exists.
pub const ROTATION_MODE: DBusPropertyName<'static> = DBusPropertyName::new("RotationMode");

/// `AllowedRotations` (ad, read) - the rotation positions (degrees)
/// a `steps`-mode backend honors. Read-only meta-information: no
/// `IO_SMEAROR_ROTATION_*` variable exists.
pub const ALLOWED_ROTATIONS: DBusPropertyName<'static> = DBusPropertyName::new("AllowedRotations");

/// `PreferredRotations` (ad, read) - the rotation positions (degrees)
/// a `free`-mode backend suggests as soft snap targets - hints for
/// controls, never enforced by `set_rotation`. Read-only
/// meta-information: no `IO_SMEAROR_ROTATION_*` variable exists.
pub const PREFERRED_ROTATIONS: DBusPropertyName<'static> = DBusPropertyName::new("PreferredRotations");
