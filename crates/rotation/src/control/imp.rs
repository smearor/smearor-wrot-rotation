use crate::backend::RotationBackend;
use crate::control::control::RotationControl;
use crate::widget::property_name;
use glib::Properties;
use glib::prelude::*;
use glib::subclass::object::DerivedObjectProperties;
use glib::subclass::prelude::ObjectImpl;
use glib::subclass::prelude::ObjectSubclass;
use glib::subclass::prelude::ObjectSubclassExt;
use smearor_commons_animation::EasingFunction;
use smearor_commons_contract::PspecName;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_timing::Milliseconds;
use smearor_rotation_model::AnimationKind;
use std::cell::Cell;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

/// Implementation details of [`RotationControl`].
///
/// The pspecs hold the *desired* state; every setter delegates to the
/// attached [`RotationBackend`] so contract writes reach the engine or
/// widget behind the control. Backend-originated changes come back
/// through [`Self::sync_from_backend`], which writes the cells directly
/// - bypassing the setters so a backend echo cannot loop into a write.
#[derive(Properties)]
#[properties(wrapper_type = RotationControl)]
pub struct RotationControlImpl {
    /// `rotation` (d) - the current view orientation.
    #[property(get, set = Self::set_rotation, explicit_notify)]
    rotation: Cell<RotationRad>,
    /// `gesture-rotation-enabled` (b) - touch rotation gestures.
    #[property(get, set = Self::set_gesture_rotation_enabled, default = true, explicit_notify)]
    gesture_rotation_enabled: Cell<bool>,
    /// `animations-enabled` (b) - animated rotation transitions.
    #[property(get, set = Self::set_animations_enabled, explicit_notify)]
    animations_enabled: Cell<bool>,
    /// `animation-speed-ms` (t) - transition duration.
    #[property(get, set = Self::set_animation_speed_ms, name = "animation-speed-ms", explicit_notify)]
    animation_speed: Cell<u64>,
    /// `animation-overshoot` (d) - the rotation spring's overshoot.
    #[property(get, set = Self::set_animation_overshoot, default = EasingFunction::DEFAULT_OVERSHOOT, explicit_notify)]
    animation_overshoot: Cell<Factor>,
    /// `animation-zoom` (d) - scale at the dip of the zoom.
    #[property(get, set = Self::set_animation_zoom, default = 0.8, explicit_notify)]
    animation_zoom: Cell<ScaleFactor>,
    /// `animation-kind` (enum `AnimationKind`) - which transition runs.
    #[property(get, set = Self::set_animation_kind, explicit_notify, builder(AnimationKind::default()))]
    animation_kind: Cell<AnimationKind>,
    /// The backend the pspecs delegate to; `None` = standalone state.
    pub backend: RefCell<Option<Rc<dyn RotationBackend>>>,
    /// Drop guard of the armed `backend.watch` connection.
    pub watch_guard: RefCell<Option<Box<dyn FnOnce()>>>,
}

impl Default for RotationControlImpl {
    /// The pspec defaults matching the `#[property]` declarations -
    /// `RotationRad` has no `Default` impl, so the derive is not usable.
    fn default() -> Self {
        Self {
            rotation: Cell::new(RotationRad::new(0.0)),
            gesture_rotation_enabled: Cell::new(true),
            animations_enabled: Cell::new(false),
            animation_speed: Cell::new(0),
            animation_overshoot: Cell::new(Factor::new(EasingFunction::DEFAULT_OVERSHOOT)),
            animation_zoom: Cell::new(ScaleFactor::new(0.8)),
            animation_kind: Cell::new(AnimationKind::default()),
            backend: RefCell::new(None),
            watch_guard: RefCell::new(None),
        }
    }
}

impl fmt::Debug for RotationControlImpl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RotationControlImpl")
            .field("rotation", &self.rotation)
            .field("gesture_rotation_enabled", &self.gesture_rotation_enabled)
            .field("animations_enabled", &self.animations_enabled)
            .field("animation_speed", &self.animation_speed)
            .field("animation_overshoot", &self.animation_overshoot)
            .field("animation_zoom", &self.animation_zoom)
            .field("animation_kind", &self.animation_kind)
            .field("backend", &self.backend)
            .finish_non_exhaustive()
    }
}

impl RotationControlImpl {
    /// Stores the desired rotation and delegates to the backend.
    fn set_rotation(&self, rotation: RotationRad) {
        if self.rotation.replace(rotation) == rotation {
            return;
        }
        if let Some(backend) = self.backend.borrow().as_ref() {
            backend.set_rotation(rotation);
        }
        self.obj().notify_rotation();
    }

    /// Stores the flag and delegates to the backend.
    fn set_gesture_rotation_enabled(&self, enabled: bool) {
        if self.gesture_rotation_enabled.replace(enabled) == enabled {
            return;
        }
        if let Some(backend) = self.backend.borrow().as_ref() {
            backend.set_gesture_rotation(enabled);
        }
        self.obj().notify_gesture_rotation_enabled();
    }

