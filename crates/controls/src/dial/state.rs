//! `DialState` - the shared state behind [`RotationDial`](super::RotationDial)'s
//! clone handle: backend binding, counter-rotation frame, magnetism
//! and the watch lifetime.

use crate::counter_rotation::CounterRotation;
use crate::icon_color::IconColor;
use crate::icon_color::icon_color;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_drawing::Cap;
use smearor_commons_drawing::Compass;
use smearor_commons_drawing::ControlState;
use smearor_commons_drawing::DrawControlOps;
use smearor_commons_drawing::DrawPrimitiveOps;
use smearor_commons_drawing::FillPolygon;
use smearor_commons_drawing::StrokeArc;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use smearor_rotation_model::RotationMode;
use smearor_wrot_rotation::RotationBackend;
use std::cell::Cell;
use std::cell::RefCell;
use std::f64::consts::FRAC_PI_2;
use std::f64::consts::PI;
use std::rc::Rc;

/// The default angular radius inside which a `free`-mode drag
/// magnetizes to a `PreferredRotations` target (`7.5°`).
pub(super) const DEFAULT_MAGNET: RotationRad = RotationRad::new(PI / 24.0);
/// Leaving this multiple of the magnet radius releases a held
/// target - hysteresis so the needle does not jitter on the edge.
const RELEASE_FACTOR: f64 = 1.5;
/// Dial-space directions (rotation value, `0` = up, clockwise) map
/// into the [`Compass`] spec's convention (`0` = right, clockwise)
/// by this offset.
const UP_TO_RIGHT: RotationRad = RotationRad::new(-FRAC_PI_2);

/// The shared dial state behind
/// [`RotationDial`](super::RotationDial)'s clone handle.
pub(super) struct DialState {
    /// The backend the dial reads and writes.
    pub(super) backend: Rc<dyn RotationBackend>,
    /// How painted content compensates the applied rotation.
    pub(super) counter: Cell<CounterRotation>,
    /// The applied rotation `counter` compensates - defaults to the
    /// backend's own rotation.
    pub(super) counter_source: RefCell<Option<Rc<dyn Fn() -> RotationRad>>>,
    /// The `free`-mode magnet radius around `PreferredRotations`.
    pub(super) magnet: Cell<RotationRad>,
    /// The magnetized target while a drag holds it - the hysteresis
    /// memory.
    pub(super) snapped: Cell<Option<RotationRad>>,
    /// Draws world/view frame arcs outside the rim - a debugging and
    /// teaching overlay showing how the counter frames relate.
    pub(super) frame_arcs: Cell<bool>,
    /// Keeps the backend watch alive; dropping disconnects it.
    pub(super) watch: RefCell<Option<Box<dyn FnOnce()>>>,
}

impl DialState {
    /// The applied rotation `counter` compensates - the backend's own
    /// rotation unless `with_counter_source` redirects it (a dial
    /// controlling a different object than the view it sits in).
    pub(super) fn parent_rotation(&self) -> RotationRad {
        self.counter_source.borrow().as_ref().map_or_else(|| self.backend.rotation(), |source| source())
    }

    /// The angle the needle paints at in dial space. `View` shifts
    /// the value by `-parent` so it lands viewer-relative inside the
    /// counter-rotated chrome; `World`/`None` leave it anchored to
    /// the parent's frame (the painted-arrow look).
    pub(super) fn needle_angle(&self) -> RotationRad {
        let rotation = self.backend.rotation();
        if self.counter.get() == CounterRotation::View {
            rotation - self.parent_rotation()
        } else {
            rotation
        }
    }

    /// The backend value the widget-space pointer angle `pointer`
    /// addresses, snapped per rotation mode. The needle's widget-space
    /// position is `value - parent` for `View` and `value` for
    /// `World`/`None`, so the write inverts that frame offset - the
    /// needle lands under the pointer in dial space either way.
    pub(super) fn value_for_pointer(&self, pointer: RotationRad) -> Option<RotationRad> {
        let pointer = match self.counter.get() {
            CounterRotation::View => pointer + self.parent_rotation(),
            CounterRotation::None | CounterRotation::World => pointer,
        };
        self.snap(pointer)
    }

