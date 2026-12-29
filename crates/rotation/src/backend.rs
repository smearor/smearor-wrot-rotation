use smearor_commons_contract::PspecName;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_timing::Milliseconds;
use smearor_rotation_model::AllowedRotations;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::RotationCapabilities;
use smearor_rotation_model::RotationMode;
use std::fmt::Debug;

/// Semantics behind `io.smearor.Rotation1` - which object turns and
/// which of the twelve writable contract properties are honored.
///
/// [`Self::capabilities`] gates the D-Bus surface; [`Self::watch`] is
/// the change source the service needs instead of GObject `notify`, so
/// GObject-free backends (engines) can serve the contract directly.
///
/// Getters and setters come in symmetric pairs per contract property.
/// A default setter is a no-op and a default getter answers the
/// property's default value - together they mark the property
/// unsupported. `rotation`/`set_rotation` have no default: a backend
/// that cannot report an angle is no `io.smearor.Rotation1`.
pub trait RotationBackend: Debug {
    /// `Rotation` - the current view orientation.
    fn rotation(&self) -> RotationRad;
    /// Writes `Rotation` - animating when the backend supports it.
    fn set_rotation(&self, rotation: RotationRad);
    /// `GestureRotation` - touch rotation gestures enabled.
    fn gesture_rotation(&self) -> bool {
        false
    }
    /// Writes `GestureRotation` - no-op when unsupported.
    fn set_gesture_rotation(&self, _enabled: bool) {}
    /// `Animations` - rotation transitions animated.
    fn animations(&self) -> bool {
        false
    }
    /// Writes `Animations` - no-op when unsupported.
    fn set_animations(&self, _enabled: bool) {}
    /// `AnimationSpeedMs` - transition duration.
    fn animation_speed_ms(&self) -> Milliseconds {
        Milliseconds::new(0)
    }
    /// Writes `AnimationSpeedMs` - no-op when unsupported.
    fn set_animation_speed_ms(&self, _ms: Milliseconds) {}
    /// `AnimationOvershoot` - the rotation spring's overshoot.
    fn animation_overshoot(&self) -> Factor {
        Factor::default()
    }
    /// Writes `AnimationOvershoot` - no-op when unsupported.
    fn set_animation_overshoot(&self, _value: Factor) {}
    /// `AnimationZoom` - zoom-out scale during animated rotations.
    fn animation_zoom(&self) -> ScaleFactor {
        ScaleFactor::ONE
    }
    /// Writes `AnimationZoom` - no-op when unsupported.
    fn set_animation_zoom(&self, _value: ScaleFactor) {}
    /// `AnimationKind` - which transition animation runs.
    fn animation_kind(&self) -> AnimationKind {
        AnimationKind::default()
    }
    /// Writes `AnimationKind` - no-op when unsupported.
    fn set_animation_kind(&self, _kind: AnimationKind) {}
    /// `Fill` - grow the child to fill the rotated allocation.
    fn fill(&self) -> bool {
        false
    }
    /// Writes `Fill` - no-op when unsupported.
    fn set_fill(&self, _enabled: bool) {}
    /// `FillStrategy` - how the child scales into the allocation.
    fn fill_strategy(&self) -> FillStrategy {
        FillStrategy::default()
    }
    /// Writes `FillStrategy` - no-op when unsupported.
    fn set_fill_strategy(&self, _strategy: FillStrategy) {}
    /// `NaturalChildSize` - measure the child at its natural size.
    fn natural_child_size(&self) -> bool {
        false
    }
    /// Writes `NaturalChildSize` - no-op when unsupported.
    fn set_natural_child_size(&self, _enabled: bool) {}
    /// `MeasureRotatedBounds` - report rotated bounds to the layout.
    fn measure_rotated_bounds(&self) -> bool {
        false
    }
    /// Writes `MeasureRotatedBounds` - no-op when unsupported.
    fn set_measure_rotated_bounds(&self, _enabled: bool) {}
    /// `InputRegion` - rotate the input region along with the view.
    fn input_region(&self) -> bool {
        false
    }
    /// Writes `InputRegion` - no-op when unsupported.
    fn set_input_region(&self, _enabled: bool) {}

    /// `RotationMode` (read-only) - the rotation vocabulary
    /// `set_rotation` honors: `none`, `steps` (positions listed by
    /// [`Self::allowed_rotations`]) or `free`. The default reports
    /// `free` - the de-facto behavior of every backend written before
    /// the vocabulary existed.
    fn rotation_mode(&self) -> RotationMode {
        RotationMode::Free
    }

    /// `AllowedRotations` (read-only) - the positions `set_rotation`
    /// snaps to under [`RotationMode::Steps`]; empty under `free`/`none`
    /// (where the list carries no information) and under a fixed
    /// `steps` vocabulary.
    fn allowed_rotations(&self) -> AllowedRotations {
        AllowedRotations::default()
    }

    /// `PreferredRotations` (read-only) - the positions a `free`-mode
    /// backend suggests as soft snap targets; controls may magnetize
    /// toward them, `set_rotation` never enforces them. Empty when the
    /// backend has no preference.
    fn preferred_rotations(&self) -> AllowedRotations {
        AllowedRotations::default()
    }

    /// The contract properties this backend honors; gates the D-Bus
    /// surface (filtered `interface_xml`, `SupportedProperties`,
    /// caps-checked `Set`).
    fn capabilities(&self) -> RotationCapabilities {
        RotationCapabilities::ROTATION
    }

    /// Change source replacing GObject `notify`: `cb` fires with the
    /// typed `PspecName` of every changed property. The return value is
    /// a drop-guard disconnecting the watch; `None` means the backend
    /// never reports spontaneous changes.
    ///
    /// Notify rule: a backend whose *capabilities* change fires
    /// `supported-properties` (the meta-property's canonical pspec
    /// name); ordinary state changes fire the property's own name.
    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let _ = callback;
        None
    }

    /// Periodic-diff hook for signal-free sources: a host with a
    /// frame/tick loop calls `poll` once per tick; the backend
    /// re-reads its source, diffs against the last seen value and
    /// fires the armed `watch` callback on a moved property. The
    /// default does nothing - sources with a real change signal (and
    /// control-path backends that fire directly) do not need it.
    fn poll(&self) {}
}

/// The change-report callback [`RotationBackend::watch`] receives:
/// fired with the `PspecName` of every property the backend changed.
pub type WatchCallback = Box<dyn Fn(PspecName<'static>)>;