    /// Stores the flag and delegates to the backend.
    fn set_animations_enabled(&self, enabled: bool) {
        if self.animations_enabled.replace(enabled) == enabled {
            return;
        }
        if let Some(backend) = self.backend.borrow().as_ref() {
            backend.set_animations(enabled);
        }
        self.obj().notify_animations_enabled();
    }

    /// Stores the duration and delegates to the backend.
    fn set_animation_speed_ms(&self, ms: u64) {
        if self.animation_speed.replace(ms) == ms {
            return;
        }
        if let Some(backend) = self.backend.borrow().as_ref() {
            backend.set_animation_speed_ms(Milliseconds::new(ms));
        }
        self.obj().notify_animation_speed_ms();
    }

    /// Stores the overshoot and delegates to the backend.
    fn set_animation_overshoot(&self, value: Factor) {
        if self.animation_overshoot.replace(value) == value {
            return;
        }
        if let Some(backend) = self.backend.borrow().as_ref() {
            backend.set_animation_overshoot(value);
        }
        self.obj().notify_animation_overshoot();
    }

    /// Stores the zoom factor and delegates to the backend.
    fn set_animation_zoom(&self, value: ScaleFactor) {
        if self.animation_zoom.replace(value) == value {
            return;
        }
        if let Some(backend) = self.backend.borrow().as_ref() {
            backend.set_animation_zoom(value);
        }
        self.obj().notify_animation_zoom();
    }

    /// Stores the animation kind and delegates to the backend.
    fn set_animation_kind(&self, kind: AnimationKind) {
        if self.animation_kind.replace(kind) == kind {
            return;
        }
        if let Some(backend) = self.backend.borrow().as_ref() {
            backend.set_animation_kind(kind);
        }
        self.obj().notify_animation_kind();
    }

    /// Mirrors `name`'s value from the backend into the pspec cell,
    /// notifying on real change. The backend stays the source of truth:
    /// this path bypasses the setters so a backend-originated change
    /// cannot loop back into a write.
    pub(crate) fn sync_from_backend(&self, name: PspecName<'static>) {
        let Some(backend) = self.backend.borrow().clone() else { return };
        match name {
            property_name::ROTATION => {
                let value = backend.rotation();
                if self.rotation.replace(value) != value {
                    self.obj().notify_rotation();
                }
            }
            property_name::GESTURE_ROTATION_ENABLED => {
                let value = backend.gesture_rotation();
                if self.gesture_rotation_enabled.replace(value) != value {
                    self.obj().notify_gesture_rotation_enabled();
                }
            }
            property_name::ANIMATIONS_ENABLED => {
                let value = backend.animations();
                if self.animations_enabled.replace(value) != value {
                    self.obj().notify_animations_enabled();
                }
            }
            property_name::ANIMATION_SPEED_MS => {
                let value = backend.animation_speed_ms().as_u64();
                if self.animation_speed.replace(value) != value {
                    self.obj().notify_animation_speed_ms();
                }
            }
            property_name::ANIMATION_OVERSHOOT => {
                let value = backend.animation_overshoot();
                if self.animation_overshoot.replace(value) != value {
                    self.obj().notify_animation_overshoot();
                }
            }
            property_name::ANIMATION_ZOOM => {
                let value = backend.animation_zoom();
                if self.animation_zoom.replace(value) != value {
                    self.obj().notify_animation_zoom();
                }
            }
            property_name::ANIMATION_KIND => {
                let value = backend.animation_kind();
                if self.animation_kind.replace(value) != value {
                    self.obj().notify_animation_kind();
                }
            }
            _ => {}
        }
    }

    /// Pulls every declared property from the backend into the pspec
    /// cells - runs on `set_backend` so `GetAll` reports live state
    /// from the start.
    pub(crate) fn seed_from_backend(&self) {
        for name in [
            property_name::ROTATION,
            property_name::GESTURE_ROTATION_ENABLED,
            property_name::ANIMATIONS_ENABLED,
            property_name::ANIMATION_SPEED_MS,
            property_name::ANIMATION_OVERSHOOT,
            property_name::ANIMATION_ZOOM,
            property_name::ANIMATION_KIND,
        ] {
            self.sync_from_backend(name);
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for RotationControlImpl {
    const NAME: &'static str = "SmearorRotationControl";
    type Type = RotationControl;
}

impl ObjectImpl for RotationControlImpl {
    fn properties() -> &'static [glib::ParamSpec] {
        Self::derived_properties()
    }

    fn property(&self, id: usize, pspec: &glib::ParamSpec) -> glib::Value {
        self.derived_property(id, pspec)
    }

    fn set_property(&self, id: usize, value: &glib::Value, pspec: &glib::ParamSpec) {
        self.derived_set_property(id, value, pspec);
    }
}
