//! The `IO_SMEAROR_ROTATION_*` environment variable names.
//!
//! One canonical name per `io.smearor.Rotation1` property: the producer
//! side (process manager, launchers) writes them before `exec`, the
//! consumer side (`smearor-rotation-dbus`'s `EnvironmentOverrides`)
//! reads them at startup. Sharing the literals prevents drift between
//! the two repos.

/// `Rotation` (d) - view orientation in degrees.
pub const IO_SMEAROR_ROTATION_ROTATION: &str = "IO_SMEAROR_ROTATION_ROTATION";

/// `Fill` (b) - `true`/`false`, `1`/`0`, `on`/`off`, case-insensitive.
pub const IO_SMEAROR_ROTATION_FILL: &str = "IO_SMEAROR_ROTATION_FILL";

/// `FillStrategy` (s) - [`crate::FillStrategy`]'s `Display` form:
/// `"fit"`, `"cover"` or `"clamp"`.
pub const IO_SMEAROR_ROTATION_FILL_STRATEGY: &str = "IO_SMEAROR_ROTATION_FILL_STRATEGY";

/// `NaturalChildSize` (b) - `true`/`false`, `1`/`0`, `on`/`off`.
pub const IO_SMEAROR_ROTATION_NATURAL_CHILD_SIZE: &str = "IO_SMEAROR_ROTATION_NATURAL_CHILD_SIZE";

/// `MeasureRotatedBounds` (b) - `true`/`false`, `1`/`0`, `on`/`off`.
pub const IO_SMEAROR_ROTATION_MEASURE_ROTATED_BOUNDS: &str = "IO_SMEAROR_ROTATION_MEASURE_ROTATED_BOUNDS";

/// `GestureRotation` (b) - `true`/`false`, `1`/`0`, `on`/`off`.
pub const IO_SMEAROR_ROTATION_GESTURE_ROTATION: &str = "IO_SMEAROR_ROTATION_GESTURE_ROTATION";

/// `Animations` (b) - `true`/`false`, `1`/`0`, `on`/`off`.
pub const IO_SMEAROR_ROTATION_ANIMATIONS: &str = "IO_SMEAROR_ROTATION_ANIMATIONS";

/// `AnimationSpeedMs` (t) - transition duration in milliseconds.
pub const IO_SMEAROR_ROTATION_ANIMATION_SPEED_MS: &str = "IO_SMEAROR_ROTATION_ANIMATION_SPEED_MS";

/// `AnimationOvershoot` (d) - overshoot factor of the rotation spring.
pub const IO_SMEAROR_ROTATION_ANIMATION_OVERSHOOT: &str = "IO_SMEAROR_ROTATION_ANIMATION_OVERSHOOT";

/// `AnimationZoom` (d) - zoom-out scale during animated rotations.
pub const IO_SMEAROR_ROTATION_ANIMATION_ZOOM: &str = "IO_SMEAROR_ROTATION_ANIMATION_ZOOM";

/// `AnimationKind` (s) - [`crate::AnimationKind`]'s `Display` form:
/// `"rotation-zoom"` or `"rotation"`.
pub const IO_SMEAROR_ROTATION_ANIMATION_KIND: &str = "IO_SMEAROR_ROTATION_ANIMATION_KIND";

/// `InputRegion` (b) - `true`/`false`, `1`/`0`, `on`/`off`.
pub const IO_SMEAROR_ROTATION_INPUT_REGION: &str = "IO_SMEAROR_ROTATION_INPUT_REGION";
