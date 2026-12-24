//! The `io.smearor.Rotation1` D-Bus property names.
//!
//! One canonical name per property of the interface: the serving side
//! (`smearor-rotation-dbus`) maps them to `ParamSpec`s, proxy callers
//! (process manager, `gdbus`) address them by these literals. Sharing
//! the names prevents drift between server and clients.

/// `Rotation` (d) - view orientation in degrees.
pub const ROTATION: &str = "Rotation";

/// `Fill` (b) - grow the child to fill the rotated allocation.
pub const FILL: &str = "Fill";

/// `FillStrategy` (s) - [`crate::FillStrategy`]'s `Display` form.
pub const FILL_STRATEGY: &str = "FillStrategy";

/// `NaturalChildSize` (b) - measure the child at its natural size.
pub const NATURAL_CHILD_SIZE: &str = "NaturalChildSize";

/// `MeasureRotatedBounds` (b) - report rotated bounds to the layout.
pub const MEASURE_ROTATED_BOUNDS: &str = "MeasureRotatedBounds";

/// `GestureRotation` (b) - enable touch rotation gestures.
pub const GESTURE_ROTATION: &str = "GestureRotation";

/// `Animations` (b) - animate rotation transitions.
pub const ANIMATIONS: &str = "Animations";

/// `AnimationSpeedMs` (t) - transition duration in milliseconds.
pub const ANIMATION_SPEED_MS: &str = "AnimationSpeedMs";

/// `AnimationOvershoot` (d) - overshoot factor of the rotation spring.
pub const ANIMATION_OVERSHOOT: &str = "AnimationOvershoot";

/// `AnimationZoom` (d) - zoom-out scale during animated rotations.
pub const ANIMATION_ZOOM: &str = "AnimationZoom";

/// `AnimationKind` (s) - [`crate::AnimationKind`]'s `Display` form.
pub const ANIMATION_KIND: &str = "AnimationKind";

/// `InputRegion` (b) - rotate the input region along with the view.
pub const INPUT_REGION: &str = "InputRegion";
