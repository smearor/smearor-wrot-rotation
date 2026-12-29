//! `OrientationTurnBackend` - the [`SnapTurnBackend`] specialization
//! for the table-orientation domain: content faces the viewer in
//! landscape or portrait, and that vocabulary is part of the type,
//! not something a consumer defines per app.

use crate::backend::RotationBackend;
use crate::backend::WatchCallback;
use crate::snap_turn_backend::SnapTurnBackend;
use smearor_commons_geometry::QuarterTurn;
use smearor_commons_geometry::RotationRad;
use smearor_rotation_model::AllowedRotations;
use smearor_rotation_model::RotationCapabilities;
use smearor_rotation_model::RotationMode;
use std::cell::Cell;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::rc::Rc;

/// The orientation positions - landscape (`Deg0`) and portrait
/// (`Deg90`), the two axis states a table pick offers. `Deg180` and
/// `Deg270` present the same axes upside-down and stay outside the
/// orientation vocabulary.
const ORIENTATION_TURNS: [QuarterTurn; 2] = [QuarterTurn::Deg0, QuarterTurn::Deg90];

/// `io.smearor.Rotation1` for landscape/portrait orientation picks.
/// Wraps [`SnapTurnBackend<QuarterTurn>`] with the orientation
/// vocabulary built in - a consumer binds its shared
/// `Rc<Cell<QuarterTurn>>` plus the write/persist hooks, while which
/// angles landscape and portrait mean is the backend's own
/// knowledge, so every orientation pick snaps to and reports the
/// same two positions.
pub struct OrientationTurnBackend {
    /// The snapping quarter-turn backend carrying the cell, the hooks
    /// and the fixed orientation vocabulary.
    inner: SnapTurnBackend<QuarterTurn>,
}

impl Debug for OrientationTurnBackend {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OrientationTurnBackend").finish()
    }
}

impl OrientationTurnBackend {
    /// A backend bound to `orientation`; the snap vocabulary is the
    /// built-in landscape/portrait pair. Contract writes reflect
    /// through `on_write` and pin through `persist`; pass no-op
    /// closures (`Rc::new(|_| {})`, `Rc::new(|| {})`) where a hook is
    /// not needed.
    pub fn new(orientation: Rc<Cell<QuarterTurn>>, on_write: Rc<dyn Fn(QuarterTurn)>, persist: Rc<dyn Fn()>) -> Self {
        Self {
            inner: SnapTurnBackend::new(orientation, &ORIENTATION_TURNS, on_write, persist),
        }
    }
}

impl RotationBackend for OrientationTurnBackend {
    fn rotation(&self) -> RotationRad {
        self.inner.rotation()
    }

    fn set_rotation(&self, rotation: RotationRad) {
        self.inner.set_rotation(rotation);
    }

    fn rotation_mode(&self) -> RotationMode {
        self.inner.rotation_mode()
    }

    fn allowed_rotations(&self) -> AllowedRotations {
        self.inner.allowed_rotations()
    }

    fn capabilities(&self) -> RotationCapabilities {
        self.inner.capabilities()
    }

    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        self.inner.watch(callback)
    }

    fn poll(&self) {
        self.inner.poll();
    }
}

#[cfg(test)]
mod tests {
    use super::OrientationTurnBackend;
    use crate::backend::RotationBackend;
    use smearor_commons_geometry::QuarterTurn;
    use smearor_commons_geometry::RotationRad;
    use smearor_rotation_model::RotationMode;
    use std::cell::Cell;
    use std::rc::Rc;

    /// The vocabulary is built in - the constructor takes no snap
    /// list, reports `steps` + `[0, 90]` and snaps every write.
    #[test]
    fn the_orientation_vocabulary_is_fixed() {
        let orientation = Rc::new(Cell::new(QuarterTurn::Deg0));
        let backend = OrientationTurnBackend::new(Rc::clone(&orientation), Rc::new(|_| {}), Rc::new(|| {}));
        assert_eq!(backend.rotation_mode(), RotationMode::Steps);
        assert_eq!(backend.allowed_rotations().to_degrees_vec(), vec![0.0, 90.0]);
        backend.set_rotation(RotationRad::from_degrees(200.0));
        assert_eq!(orientation.get(), QuarterTurn::Deg90);
        backend.set_rotation(RotationRad::from_degrees(300.0));
        assert_eq!(orientation.get(), QuarterTurn::Deg0);
    }
}