    /// The backend value a two-finger twist by `delta` from a gesture
    /// started at `begin` addresses. The pair's angle lives in widget
    /// space like a pointer's - `View` adds the parent's drift since
    /// the gesture began (its frame is the viewer's), `World`/`None`
    /// apply the delta raw. `begin` = `(rotation, parent)` captured
    /// at gesture start.
    pub(super) fn value_for_twist(&self, delta: RotationRad, begin: (RotationRad, RotationRad)) -> Option<RotationRad> {
        let (begin_value, begin_parent) = begin;
        let delta = match self.counter.get() {
            CounterRotation::View => delta + self.parent_rotation() - begin_parent,
            CounterRotation::None | CounterRotation::World => delta,
        };
        self.snap(begin_value + delta)
    }

    /// `value` snapped per rotation mode: `steps` to the nearest
    /// allowed position, `free` through the preferred-target magnet.
    fn snap(&self, value: RotationRad) -> Option<RotationRad> {
        match self.backend.rotation_mode() {
            RotationMode::None => None,
            RotationMode::Steps => self.backend.allowed_rotations().nearest(value),
            RotationMode::Free => Some(self.magnetize(value)),
        }
    }

    /// Screen-frame arcs pinned outside the rim: amber sweeps from
    /// screen-up to the parent's up (`P`), blue from screen-up to the
    /// needle's screen position. Screen direction `x` sits at widget
    /// angle `x - P`, so both arcs start at `-P` in widget space.
    fn draw_frame_arcs<T: DrawPrimitiveOps + ?Sized>(&self, target: &mut T, face: Circle<Pixels>) -> Result<(), T::Error> {
        let parent = self.parent_rotation();
        let up = UP_TO_RIGHT - parent;
        let world_band = Circle::new(face.center, face.radius + 5.0);
        let view_band = Circle::new(face.center, face.radius + 11.0);
        self.draw_arc_arrow(target, world_band, up, UP_TO_RIGHT, icon_color(IconColor::World))?;
        self.draw_arc_arrow(target, view_band, up, UP_TO_RIGHT + self.needle_angle(), icon_color(IconColor::View))?;
        Ok(())
    }

    /// One frame arc and its arrowhead. `Arc` only sweeps the
    /// positive way around, so a negative span is drawn as the same
    /// rim section traversed the other way - the head still marks
    /// `to` and points along the sweep.
    fn draw_arc_arrow<T: DrawPrimitiveOps + ?Sized>(
        &self,
        target: &mut T,
        circle: Circle<Pixels>,
        from: RotationRad,
        to: RotationRad,
        color: Color<f64>,
    ) -> Result<(), T::Error> {
        let sweep = from.signed_delta_to(to);
        if sweep.abs() < RotationRad::from_degrees(1.0) {
            return Ok(());
        }
        let forward = sweep >= RotationRad::new(0.0);
        let arc = if forward { Arc::new(from, sweep) } else { Arc::new(to, -sweep) };
        target.stroke_arc(StrokeArc::new(circle, arc, color, Pixels::new(4.0f32), Alpha::OPAQUE).with_cap(Cap::Round))?;
        let end = circle.center + Vec2::<Pixels>::from_polar(circle.radius, to);
        let tangent = to + RotationRad::new(if forward { FRAC_PI_2 } else { -FRAC_PI_2 });
        let tip = end + Vec2::<Pixels>::from_polar(13.0, tangent);
        let wing_a = end + Vec2::<Pixels>::from_polar(6.4, to);
        let wing_b = end - Vec2::<Pixels>::from_polar(6.4, to);
        target.fill_polygon(FillPolygon::new(Polygon::new(vec![tip, wing_a, wing_b]), color, Alpha::OPAQUE))?;
        Ok(())
    }

    /// Whether the backend accepts rotation writes right now - `none`
    /// and fixed `steps` vocabularies take no input.
    pub(super) fn dial_sensitive(&self) -> bool {
        match self.backend.rotation_mode() {
            RotationMode::None => false,
            RotationMode::Steps => !self.backend.allowed_rotations().is_empty(),
            RotationMode::Free => true,
        }
    }

