use crate::backend::RotationBackend;
use crate::backend::WatchCallback;
use crate::control::imp::RotationControlImpl;
use glib::Object;
use glib::prelude::*;
use glib::subclass::prelude::*;
use smearor_commons_contract::PspecName;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_timing::Milliseconds;
use smearor_rotation_model::AllowedRotations;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::RotationCapabilities;
use smearor_rotation_model::RotationMode;
use std::rc::Rc;

glib::wrapper! {
    /// GObject adapter carrying the `io.smearor.Rotation1` core
    /// properties as bindable pspecs.
    ///
    /// Without a backend the control is standalone desired-state for UI
    /// binding - e.g. a controls card's toggles bound to
    /// `gesture-rotation-enabled`. With [`Self::set_backend`] every
    /// pspec setter delegates to the backend and `backend.watch`
    /// mirrors backend-originated changes back into `notify`, so
    /// bindings and the D-Bus service observe a single surface.
    /// `RotationControl` implements [`RotationBackend`] itself - the
    /// service sees no difference.
    pub struct RotationControl(ObjectSubclass<RotationControlImpl>);
}

impl RotationControl {
    /// The core contract properties a standalone control honors - the
    /// seven pspecs it carries.
    const CORE: RotationCapabilities = RotationCapabilities::ROTATION
        .union(RotationCapabilities::GESTURE_ROTATION)
        .union(RotationCapabilities::ANIMATIONS)
        .union(RotationCapabilities::ANIMATION_SPEED)
        .union(RotationCapabilities::ANIMATION_OVERSHOOT)
        .union(RotationCapabilities::ANIMATION_ZOOM)
        .union(RotationCapabilities::ANIMATION_KIND);

    /// A control without a backend - standalone desired-state.
    pub fn new() -> Self {
        Object::new()
    }

    /// Attaches `backend`: seeds the pspecs from its getters and arms
    /// `backend.watch` so backend-originated changes mirror into
    /// `notify`. `None` detaches - the cells keep their last state.
    pub fn set_backend(&self, backend: Option<Rc<dyn RotationBackend>>) {
        let imp = self.imp();
        imp.watch_guard.borrow_mut().take();
        *imp.backend.borrow_mut() = backend;
        imp.seed_from_backend();
        let Some(backend) = imp.backend.borrow().clone() else { return };
        let control = self.downgrade();
        *imp.watch_guard.borrow_mut() = backend.watch(Box::new(move |name| {
            if let Some(control) = control.upgrade() {
                control.imp().sync_from_backend(name);
            }
        }));
    }
}

impl Default for RotationControl {
    fn default() -> Self {
        Self::new()
    }
}

/// The control delegates to the attached backend and falls back to its
/// own pspec cells when standalone; `watch` reports every pspec change
/// (backend-originated syncs *and* local `set_property` writes) via
/// the control's `notify`, which `sync_from_backend` triggers on real
/// change.
impl RotationBackend for RotationControl {
    fn rotation(&self) -> RotationRad {
        self.imp()
            .backend
            .borrow()
            .as_ref()
            .map_or_else(|| self.rotation(), |backend| backend.rotation())
    }

    fn set_rotation(&self, rotation: RotationRad) {
        self.set_rotation(rotation);
    }

    fn gesture_rotation(&self) -> bool {
        self.imp()
            .backend
            .borrow()
            .as_ref()
            .map_or_else(|| self.gesture_rotation_enabled(), |backend| backend.gesture_rotation())
    }

    fn set_gesture_rotation(&self, enabled: bool) {
        self.set_gesture_rotation_enabled(enabled);
    }

    fn animations(&self) -> bool {
        self.imp()
            .backend
            .borrow()
            .as_ref()
            .map_or_else(|| self.animations_enabled(), |backend| backend.animations())
    }

    fn set_animations(&self, enabled: bool) {
        self.set_animations_enabled(enabled);
    }

    fn animation_speed_ms(&self) -> Milliseconds {
        self.imp()
            .backend
            .borrow()
            .as_ref()
            .map_or_else(|| Milliseconds::new(self.animation_speed_ms()), |backend| backend.animation_speed_ms())
    }

    fn set_animation_speed_ms(&self, ms: Milliseconds) {
        self.set_animation_speed_ms(ms.as_u64());
    }

    fn animation_overshoot(&self) -> Factor {
        self.imp()
            .backend
            .borrow()
            .as_ref()
            .map_or_else(|| self.animation_overshoot(), |backend| backend.animation_overshoot())
    }

    fn set_animation_overshoot(&self, value: Factor) {
        self.set_animation_overshoot(value);
    }

    fn animation_zoom(&self) -> ScaleFactor {
        self.imp()
            .backend
            .borrow()
            .as_ref()
            .map_or_else(|| self.animation_zoom(), |backend| backend.animation_zoom())
    }

    fn set_animation_zoom(&self, value: ScaleFactor) {
        self.set_animation_zoom(value);
    }

    fn animation_kind(&self) -> AnimationKind {
        self.imp()
            .backend
            .borrow()
            .as_ref()
            .map_or_else(|| self.animation_kind(), |backend| backend.animation_kind())
    }

    fn set_animation_kind(&self, kind: AnimationKind) {
        self.set_animation_kind(kind);
    }

    fn rotation_mode(&self) -> RotationMode {
        self.imp()
            .backend
            .borrow()
            .as_ref()
            .map_or(RotationMode::Free, |backend| backend.rotation_mode())
    }

    fn allowed_rotations(&self) -> AllowedRotations {
        self.imp()
            .backend
            .borrow()
            .as_ref()
            .map_or_else(AllowedRotations::default, |backend| backend.allowed_rotations())
    }

    fn preferred_rotations(&self) -> AllowedRotations {
        self.imp()
            .backend
            .borrow()
            .as_ref()
            .map_or_else(AllowedRotations::default, |backend| backend.preferred_rotations())
    }

    fn capabilities(&self) -> RotationCapabilities {
        self.imp().backend.borrow().as_ref().map_or(Self::CORE, |backend| backend.capabilities())
    }

    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let callback = Rc::new(callback);
        let handler = self.connect_notify_local(None, move |_, pspec| {
            if let Ok(name) = PspecName::try_new(pspec.name()) {
                callback(name);
            }
        });
        let control = self.downgrade();
        Some(Box::new(move || {
            if let Some(control) = control.upgrade() {
                control.disconnect(handler);
            }
        }))
    }
}
