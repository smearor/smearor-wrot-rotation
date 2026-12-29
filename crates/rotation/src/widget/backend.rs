use crate::RotationBackend;
use crate::RotationControlHandler;
use crate::RotationWidget;
use crate::SmearorRotation;
use crate::WatchCallback;
use glib::prelude::*;
use smearor_commons_contract::PspecName;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_timing::Milliseconds;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::RotationCapabilities;
use smearor_rotation_model::RotationMode;
use std::rc::Rc;

/// The widget is the full contract surface: every property maps to an
/// existing accessor, `watch` arms `notify` on the widget for its own
/// pspecs and on the `RotatedLayout` for the layout-level ones.
impl RotationBackend for RotationWidget {
    fn rotation(&self) -> RotationRad {
        RotationControlHandler::rotation(self)
    }

    /// Contract writes land instantly: `Rotation` is the logical
    /// value, so a `Get`/`GetAll` right after `Set` must read back the
    /// target - an animated write would report in-flight frames as
    /// the property and flood peers with transient
    /// `PropertiesChanged` values.
    fn set_rotation(&self, rotation: RotationRad) {
        RotationControlHandler::set_rotation(self, SmearorRotation::from(rotation));
    }

    fn gesture_rotation(&self) -> bool {
        self.gesture_rotation_enabled()
    }

    fn set_gesture_rotation(&self, enabled: bool) {
        self.set_gesture_rotation_enabled(enabled);
    }

    fn animations(&self) -> bool {
        self.animations_enabled()
    }

    fn set_animations(&self, enabled: bool) {
        self.set_animations_enabled(enabled);
    }

    fn animation_speed_ms(&self) -> Milliseconds {
        Milliseconds::new(self.animation_speed_ms())
    }

    fn set_animation_speed_ms(&self, ms: Milliseconds) {
        self.set_animation_speed_ms(ms.as_u64());
    }

    fn animation_overshoot(&self) -> Factor {
        Factor::new(self.animation_overshoot())
    }

    fn set_animation_overshoot(&self, value: Factor) {
        self.set_animation_overshoot(value.as_f64());
    }

    fn animation_zoom(&self) -> ScaleFactor {
        self.animation_zoom()
    }

    fn set_animation_zoom(&self, value: ScaleFactor) {
        self.set_animation_zoom(value);
    }

    fn animation_kind(&self) -> AnimationKind {
        self.animation_kind()
    }

    fn set_animation_kind(&self, kind: AnimationKind) {
        self.set_animation_kind(kind);
    }

    fn fill(&self) -> bool {
        self.fill_enabled()
    }

    fn set_fill(&self, enabled: bool) {
        self.set_fill_enabled(enabled);
    }

    fn fill_strategy(&self) -> FillStrategy {
        self.fill_strategy()
    }

    fn set_fill_strategy(&self, strategy: FillStrategy) {
        self.set_fill_strategy(strategy);
    }

    fn natural_child_size(&self) -> bool {
        self.natural_child_size_enabled()
    }

    fn set_natural_child_size(&self, enabled: bool) {
        self.set_natural_child_size_enabled(enabled);
    }

    fn measure_rotated_bounds(&self) -> bool {
        self.measure_rotated_bounds_enabled()
    }

    fn set_measure_rotated_bounds(&self, enabled: bool) {
        self.set_measure_rotated_bounds_enabled(enabled);
    }

    fn input_region(&self) -> bool {
        self.input_region_enabled()
    }

    fn set_input_region(&self, enabled: bool) {
        self.set_input_region_enabled(enabled);
    }

    fn capabilities(&self) -> RotationCapabilities {
        RotationCapabilities::ALL
    }

    /// `RotationMode` - the widget accepts any angle.
    fn rotation_mode(&self) -> RotationMode {
        RotationMode::Free
    }

    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let layout = self.rotated_layout()?;
        let callback = Rc::new(callback);
        let widget_handler = {
            let callback = Rc::clone(&callback);
            self.connect_notify_local(None, move |_, pspec| {
                if let Ok(name) = PspecName::try_new(pspec.name()) {
                    callback(name);
                }
            })
        };
        let layout_handler = {
            let callback = Rc::clone(&callback);
            layout.connect_notify_local(None, move |_, pspec| {
                if let Ok(name) = PspecName::try_new(pspec.name()) {
                    callback(name);
                }
            })
        };
        let widget = self.downgrade();
        let layout = layout.downgrade();
        Some(Box::new(move || {
            if let Some(widget) = widget.upgrade() {
                widget.disconnect(widget_handler);
            }
            if let Some(layout) = layout.upgrade() {
                layout.disconnect(layout_handler);
            }
        }))
    }
}