    /// Rim, markers and needle as one [`Compass`] spec - the chrome
    /// angles carry the counter-rotation, the needle its own frame.
    /// Dial-space directions (rotation value, `0` = up, clockwise)
    /// map into the spec's convention (`0` = right, clockwise) by
    /// [`UP_TO_RIGHT`].
    pub(super) fn draw<T: DrawControlOps + DrawPrimitiveOps + ?Sized>(&self, target: &mut T, size: Vec2<Pixels>) -> Result<(), T::Error> {
        let face = Circle::new(Vec2::<Pixels>::new(size.x / 2.0, size.y / 2.0), (size.x.min(size.y) / 2.0) - 20.0);
        let chrome = match self.counter.get() {
            CounterRotation::None => RotationRad::new(0.0),
            CounterRotation::View | CounterRotation::World => -self.parent_rotation(),
        };
        let offset = chrome + UP_TO_RIGHT;
        let ticks: Vec<RotationRad> = self.backend.allowed_rotations().as_slice().iter().map(|angle| *angle + offset).collect();
        let targets: Vec<RotationRad> = self.backend.preferred_rotations().as_slice().iter().map(|angle| *angle + offset).collect();
        let control = if self.dial_sensitive() {
            ControlState::Normal
        } else {
            ControlState::Disabled
        };
        target.draw_compass(Compass::new(
            face,
            &ticks,
            &targets,
            self.needle_angle() + UP_TO_RIGHT,
            control,
            icon_color(IconColor::Ink),
            icon_color(IconColor::Paper),
        ))?;
        if self.frame_arcs.get() {
            self.draw_frame_arcs(target, face)?;
        }
        Ok(())
    }

