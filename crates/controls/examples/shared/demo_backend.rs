//! `AdjustableBackend` - a `RotationBackend` whose mode, vocabularies
//! and value are all runtime-tunable, so the demo panels can poke at
//! every contract knob the controls consume.

use smearor_commons_contract::PspecName;
use smearor_commons_geometry::RotationRad;
use smearor_rotation_model::AllowedRotations;
use smearor_rotation_model::RotationMode;
use smearor_wrot_rotation::RotationBackend;
use smearor_wrot_rotation::WatchCallback;
use smearor_wrot_rotation::property_name;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

/// A `free`/`steps`-switchable backend: every setter fires the
/// matching `PspecName` at the armed `watch`, like a contract write
/// landing over `PropertiesChanged`.
pub struct AdjustableBackend {
    /// The current rotation value.
    rotation: Cell<RotationRad>,
    /// The reported `RotationMode`.
    mode: Cell<RotationMode>,
    /// The reported `AllowedRotations` vocabulary.
    allowed: RefCell<AllowedRotations>,
    /// The reported `PreferredRotations` soft targets.
    preferred: RefCell<AllowedRotations>,
    /// The armed watch callback - one slot, like the contract.
    watch: Rc<RefCell<Option<WatchCallback>>>,
}

impl AdjustableBackend {
    /// A `free`-mode backend at `rotation`.
    pub fn free(rotation: RotationRad) -> Rc<Self> {
        Self::new(RotationMode::Free, rotation)
    }

    /// A `steps`-mode backend snapping to `allowed`.
    pub fn steps(rotation: RotationRad, allowed: AllowedRotations) -> Rc<Self> {
        let backend = Self::new(RotationMode::Steps, rotation);
        *backend.allowed.borrow_mut() = allowed;
        backend
    }

    /// Shared constructor.
    fn new(mode: RotationMode, rotation: RotationRad) -> Rc<Self> {
        Rc::new(Self {
            rotation: Cell::new(rotation),
            mode: Cell::new(mode),
            allowed: RefCell::new(AllowedRotations::default()),
            preferred: RefCell::new(AllowedRotations::default()),
            watch: Rc::new(RefCell::new(None)),
        })
    }

    /// Fires `name` at the armed watch callback.
    fn fire(&self, name: PspecName<'static>) {
        if let Some(callback) = self.watch.borrow().as_ref() {
            callback(name);
        }
    }

    /// Switches the reported mode; fires `rotation-mode`.
    pub fn set_mode(&self, mode: RotationMode) {
        self.mode.set(mode);
        self.fire(property_name::ROTATION_MODE);
    }

    /// Replaces the `AllowedRotations` vocabulary; fires
    /// `allowed-rotations`.
    pub fn set_allowed(&self, allowed: AllowedRotations) {
        *self.allowed.borrow_mut() = allowed;
        self.fire(property_name::ALLOWED_ROTATIONS);
    }

    /// Replaces the `PreferredRotations` soft targets; fires
    /// `preferred-rotations`.
    pub fn set_preferred(&self, preferred: AllowedRotations) {
        *self.preferred.borrow_mut() = preferred;
        self.fire(property_name::PREFERRED_ROTATIONS);
    }
}

impl std::fmt::Debug for AdjustableBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AdjustableBackend").finish()
    }
}

impl RotationBackend for AdjustableBackend {
    fn rotation(&self) -> RotationRad {
        self.rotation.get()
    }

    fn set_rotation(&self, rotation: RotationRad) {
        if self.rotation.replace(rotation) != rotation {
            self.fire(property_name::ROTATION);
        }
    }

    fn rotation_mode(&self) -> RotationMode {
        self.mode.get()
    }

    fn allowed_rotations(&self) -> AllowedRotations {
        self.allowed.borrow().clone()
    }

    fn preferred_rotations(&self) -> AllowedRotations {
        self.preferred.borrow().clone()
    }

    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        *self.watch.borrow_mut() = Some(callback);
        Some(Box::new(|| {}))
    }
}
