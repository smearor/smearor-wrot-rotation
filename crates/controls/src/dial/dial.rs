//! `RotationDial` - the free-rotation knob: a rim, snap markers and
//! a needle bound live to a `RotationBackend`.

use super::state::DEFAULT_MAGNET;
use super::state::DialState;
use crate::counter_rotation::CounterRotation;
use glib::Propagation;
use gtk4::DrawingArea;
use gtk4::EventControllerLegacy;
use gtk4::GestureRotate;
use gtk4::gdk::Event;
use gtk4::gdk::EventType;
use gtk4::graphene::Point;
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
            frame_arcs: Cell::new(false),
            pointer_anchor: Cell::new(None),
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

    /// The active [`CounterRotation`] mode.
    pub fn counter_rotation(&self) -> CounterRotation {
        self.state.counter.get()
    }

    /// Draws world- and view-coloured arcs outside the rim showing
    /// `P` (screen-up to the parent's up) and the needle's screen
    /// position - a teaching overlay for the counter frames.
    pub fn with_frame_arcs(self, enabled: bool) -> Self {
        self.set_frame_arcs(enabled);
        self
    }

    /// Runtime variant of [`with_frame_arcs`](Self::with_frame_arcs).
    pub fn set_frame_arcs(&self, enabled: bool) {
        self.state.frame_arcs.set(enabled);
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

    /// One pointer points the needle at the pointer, a two-finger
    /// twist turns it relative. The single-pointer path tracks raw
    /// `EventControllerLegacy` events rather than `GestureDrag` - a
    /// `Gesture` claims its sequence, and a claimed first finger would
    /// starve `GestureRotate` of its pair whenever the two fingers
    /// land one after the other.
    fn setup_gestures(&self) {
        let rotate = GestureRotate::new();
        // The backend rotation at gesture begin - the twist applies
        // the pair's surface-space delta against that anchor.
        let anchors = Rc::new(Cell::new(None));
        // The pair angle at this gesture's first event - the twist
        // delta is measured against it ourselves. GTK's cumulative
        // `angle_delta` silently resets its reference mid-gesture
        // when the sequence pair changes, which would snap the needle
        // back to the begin anchor.
        let angle_ref = Rc::new(Cell::new(None));
        rotate.connect_begin({
            let anchors = anchors.clone();
            let angle_ref = angle_ref.clone();
            let state = self.state.clone();
            move |_, _| {
                anchors.set(Some(state.backend.rotation()));
                angle_ref.set(None);
            }
        });
        rotate.connect_angle_changed({
            let state = self.state.clone();
            move |_, angle, _delta| {
                if !state.dial_sensitive() {
                    return;
                }
                let angle = RotationRad::new(angle);
                let reference = angle_ref.get().unwrap_or_else(|| {
                    angle_ref.set(Some(angle));
                    angle
                });
                let delta = reference.signed_delta_to(angle);
                if let Some(value) = anchors.get().and_then(|begin| state.value_for_twist(delta, begin)) {
                    state.backend.set_rotation(value);
                }
            }
        });
        self.widget.add_controller(rotate);

        // Single-pointer pointing: tracks exactly one press sequence;
        // a second sequence's TouchBegin aborts tracking so the rotate
        // owns the pair unambiguously.
        let pointers = Cell::new(0u8);
        let tracking = Cell::new(false);
        let legacy = EventControllerLegacy::new();
        legacy.connect_event({
            let widget = self.widget.clone();
            let state = self.state.clone();
            move |_, event| {
                // The pointer's angle at `event`, measured twice: in
                // dial space (the needle's own frame, for the absolute
                // pointing write) and in surface space (the gesture
                // anchor - a still pointer's surface angle stays put
                // no matter how the widget transform moves under it).
                // `event.position()` is in surface coordinates, so the
                // dial angle rides `compute_point` through the full
                // widget transform - rotation-aware, not just offset.
                let point = |event: &Event| {
                    let Some((x, y)) = event.position() else {
                        return;
                    };
                    let Some(native) = widget.native() else {
                        return;
                    };
                    let (widget_x, widget_y) = native
                        .compute_point(&widget, &Point::new(x as f32, y as f32))
                        .map(|point| (point.x() as f64, point.y() as f64))
                        .unwrap_or((x, y));
                    let center = Vec2::<Pixels>::new(widget.width() as f64 / 2.0, widget.height() as f64 / 2.0);
                    let widget_angle = RotationRad::new((widget_x - center.x).atan2(-(widget_y - center.y)));
                    let surface_angle = widget
                        .compute_point(&native, &Point::new(center.x as f32, center.y as f32))
                        .map(|center| RotationRad::new((x - center.x() as f64).atan2(-(y - center.y() as f64))));
                    let Some(surface_angle) = surface_angle else {
                        return;
                    };
                    if let Some(value) = state.value_for_pointer(widget_angle, surface_angle) {
                        state.backend.set_rotation(value);
                    }
                };
                match event.event_type() {
                    // Touch presses never write - the first finger of a
                    // two-finger twist must not jump the needle. A tap
                    // writes on release, a drag on TouchUpdate.
                    EventType::TouchBegin => {
                        pointers.set(pointers.get() + 1);
                        tracking.set(pointers.get() == 1 && state.dial_sensitive());
                        if !tracking.get() {
                            state.end_pointer();
                        }
                    }
                    // The pointer has no pair to compete with - a tap
                    // points the needle straight away.
                    EventType::ButtonPress => {
                        pointers.set(pointers.get() + 1);
                        tracking.set(pointers.get() == 1 && state.dial_sensitive());
                        if tracking.get() {
                            point(event);
                        }
                    }
                    EventType::TouchUpdate | EventType::MotionNotify if tracking.get() => point(event),
                    EventType::TouchEnd if tracking.get() => {
                        point(event);
                        pointers.set(pointers.get().saturating_sub(1));
                        tracking.set(false);
                        state.end_pointer();
                    }
                    EventType::TouchEnd | EventType::TouchCancel | EventType::ButtonRelease => {
                        pointers.set(pointers.get().saturating_sub(1));
                        tracking.set(false);
                        state.end_pointer();
                    }
                    _ => {}
                }
                Propagation::Proceed
            }
        });
        self.widget.add_controller(legacy);
    }
}
