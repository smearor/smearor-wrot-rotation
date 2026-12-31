//! `SpinBackend` - a ready-made [`RotationBackend`] over a shared
//! `Rc<RefCell<S>>` board-spin source for apps whose board rotation
//! lives inside the simulation's layout: the spin is a layout
//! offset drawing and hit tests share, and both contract writes
//! and touch twists write the source. [`SnapTurnBackend`](crate::SnapTurnBackend)
//! is the sibling for cell-held discrete orientations.

use crate::backend::RotationBackend;
use crate::backend::WatchCallback;
use crate::widget::property_name;
use smearor_commons_contract::PspecName;
use smearor_commons_geometry::RotationRad;
use smearor_rotation_model::BoardSpinSource;
use smearor_rotation_model::RotationCapabilities;
use std::cell::Cell;
use std::cell::RefCell;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::rc::Rc;

/// `io.smearor.Rotation1` on a shared `Rc<RefCell<S>>` board-spin
/// source: `Rotation` maps onto `spin()`/`set_spin()` - absolute
/// writes, ungated, the contract `Set` IS the pick - and
/// `GestureRotation` maps onto `rotate_enabled()`/
/// `set_rotate_enabled()`, the board's twist power. `caps =
/// ROTATION | GESTURE_ROTATION` - the filtered XML keeps
/// `Rotation`/`GestureRotation`, their accessors plus `RotateBy`,
/// `RotationChanged` and the always-declared `SupportedProperties`.
///
/// A power write persists like an in-app pick through `persist`.
/// `mirror` optionally forwards a moved spin to a second consumer -
/// e.g. the card camera of a floating board whose ring should turn
/// with the disc.
///
/// The source has no change signal: [`RotationBackend::poll`] diffs
/// spin and the power flag once per tick and fires the armed `watch`
/// callback - it catches contract writes, touch twists and card
/// picks alike. Echoed writes leave the source untouched, so nothing
/// fires and the report/forward loop stays closed.
pub struct SpinBackend<S: BoardSpinSource> {
    /// The game's spin source - typically the `Rc<RefCell<_>>`
    /// around the simulation.
    source: Rc<RefCell<S>>,
    /// Forwards a moved spin to a second view consumer - a floating
    /// board's card camera, say.
    mirror: Option<Rc<dyn Fn(RotationRad)>>,
    /// Persists the whole setting set - the power flag is a settings
    /// member, a contract write persists like a card pick.
    persist: Rc<dyn Fn()>,
    /// The armed `watch` callback - `None` until the service arms it.
    watch: Rc<RefCell<Option<WatchCallback>>>,
    /// The spin the last `poll` saw.
    last_spin: Cell<RotationRad>,
    /// The power flag the last `poll` saw.
    last_gesture: Cell<bool>,
}

impl<S: BoardSpinSource> Debug for SpinBackend<S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpinBackend").finish()
    }
}

impl<S: BoardSpinSource> SpinBackend<S> {
    /// A backend bound to `source`; power writes persist through
    /// `persist` - pass a no-op closure (`Rc::new(|| {})`) where a
    /// hook is not needed. The diff seeds from the live state: an
    /// unusual launch value is not a change worth a
    /// `PropertiesChanged`.
    pub fn new(source: Rc<RefCell<S>>, persist: Rc<dyn Fn()>) -> Self {
        let (spin, gesture) = {
            let source = source.borrow();
            (source.spin(), source.rotate_enabled())
        };
        Self {
            source,
            mirror: None,
            persist,
            watch: Rc::new(RefCell::new(None)),
            last_spin: Cell::new(spin),
            last_gesture: Cell::new(gesture),
        }
    }

    /// Forwards every moved spin to `mirror` inside `poll` - a
    /// second consumer riding the same camera, e.g. the card ring
    /// of a floating board turning with the disc.
    pub fn with_mirror(mut self, mirror: impl Fn(RotationRad) + 'static) -> Self {
        self.mirror = Some(Rc::new(mirror));
        self
    }

    /// Fires `name` at the armed callback when `changed`.
    fn fire_if(&self, changed: bool, name: PspecName<'static>) {
        if changed && let Some(callback) = self.watch.borrow().as_ref() {
            callback(name);
        }
    }
}

impl<S: BoardSpinSource> RotationBackend for SpinBackend<S> {
    fn rotation(&self) -> RotationRad {
        self.source.borrow().spin()
    }

    /// Ungated absolute write - the contract `Set` IS the user's
    /// pick. `poll` mirrors the moved spin and reports it; an
    /// unchanged value diffs nothing, so the report/forward echo
    /// stays silent.
    fn set_rotation(&self, rotation: RotationRad) {
        self.source.borrow_mut().set_spin(rotation);
    }

    fn gesture_rotation(&self) -> bool {
        self.source.borrow().rotate_enabled()
    }

