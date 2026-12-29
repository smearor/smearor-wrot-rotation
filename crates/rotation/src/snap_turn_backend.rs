//! `SnapTurnBackend<T>` - a ready-made [`RotationBackend`] over a
//! shared `Rc<Cell<T>>` for apps whose orientation state lives outside
//! the [`RotationWidget`](crate::RotationWidget) (engine-driven apps
//! with their own orientation cell, e.g. a table turn the layout
//! toggles also write). [`OrientationTurnBackend`](crate::OrientationTurnBackend)
//! wraps it for the fixed landscape/portrait vocabulary.

use crate::backend::RotationBackend;
use crate::backend::WatchCallback;
use crate::snap_turn::SnapTurn;
use crate::widget::property_name;
use smearor_commons_contract::PspecName;
use smearor_commons_geometry::RotationRad;
use smearor_rotation_model::AllowedRotations;
use smearor_rotation_model::RotationCapabilities;
use smearor_rotation_model::RotationMode;
use std::cell::Cell;
use std::cell::RefCell;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::rc::Rc;

/// `io.smearor.Rotation1` on a shared `Rc<Cell<T>>` with a snap
/// vocabulary: `Rotation` maps onto the cell, `set_rotation` snaps to
/// the nearest position `allowed` lists (circular angular distance;
/// ties go to the earlier entry). A contract write IS the pick - it
/// runs `on_write` (sync UI state, disarm auto picks) and `persist`
/// like an in-app toggle, so a peer write and a click are
/// indistinguishable. `caps = ROTATION` alone; `rotation_mode` reports
/// `steps` and `allowed_rotations` the same `allowed` list - one
/// source for both the snap and the contract vocabulary.
///
/// The cell has no change signal: [`RotationBackend::poll`] diffs it
/// once per tick and fires the armed `watch` callback - it catches
/// contract writes, in-app picks and external writes alike. Echoed
/// writes leave the cell untouched, so nothing fires and the
/// report/forward loop stays closed.
///
/// An empty `allowed` reports `steps` with no positions - a fixed
/// orientation; `set_rotation` is then a no-op.
pub struct SnapTurnBackend<T: SnapTurn> {
    /// The app's shared orientation pick - toggles write it, tick and
    /// input handlers read it.
    orientation: Rc<Cell<T>>,
    /// The positions `set_rotation` snaps to - also the
    /// `AllowedRotations` contract vocabulary.
    allowed: Rc<[T]>,
    /// `allowed` as contract vocabulary - built once; the snap's
    /// nearest-position lookup and `allowed_rotations` both delegate
    /// to it, so snap and report share one distance definition.
    vocabulary: AllowedRotations,
    /// Reflects a contract pick in the app's own UI/state hooks.
    on_write: Rc<dyn Fn(T)>,
    /// Persists the whole setting set - the pick is a settings member.
    persist: Rc<dyn Fn()>,
    /// The armed `watch` callback - `None` until the service arms it.
    watch: Rc<RefCell<Option<WatchCallback>>>,
    /// The position the last `poll` saw.
    last: Cell<T>,
}

impl<T: SnapTurn> Debug for SnapTurnBackend<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SnapTurnBackend").finish()
    }
}

impl<T: SnapTurn> SnapTurnBackend<T> {
    /// A backend bound to `orientation`; `allowed` is the snap
    /// vocabulary (`T::ALL`-derived for the whole turn family, a
    /// subset like `[Deg0, Deg90]` for the real layouts only, an
    /// arbitrary `RotationRad` list for custom rasters). Contract
    /// writes reflect through `on_write` and pin through `persist`;
    /// pass no-op closures (`Rc::new(|_| {})`, `Rc::new(|| {})`) where
    /// a hook is not needed.
    pub fn new(orientation: Rc<Cell<T>>, allowed: &[T], on_write: Rc<dyn Fn(T)>, persist: Rc<dyn Fn()>) -> Self {
        // The diff seeds from the live cell - an unusual launch value
        // is not a change worth a `PropertiesChanged`.
        let last = Cell::new(orientation.get());
        Self {
            orientation,
            vocabulary: allowed.iter().map(|turn| turn.to_rotation_rad()).collect(),
            allowed: Rc::from(allowed),
            on_write,
            persist,
            watch: Rc::new(RefCell::new(None)),
            last,
        }
    }

    /// The `allowed` position `rotation` is circularly closest to;
    /// `None` for an empty vocabulary.
    fn nearest_allowed(&self, rotation: RotationRad) -> Option<T> {
        self.vocabulary.nearest_index(rotation).map(|index| self.allowed[index])
    }

    /// Fires `name` at the armed callback when `changed`.
    fn fire_if(&self, changed: bool, name: PspecName<'static>) {
        if changed && let Some(callback) = self.watch.borrow().as_ref() {
            callback(name);
        }
    }
}

impl<T: SnapTurn> RotationBackend for SnapTurnBackend<T> {
    fn rotation(&self) -> RotationRad {
        self.orientation.get().to_rotation_rad()
    }

    /// Snapped absolute write: the nearest `allowed` position wins.
    /// An unchanged snap returns early, so `poll` diffs nothing and
    /// the report/forward echo stays silent.
    fn set_rotation(&self, rotation: RotationRad) {
        let Some(turn) = self.nearest_allowed(rotation) else {
            return;
        };
        if self.orientation.get() == turn {
            return;
        }
        self.orientation.set(turn);
        (self.on_write)(turn);
        (self.persist)();
    }

    /// `RotationMode` - `steps`: `set_rotation` honors only the
    /// `allowed` positions.
    fn rotation_mode(&self) -> RotationMode {
        RotationMode::Steps
    }

