//! `RotationDial` - the free-rotation knob: a rim, snap markers and
//! a needle bound live to a `RotationBackend`.

use super::state::DEFAULT_MAGNET;
use super::state::DialState;
use crate::counter_rotation::CounterRotation;
use gtk4::DrawingArea;
use gtk4::GestureDrag;
use gtk4::GestureRotate;
use gtk4::prelude::*;
use smearor_commons_drawing::gtk::drawing_target;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;
use smearor_wrot_rotation::RotationBackend;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

/// The dial's minimum pixel extent.
const MIN_SIZE: Size<i32> = Size::new(96, 96);

/// A rotary control for `Rotation1`'s `Rotation` value: the needle
/// shows `backend.rotation()`, a pointer dragged around the rim
/// writes `set_rotation`, and the reported vocabulary drives both
/// the markings and the snap behavior.
///
/// - `steps`: tick bars at every `AllowedRotations` position; the
///   needle snaps to the nearest one.
/// - `free`: `PreferredRotations` draw as hollow dots; a drag inside
///   the [`magnet`](Self::with_magnet) radius pulls toward them but
///   never blocks positions outside it.
/// - `none` or a fixed `steps` vocabulary: the dial is insensitive.
///
/// [`CounterRotation`] optionally rotates the painted content back so
/// the dial stays upright when it sits inside the rotated subtree it
/// controls.
#[derive(Clone)]
pub struct RotationDial {
    /// The widget to pack into layouts.
    pub widget: DrawingArea,
    /// The shared state.
    state: Rc<DialState>,
}

impl RotationDial {
    /// A dial bound to `backend`; subscribes `watch` so contract
    /// writes and gestures repaint the needle.
    pub fn new(backend: Rc<dyn RotationBackend>) -> Self {
        let state = Rc::new(DialState {
            backend: backend.clone(),
            counter: Cell::new(CounterRotation::None),
            counter_source: RefCell::new(None),
            magnet: Cell::new(DEFAULT_MAGNET),
            snapped: Cell::new(None),
            watch: RefCell::new(None),
        });
        let widget = drawing_target(Some(MIN_SIZE), {
            let state = state.clone();
            move |target| {
                let size = target.size();
                let _ = state.draw(target, Vec2::<Pixels>::new(size.x as f64, size.y as f64));
            }
        });
        state.watch.replace(backend.watch(Box::new({
            let widget = widget.clone();
            let state = state.clone();
            move |_name| {
                widget.queue_draw();
                widget.set_sensitive(state.dial_sensitive());
            }
        })));
        let dial = Self { widget, state };
        dial.widget.set_sensitive(dial.state.dial_sensitive());
        dial.setup_gestures();
        dial
    }

    /// Compensates the applied parent rotation: `View` keeps the whole
    /// dial upright for the viewer, `World` keeps only the chrome
    /// upright and anchors the needle to the parent's frame -
    /// [`CounterRotation`] carries the semantics. The compensated
    /// rotation defaults to the backend's own `rotation()` - the
    /// dial-controls-its-own-view case.
    pub fn with_counter_rotation(self, mode: CounterRotation) -> Self {
        self.set_counter_rotation(mode);
        self
    }

    /// Runtime variant of [`with_counter_rotation`](Self::with_counter_rotation).
    pub fn set_counter_rotation(&self, mode: CounterRotation) {
        self.state.counter.set(mode);
        self.widget.queue_draw();
    }

    /// Redirects the compensated rotation source - for dials sitting
    /// inside a rotated parent but controlling a different object's
    /// rotation.
    pub fn with_counter_source(self, source: Rc<dyn Fn() -> RotationRad>) -> Self {
        self.set_counter_source(source);
        self
    }

    /// Runtime variant of [`with_counter_source`](Self::with_counter_source).
    pub fn set_counter_source(&self, source: Rc<dyn Fn() -> RotationRad>) {
        self.state.counter_source.replace(Some(source));
        self.widget.queue_draw();
    }

    /// The `free`-mode magnet radius around `PreferredRotations`
    /// targets - default `7.5°`; a drag leaving `radius * 1.5`
    /// releases the held target.
    pub fn with_magnet(self, radius: RotationRad) -> Self {
        self.set_magnet(radius);
        self
    }

    /// Runtime variant of [`with_magnet`](Self::with_magnet).
    pub fn set_magnet(&self, radius: RotationRad) {
        self.state.magnet.set(radius);
        self.widget.queue_draw();
    }

    /// One finger points the needle at the pointer, a two-finger
    /// twist turns it relative - both grouped so the pair-claim wins
    /// over the single-finger drag.
    fn setup_gestures(&self) {
        let drag = GestureDrag::new();
        drag.connect_drag_update({
            let widget = self.widget.clone();
            let state = self.state.clone();
            move |gesture, offset_x, offset_y| {
                if !state.dial_sensitive() {
                    return;
                }
                let Some((start_x, start_y)) = gesture.start_point() else {
                    return;
                };
                let center = Vec2::<Pixels>::new(widget.width() as f64 / 2.0, widget.height() as f64 / 2.0);
                let pointer = RotationRad::new((start_x + offset_x - center.x).atan2(-(start_y + offset_y - center.y)));
                if let Some(value) = state.value_for_pointer(pointer) {
                    state.backend.set_rotation(value);
                }
            }
        });
        let rotate = GestureRotate::new();
        // `(rotation, parent)` captured at gesture begin - the twist
        // applies deltas against those anchors.
        let anchors = Rc::new(Cell::new(None));
        rotate.connect_begin({
            let anchors = anchors.clone();
            let state = self.state.clone();
            move |_, _| anchors.set(Some((state.backend.rotation(), state.parent_rotation())))
        });
        rotate.connect_angle_changed({
            let state = self.state.clone();
            move |_, _angle, delta| {
                if !state.dial_sensitive() {
                    return;
                }
                if let Some(value) = anchors.get().and_then(|begin| state.value_for_twist(RotationRad::new(delta), begin)) {
                    state.backend.set_rotation(value);
                }
            }
        });
        rotate.group_with(&drag);
        self.widget.add_controller(drag);
        self.widget.add_controller(rotate);
    }
}