    /// Writes the power like a card pick: source write plus
    /// `persist`; an unchanged value does neither.
    fn set_gesture_rotation(&self, enabled: bool) {
        if self.gesture_rotation() == enabled {
            return;
        }
        self.source.borrow_mut().set_rotate_enabled(enabled);
        (self.persist)();
    }

    fn capabilities(&self) -> RotationCapabilities {
        RotationCapabilities::ROTATION.union(RotationCapabilities::GESTURE_ROTATION)
    }

    /// The source fires no signal - `poll` does the diffing; the
    /// returned closure disarms the callback.
    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let cell = self.watch.clone();
        *cell.borrow_mut() = Some(callback);
        Some(Box::new(move || *cell.borrow_mut() = None))
    }

    /// Diffs the watched state once per scene tick: a moved spin
    /// forwards to the `mirror` consumer and fires the armed
    /// callback for every property that moved.
    fn poll(&self) {
        let (spin, gesture) = {
            let source = self.source.borrow();
            (source.spin(), source.rotate_enabled())
        };
        let spin_changed = spin != self.last_spin.replace(spin);
        let gesture_changed = gesture != self.last_gesture.replace(gesture);
        if spin_changed && let Some(mirror) = &self.mirror {
            (mirror)(spin);
        }
        self.fire_if(spin_changed, property_name::ROTATION);
        self.fire_if(gesture_changed, property_name::GESTURE_ROTATION_ENABLED);
    }
}

#[cfg(test)]
mod tests {
    use super::SpinBackend;
    use crate::backend::RotationBackend;
    use smearor_commons_geometry::RotationRad;
    use smearor_rotation_model::BoardSpinSource;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// A cell-held spin source for the backend's contract behavior.
    struct MockSpin {
        /// The board's view rotation.
        spin: Cell<RotationRad>,
        /// The twist power flag.
        rotate: Cell<bool>,
    }

    impl BoardSpinSource for MockSpin {
        fn spin(&self) -> RotationRad {
            self.spin.get()
        }

        fn set_spin(&mut self, rotation: RotationRad) {
            self.spin.set(rotation);
        }

        fn rotate_enabled(&self) -> bool {
            self.rotate.get()
        }

        fn set_rotate_enabled(&mut self, enabled: bool) {
            self.rotate.set(enabled);
        }
    }

    fn fixture() -> (Rc<RefCell<MockSpin>>, Rc<Cell<u32>>, SpinBackend<MockSpin>) {
        let source = Rc::new(RefCell::new(MockSpin {
            spin: Cell::new(RotationRad::ZERO),
            rotate: Cell::new(false),
        }));
        let persists = Rc::new(Cell::new(0_u32));
        let persist_sink = Rc::clone(&persists);
        let backend = SpinBackend::new(Rc::clone(&source), Rc::new(move || persist_sink.set(persist_sink.get() + 1)));
        (source, persists, backend)
    }

    /// `Rotation` pins the source's spin absolutely; `poll` reports
    /// the moved value to the armed watch.
    #[test]
    fn rotation_pins_the_source_and_poll_reports() {
        let (source, _persists, backend) = fixture();
        let fired = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&fired);
        let _guard = backend.watch(Box::new(move |name| sink.borrow_mut().push(name.as_str().to_string())));

        backend.set_rotation(RotationRad::HALF_TURN);
        assert_eq!(source.borrow().spin.get(), RotationRad::HALF_TURN);
        backend.poll();
        assert_eq!(fired.borrow().as_slice(), ["rotation"]);
    }

    /// `GestureRotation` writes the power flag and persists - an
    /// unchanged write does neither.
    #[test]
    fn gesture_write_persists_and_echo_stays_silent() {
        let (_source, persists, backend) = fixture();
        assert!(!backend.gesture_rotation());
        backend.set_gesture_rotation(true);
        assert!(backend.gesture_rotation());
        assert_eq!(persists.get(), 1);
        backend.set_gesture_rotation(true);
        assert_eq!(persists.get(), 1);
    }

    /// `poll` fires both pspecs on their own moves and forwards a
    /// moved spin to the mirror consumer.
    #[test]
    fn poll_reports_each_property_and_mirrors_the_spin() {
        let (source, _persists, backend) = fixture();
        let mirrored = Rc::new(Cell::new(RotationRad::ZERO));
        let mirror_sink = Rc::clone(&mirrored);
        let backend = backend.with_mirror(move |spin| mirror_sink.set(spin));
        let fired = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&fired);
        let _guard = backend.watch(Box::new(move |name| sink.borrow_mut().push(name.as_str().to_string())));

        backend.poll();
        assert!(fired.borrow().is_empty());

        source.borrow_mut().spin.set(RotationRad::QUARTER_TURN);
        source.borrow_mut().rotate.set(true);
        backend.poll();
        assert_eq!(mirrored.get(), RotationRad::QUARTER_TURN);
        assert_eq!(fired.borrow().as_slice(), ["rotation", "gesture-rotation-enabled"]);
    }
}
