//! GObject property names of `RotationWidget` and its `RotatedLayout`.
//!
//! Published as constants so signal handlers
//! (`connect_notify_local(Some(name), ..)`) and `g_object_get`/`set`
//! callers do not have to repeat string literals. The layout-level names
//! belong to the widget's `RotatedLayout` (`widget.layout_manager()`),
//! the rest to the `RotationWidget` itself.

/// `rotation` (d) - current rotation, on the `RotatedLayout`.
pub const ROTATION: &str = "rotation";

/// `scale` (d) - current layout scale factor, on the `RotatedLayout`.
pub const SCALE: &str = "scale";

/// `fill` (b) - stretch the child to fill the allocation, on the
/// `RotatedLayout`.
pub const FILL: &str = "fill";

/// `fill-strategy` (enum `FillStrategy`) - on the `RotatedLayout`.
pub const FILL_STRATEGY: &str = "fill-strategy";

/// `natural-child-size` (b) - allocate the measured natural size, on the
/// `RotatedLayout`.
pub const NATURAL_CHILD_SIZE: &str = "natural-child-size";

/// `measure-rotated-bounds` (b) - request the rotated bounding box, on
/// the `RotatedLayout`.
pub const MEASURE_ROTATED_BOUNDS: &str = "measure-rotated-bounds";

/// `animations-enabled` (b) - animate rotation transitions, on the
/// `RotationWidget`.
pub const ANIMATIONS_ENABLED: &str = "animations-enabled";

/// `animation-speed-ms` (u64) - transition duration, on the
/// `RotationWidget`.
pub const ANIMATION_SPEED_MS: &str = "animation-speed-ms";

/// `animation-overshoot` (d) - spring overshoot amount, on the
/// `RotationWidget`.
pub const ANIMATION_OVERSHOOT: &str = "animation-overshoot";

/// `animation-zoom` (d) - scale at the dip of the zoom, on the
/// `RotationWidget`.
pub const ANIMATION_ZOOM: &str = "animation-zoom";

/// `animation-kind` (enum `AnimationKind`), on the `RotationWidget`.
pub const ANIMATION_KIND: &str = "animation-kind";

/// `gesture-rotation-enabled` (b) - two-finger rotate gesture, on the
/// `RotationWidget`.
pub const GESTURE_ROTATION_ENABLED: &str = "gesture-rotation-enabled";

/// `input-region-enabled` (b) - clamp the surface input region to the
/// rotated rect, on the `RotationWidget`.
pub const INPUT_REGION_ENABLED: &str = "input-region-enabled";