    /// Pulls `pointer` onto the nearest `PreferredRotations` target
    /// inside the magnet radius; a held target releases only outside
    /// `magnet * RELEASE_FACTOR`.
    fn magnetize(&self, pointer: RotationRad) -> RotationRad {
        let preferred = self.backend.preferred_rotations();
        let Some(nearest) = preferred.nearest(pointer) else {
            return pointer;
        };
        let engage = if self.snapped.get() == Some(nearest) {
            self.magnet.get() * RELEASE_FACTOR
        } else {
            self.magnet.get()
        };
        if pointer.signed_delta_to(nearest).abs() <= engage {
            self.snapped.set(Some(nearest));
            nearest
        } else {
            self.snapped.set(None);
            pointer
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::QuarterTurn;
    use smearor_rotation_model::AllowedRotations;
    use smearor_wrot_rotation::SnapTurnBackend;

    /// A `steps` backend snapping to the orientation vocabulary.
    fn steps_state() -> Rc<DialState> {
        let orientation = Rc::new(Cell::new(QuarterTurn::Deg0));
        let backend: Rc<dyn RotationBackend> =
            Rc::new(SnapTurnBackend::new(orientation, &[QuarterTurn::Deg0, QuarterTurn::Deg90], Rc::new(|_| {}), Rc::new(|| {})));
        Rc::new(DialState {
            backend,
            counter: Cell::new(CounterRotation::None),
            counter_source: RefCell::new(None),
            magnet: Cell::new(DEFAULT_MAGNET),
            snapped: Cell::new(None),
            frame_arcs: Cell::new(false),
            watch: RefCell::new(None),
        })
    }

    /// A `free` backend preferring quarter positions.
    #[derive(Debug)]
    struct FreeBackend {
        rotation: Cell<RotationRad>,
    }
    impl RotationBackend for FreeBackend {
        fn rotation(&self) -> RotationRad {
            self.rotation.get()
        }
        fn set_rotation(&self, rotation: RotationRad) {
            self.rotation.set(rotation);
        }
        fn rotation_mode(&self) -> RotationMode {
            RotationMode::Free
        }
        fn preferred_rotations(&self) -> AllowedRotations {
            AllowedRotations::of::<QuarterTurn>()
        }
    }

    fn free_state() -> Rc<DialState> {
        Rc::new(DialState {
            backend: Rc::new(FreeBackend {
                rotation: Cell::new(RotationRad::new(0.0)),
            }),
            counter: Cell::new(CounterRotation::None),
            counter_source: RefCell::new(None),
            magnet: Cell::new(DEFAULT_MAGNET),
            snapped: Cell::new(None),
            frame_arcs: Cell::new(false),
            watch: RefCell::new(None),
        })
    }

    fn deg(value: f64) -> RotationRad {
        RotationRad::from_degrees(value)
    }

    /// Sub-ulp radian arithmetic needs an epsilon compare.
    fn assert_near(actual: RotationRad, expected: RotationRad) {
        assert!(actual.signed_delta_to(expected).abs() < RotationRad::from_degrees(0.001), "{actual:?} != {expected:?}");
    }

    /// `steps` snaps the pointer to the nearest vocabulary position.
    #[test]
    fn steps_snaps_to_the_nearest_allowed() {
        let state = steps_state();
        assert_eq!(state.value_for_pointer(deg(80.0)), Some(deg(90.0)));
        assert_eq!(state.value_for_pointer(deg(10.0)), Some(deg(0.0)));
        // 200° is nearer to 90° than to 0°.
        assert_eq!(state.value_for_pointer(deg(200.0)), Some(deg(90.0)));
    }

    /// `free` leaves the pointer alone outside the magnet radius.
    #[test]
    fn free_keeps_off_target_positions() {
        let state = free_state();
        assert_eq!(state.value_for_pointer(deg(80.0)), Some(deg(80.0)));
    }

    /// Inside the magnet radius the pointer magnetizes to the
    /// preferred target.
    #[test]
    fn free_magnetizes_inside_the_radius() {
        let state = free_state();
        assert_eq!(state.value_for_pointer(deg(86.0)), Some(deg(90.0)));
    }

    /// A held target releases only past the hysteresis radius.
    #[test]
    fn held_magnet_releases_with_hysteresis() {
        let state = free_state();
        assert_eq!(state.value_for_pointer(deg(86.0)), Some(deg(90.0)));
        // 10° off - outside the 7.5° engage but inside the 11.25° release.
        assert_eq!(state.value_for_pointer(deg(80.0)), Some(deg(90.0)));
        // 12.5° off - released, free again.
        assert_eq!(state.value_for_pointer(deg(77.5)), Some(deg(77.5)));
    }

    /// `View` shifts the needle by `-parent`; `World`/`None` leave it
    /// parent-anchored.
    #[test]
    fn counter_rotation_frames_the_needle() {
        let state = free_state();
        state.backend.set_rotation(deg(45.0));
        state.counter_source.replace(Some(Rc::new(|| deg(30.0))));
        assert_near(state.needle_angle(), deg(45.0));
        state.counter.set(CounterRotation::View);
        assert_near(state.needle_angle(), deg(15.0));
        state.counter.set(CounterRotation::World);
        assert_near(state.needle_angle(), deg(45.0));
    }

    /// Pointer input inverts the needle's frame: the pointer arrives
    /// in widget space; `View` adds the parent back (needle at
    /// `value - parent` tracks the finger), `World`/`None` write it
    /// as-is (needle at `value`).
    #[test]
    fn counter_rotation_inverts_pointer_input() {
        let state = free_state();
        state.counter_source.replace(Some(Rc::new(|| deg(30.0))));
        state.counter.set(CounterRotation::View);
        // Outside every magnet radius - raw write, the frame offset
        // is what differs.
        state.magnet.set(RotationRad::new(0.0));
        assert_near(state.value_for_pointer(deg(80.0)).expect("free mode yields a value"), deg(110.0));
        state.counter.set(CounterRotation::World);
        assert_near(state.value_for_pointer(deg(80.0)).expect("free mode yields a value"), deg(80.0));
    }

    /// A two-finger twist applies its delta to the begin anchor.
    #[test]
    fn twist_turns_from_the_gesture_begin() {
        let state = free_state();
        state.backend.set_rotation(deg(10.0));
        state.magnet.set(RotationRad::new(0.0));
        let begin = (deg(10.0), deg(0.0));
        assert_near(state.value_for_twist(deg(40.0), begin).expect("free mode yields a value"), deg(50.0));
    }

    /// `View` adds the parent's drift since the gesture began;
    /// `World`/`None` take the widget-space delta raw.
    #[test]
    fn twist_frames_match_the_pointer_frames() {
        let state = free_state();
        state.backend.set_rotation(deg(10.0));
        state.magnet.set(RotationRad::new(0.0));
        state.counter_source.replace(Some(Rc::new(|| deg(35.0))));
        let begin = (deg(10.0), deg(30.0));
        state.counter.set(CounterRotation::View);
        // Twist +40, parent drifted +5 since begin: +45 total.
        assert_near(state.value_for_twist(deg(40.0), begin).expect("free mode yields a value"), deg(55.0));
        state.counter.set(CounterRotation::World);
        assert_near(state.value_for_twist(deg(40.0), begin).expect("free mode yields a value"), deg(50.0));
    }
}
