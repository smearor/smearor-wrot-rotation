//! GObject property names of `RotationWidget` and its `RotatedLayout`.
//!
//! Published as constants so signal handlers
//! (`connect_notify_local(Some(name), ..)`) and `g_object_get`/`set`
//! callers do not have to repeat string literals. The layout-level names
//! belong to the widget's `RotatedLayout` (`widget.layout_manager()`),
//! the rest to the `RotationWidget` itself.

use smearor_commons_contract::PspecName;

/// `rotation` (d) - current rotation, on the `RotatedLayout`.
pub const ROTATION: PspecName<'static> = PspecName::new("rotation");

/// `scale` (d) - current layout scale factor, on the `RotatedLayout`.
pub const SCALE: PspecName<'static> = PspecName::new("scale");

/// `fill` (b) - stretch the child to fill the allocation, on the
/// `RotatedLayout`.
pub const FILL: PspecName<'static> = PspecName::new("fill");

/// `fill-strategy` (enum `FillStrategy`) - on the `RotatedLayout`.
pub const FILL_STRATEGY: PspecName<'static> = PspecName::new("fill-strategy");

/// `natural-child-size` (b) - allocate the measured natural size, on the
/// `RotatedLayout`.
pub const NATURAL_CHILD_SIZE: PspecName<'static> = PspecName::new("natural-child-size");

/// `measure-rotated-bounds` (b) - request the rotated bounding box, on
/// the `RotatedLayout`.
pub const MEASURE_ROTATED_BOUNDS: PspecName<'static> = PspecName::new("measure-rotated-bounds");

/// `animations-enabled` (b) - animate rotation transitions, on the
/// `RotationWidget`.
pub const ANIMATIONS_ENABLED: PspecName<'static> = PspecName::new("animations-enabled");

/// `animation-speed-ms` (u64) - transition duration, on the
/// `RotationWidget`.
pub const ANIMATION_SPEED_MS: PspecName<'static> = PspecName::new("animation-speed-ms");

/// `animation-overshoot` (d) - spring overshoot amount, on the
/// `RotationWidget`.
pub const ANIMATION_OVERSHOOT: PspecName<'static> = PspecName::new("animation-overshoot");

/// `animation-zoom` (d) - scale at the dip of the zoom, on the
/// `RotationWidget`.
pub const ANIMATION_ZOOM: PspecName<'static> = PspecName::new("animation-zoom");

/// `animation-kind` (enum `AnimationKind`), on the `RotationWidget`.
pub const ANIMATION_KIND: PspecName<'static> = PspecName::new("animation-kind");

/// `gesture-rotation-enabled` (b) - two-finger rotate gesture, on the
/// `RotationWidget`.
pub const GESTURE_ROTATION_ENABLED: PspecName<'static> = PspecName::new("gesture-rotation-enabled");

/// `input-region-enabled` (b) - clamp the surface input region to the
/// rotated rect, on the `RotationWidget`.
pub const INPUT_REGION_ENABLED: PspecName<'static> = PspecName::new("input-region-enabled");

/// `supported-properties` - the canonical notify name the
/// `io.smearor.Rotation1` contract maps `SupportedProperties` onto.
/// There is no real pspec (the declaration is static per backend), so
/// `watch` never sees it.
pub const SUPPORTED_PROPERTIES: PspecName<'static> = PspecName::new("supported-properties");

/// `rotation-mode` - the canonical notify name the
/// `io.smearor.Rotation1` contract maps `RotationMode` onto. There is
/// no real pspec; a backend whose vocabulary changes fires this name
/// through `watch`.
pub const ROTATION_MODE: PspecName<'static> = PspecName::new("rotation-mode");

/// `allowed-rotations` - the canonical notify name the
/// `io.smearor.Rotation1` contract maps `AllowedRotations` onto.
/// There is no real pspec; a backend whose position list changes fires
/// this name through `watch`.
pub const ALLOWED_ROTATIONS: PspecName<'static> = PspecName::new("allowed-rotations");

/// `preferred-rotations` - the canonical notify name the
/// `io.smearor.Rotation1` contract maps `PreferredRotations` onto.
/// There is no real pspec; a backend whose soft snap targets change
/// fires this name through `watch`.
pub const PREFERRED_ROTATIONS: PspecName<'static> = PspecName::new("preferred-rotations");