    /// `AllowedRotations` - the same `allowed` list the snap uses.
    fn allowed_rotations(&self) -> AllowedRotations {
        self.vocabulary.clone()
    }

    fn capabilities(&self) -> RotationCapabilities {
        RotationCapabilities::ROTATION
    }

    /// The cell fires no signal - `poll` does the diffing; the
    /// returned closure disarms the callback.
    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let cell = self.watch.clone();
        *cell.borrow_mut() = Some(callback);
        Some(Box::new(move || *cell.borrow_mut() = None))
    }

    /// Diffs the cell once per scene tick and fires the armed
    /// callback when the position moved.
    fn poll(&self) {
        let turn = self.orientation.get();
        self.fire_if(turn != self.last.replace(turn), property_name::ROTATION);
    }
}

#[cfg(test)]
mod tests {
    use super::SnapTurnBackend;
    use crate::backend::RotationBackend;
    use smearor_commons_geometry::QuarterTurn;
    use smearor_commons_geometry::RotationRad;
    use smearor_rotation_model::RotationMode;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn fixture(allowed: &[QuarterTurn]) -> (Rc<Cell<QuarterTurn>>, Rc<Cell<u32>>, SnapTurnBackend<QuarterTurn>) {
        let orientation = Rc::new(Cell::new(QuarterTurn::Deg0));
        let writes = Rc::new(Cell::new(0_u32));
        let callback_writes = Rc::clone(&writes);
        let persist_writes = Rc::clone(&writes);
        let backend = SnapTurnBackend::new(
            Rc::clone(&orientation),
            allowed,
            Rc::new(move |_| callback_writes.set(callback_writes.get() + 1)),
            Rc::new(move || persist_writes.set(persist_writes.get() + 1)),
        );
        (orientation, writes, backend)
    }

    /// `set_rotation` snaps to the nearest allowed position and
    /// reports `steps` + the same list.
    #[test]
    fn set_rotation_snaps_to_the_nearest_allowed_turn() {
        let (orientation, writes, backend) = fixture(&[QuarterTurn::Deg0, QuarterTurn::Deg90]);
        assert_eq!(backend.rotation_mode(), RotationMode::Steps);
        assert_eq!(backend.allowed_rotations().to_degrees_vec(), vec![QuarterTurn::Deg0.degrees(), QuarterTurn::Deg90.degrees()]);
        backend.set_rotation(RotationRad::from_degrees(200.0));
        assert_eq!(orientation.get(), QuarterTurn::Deg90);
        // 45 degrees is equidistant - the earlier `allowed` entry wins.
        backend.set_rotation(RotationRad::from_degrees(45.0));
        assert_eq!(orientation.get(), QuarterTurn::Deg0);
        backend.set_rotation(RotationRad::from_degrees(300.0));
        assert_eq!(orientation.get(), QuarterTurn::Deg0);
        assert_eq!(writes.get(), 4); // 2 picks x (on_write + persist)
    }

    /// An unchanged snap writes nothing - the echoed write stays
    /// silent in `poll`.
    #[test]
    fn unchanged_snap_is_echo_silent() {
        let (orientation, writes, backend) = fixture(&QuarterTurn::ALL);
        backend.set_rotation(RotationRad::from_degrees(10.0)); // snaps to Deg0 = current
        assert_eq!(orientation.get(), QuarterTurn::Deg0);
        assert_eq!(writes.get(), 0);
    }

    /// `poll` fires the armed `watch` callback only on a moved cell.
    #[test]
    fn poll_reports_only_real_moves() {
        let (orientation, _writes, backend) = fixture(&QuarterTurn::ALL);
        let fired = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&fired);
        let _guard = backend.watch(Box::new(move |name| sink.borrow_mut().push(name.as_str().to_string())));
        backend.poll();
        assert!(fired.borrow().is_empty());
        orientation.set(QuarterTurn::Deg180);
        backend.poll();
        assert_eq!(fired.borrow().as_slice(), ["rotation"]);
        // An echoed write that left the cell untouched fires nothing.
        backend.set_rotation(RotationRad::from_degrees(200.0)); // snaps to Deg180 = current
        backend.poll();
        assert_eq!(fired.borrow().as_slice(), ["rotation"]);
    }

    /// An empty vocabulary reports `steps` with no positions and
    /// `set_rotation` is a no-op.
    #[test]
    fn empty_vocabulary_is_fixed() {
        let (orientation, writes, backend) = fixture(&[]);
        assert!(backend.allowed_rotations().as_slice().is_empty());
        backend.set_rotation(RotationRad::from_degrees(90.0));
        assert_eq!(orientation.get(), QuarterTurn::Deg0);
        assert_eq!(writes.get(), 0);
    }

    /// `SnapTurnBackend<RotationRad>` serves arbitrary position sets -
    /// a 30-degree clock raster snaps like a turn family.
    #[test]
    fn rotation_rad_cells_serve_arbitrary_rasters() {
        let orientation = Rc::new(Cell::new(RotationRad::ZERO));
        let raster: Vec<RotationRad> = (0..12).map(|hour| RotationRad::from_degrees(hour * 30)).collect();
        let backend = SnapTurnBackend::new(Rc::clone(&orientation), &raster, Rc::new(|_| {}), Rc::new(|| {}));
        backend.set_rotation(RotationRad::from_degrees(250.0));
        assert_eq!(orientation.get(), RotationRad::from_degrees(240.0));
        assert_eq!(backend.allowed_rotations().to_degrees_vec(), raster.iter().map(|a| a.to_degrees()).collect::<Vec<_>>());
    }
}
