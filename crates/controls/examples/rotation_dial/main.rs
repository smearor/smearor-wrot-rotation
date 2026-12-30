//! `RotationDial` showcase: a `free`/`steps`-switchable
//! `AdjustableBackend` inside a `RotationWidget` parent - the full
//! feature surface is live-tunable from the panel: `RotationMode`,
//! `AllowedRotations` tick vocabulary, `PreferredRotations` soft
//! targets, the magnet radius, `CounterRotation` mode and the
//! parent's own rotation.

#[allow(dead_code)]
#[path = "../shared/demo_backend.rs"]
mod demo_backend;
#[allow(dead_code)]
#[path = "../shared/scaffold.rs"]
mod scaffold;

use demo_backend::AdjustableBackend;
use gtk4::Box;
use gtk4::Button;
use gtk4::DropDown;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Scale;
use gtk4::SpinButton;
use gtk4::prelude::*;
use scaffold::frame_markers_css;
use scaffold::position_checks;
use scaffold::readout;
use scaffold::row;
use scaffold::run;
use scaffold::section;
use smearor_commons_geometry::QuarterTurn;
use smearor_commons_geometry::RotationRad;
use smearor_rotation_controls::CounterRotation;
use smearor_rotation_controls::RotationDial;
use smearor_rotation_model::AllowedRotations;
use smearor_rotation_model::RotationMode;
use smearor_wrot_rotation::RotationBackend;
use smearor_wrot_rotation::RotationWidget;
use smearor_wrot_rotation::SmearorRotation;
use std::rc::Rc;
use std::time::Duration;

fn main() -> glib::ExitCode {
    run("io.smearor.rotation.controls.dial", "Rotation Dial", build)
}

/// The stage and the parameter panel.
fn build() -> (gtk4::Widget, gtk4::Widget) {
    if let Some(display) = gtk4::gdk::Display::default() {
        let provider = gtk4::CssProvider::new();
        provider.load_from_string(frame_markers_css());
        gtk4::style_context_add_provider_for_display(&display, &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);
    }
    let adjustable = AdjustableBackend::free(RotationRad::new(0.0));
    let backend: Rc<dyn RotationBackend> = adjustable.clone();
    let dial = RotationDial::new(backend.clone());
    dial.widget.set_size_request(160, 160);
    // Frame arcs: amber = screen-up -> parent-up, blue = screen-up ->
    // needle's screen position.
    dial.set_frame_arcs(true);

    // The dial sits inside a rotating parent - the counter-rotation
    // source - so `View`/`World` become visible live. The parent's own
    // rotate gesture stays off: it claims the pair at Capture phase
    // and would rotate `P` while the dial's twist runs - two writers
    // on one gesture, hence jumps.
    let parent = RotationWidget::new(SmearorRotation::free(0.0))
        .with_animations_enabled(true)
        .with_gesture_rotation_enabled(false);
    // The world marker co-rotates with the parent surface.
    let world_marker = Label::new(Some("W"));
    world_marker.add_css_class("world-marker");
    world_marker.set_can_target(false);
    world_marker.set_halign(gtk4::Align::Center);
    world_marker.set_valign(gtk4::Align::Start);
    let content = gtk4::Overlay::new();
    content.set_child(Some(&dial.widget));
    content.add_overlay(&world_marker);
    // The parent's bounds, outlined - the rotating box `P` turns.
    // A border on the RotationWidget itself would sit outside the
    // rotation transform; inside the overlay it co-rotates.
    let parent_frame_box = Box::new(Orientation::Horizontal, 0);
    parent_frame_box.add_css_class("parent-frame");
    // Decoration only - gestures fall through to the dial.
    parent_frame_box.set_can_target(false);
    content.add_overlay(&parent_frame_box);
    parent.set_child(Some(&content));
    parent.set_size_request(320, 320);
    dial.set_counter_source({
        let parent = parent.clone();
        Rc::new(move || RotationBackend::rotation(&parent))
    });

    // The view marker is pinned to the screen - the viewer's frame.
    let view_marker = Label::new(Some("V"));
    view_marker.add_css_class("view-marker");
    view_marker.set_can_target(false);
    view_marker.set_halign(gtk4::Align::Center);
    view_marker.set_valign(gtk4::Align::Start);
    let stage = gtk4::Overlay::new();
    stage.set_child(Some(&parent));
    stage.add_overlay(&view_marker);

    // A second dial drives the parent's rotation - the live knob for
    // `P`. Its counter stays `None`: it sits at screen level.
    let parent_dial = RotationDial::new(Rc::new(parent.clone()));
    parent_dial.widget.set_size_request(110, 110);
    let parent_row = Box::new(Orientation::Horizontal, 10);
    parent_row.set_halign(gtk4::Align::Center);
    let parent_caption = Label::new(Some("P dial"));
    parent_caption.set_valign(gtk4::Align::Center);
    parent_row.append(&parent_caption);
    parent_row.append(&parent_dial.widget);

    let stage_box = Box::new(Orientation::Vertical, 18);
    stage_box.append(&stage);
    stage_box.append(&parent_row);
    parent.set_halign(gtk4::Align::Center);

    let panel = panel(&dial, &backend, &adjustable, &parent);
    (stage_box.upcast(), panel.upcast())
}

/// All live-tunable contract and dial parameters.
fn panel(dial: &RotationDial, backend: &Rc<dyn RotationBackend>, adjustable: &Rc<AdjustableBackend>, parent: &RotationWidget) -> gtk4::Widget {
    let panel = Box::new(Orientation::Vertical, 12);
    panel.set_valign(gtk4::Align::Start);

    // Contract: mode switch, live value, raw writes.
    let (contract_frame, contract_box) = section("Contract");
    let mode = DropDown::from_strings(&["none", "steps", "free"]);
    mode.set_selected(2);
    mode.connect_selected_notify({
        let adjustable = adjustable.clone();
        move |dropdown| {
            adjustable.set_mode(match dropdown.selected() {
                0 => RotationMode::None,
                1 => RotationMode::Steps,
                _ => RotationMode::Free,
            });
        }
    });
    contract_box.append(&row("RotationMode", &mode));
    contract_box.append(&row("Rotation", &readout(backend)));
    let write = Box::new(Orientation::Horizontal, 6);
    let spin = SpinButton::with_range(-720.0, 720.0, 5.0);
    let set = Button::with_label("set_rotation");
    set.connect_clicked({
        let backend = backend.clone();
        let spin = spin.clone();
        move |_| backend.set_rotation(RotationRad::from_degrees(spin.value()))
    });
    write.append(&spin);
    write.append(&set);
    contract_box.append(&write);
    panel.append(&contract_frame);

    // Vocabularies: ticks drive steps-snapping, dots drive the magnet.
    let (allowed_frame, allowed_box) = section("AllowedRotations (steps ticks)");
    allowed_box.append(&position_checks({
        let adjustable = adjustable.clone();
        move |allowed| adjustable.set_allowed(allowed)
    }));
    panel.append(&allowed_frame);
    let (preferred_frame, preferred_box) = section("PreferredRotations (soft dots)");
    preferred_box.append(&position_checks({
        let adjustable = adjustable.clone();
        move |preferred| adjustable.set_preferred(preferred)
    }));
    panel.append(&preferred_frame);
    adjustable.set_allowed(AllowedRotations::of::<QuarterTurn>());
    adjustable.set_preferred(AllowedRotations::of::<QuarterTurn>());

    // Dial parameters.
    let (dial_frame, dial_box) = section("Dial");
    let counter = DropDown::from_strings(&["None", "View", "World"]);
    counter.connect_selected_notify({
        let dial = dial.clone();
        move |dropdown| {
            dial.set_counter_rotation(match dropdown.selected() {
                1 => CounterRotation::View,
                2 => CounterRotation::World,
                _ => CounterRotation::None,
            });
        }
    });
    dial_box.append(&row("CounterRotation", &counter));
    let magnet = SpinButton::with_range(0.0, 45.0, 0.5);
    magnet.set_value(7.5);
    magnet.connect_value_changed({
        let dial = dial.clone();
        move |spin| dial.set_magnet(RotationRad::from_degrees(spin.value()))
    });
    dial_box.append(&row("Magnet radius (°)", &magnet));
    panel.append(&dial_frame);

    // The parent's own rotation - the transform the dial sits inside.
    let (parent_frame, parent_box) = section("Parent rotation");
    let parent_scale = Scale::with_range(Orientation::Horizontal, 0.0, 360.0, 1.0);
    parent_scale.set_hexpand(true);
    parent_scale.connect_value_changed({
        let parent = parent.clone();
        move |scale| RotationBackend::set_rotation(&parent, RotationRad::from_degrees(scale.value()))
    });
    parent_box.append(&parent_scale);
    panel.append(&parent_frame);

    // Live angle bookkeeping - the intermediate values behind the
    // counter frames, so World/View arithmetic is visible.
    let (math_frame, math_box) = section("Angle maths");
    let math_lines = Rc::new([Label::new(None), Label::new(None), Label::new(None), Label::new(None), Label::new(None)]);
    for label in math_lines.iter() {
        label.add_css_class("mono");
        math_box.append(label);
    }
    let update_math = {
        let backend = backend.clone();
        let parent = parent.clone();
        let dial = dial.clone();
        let math_lines = math_lines.clone();
        move || {
            let r = backend.rotation().to_degrees();
            let p = RotationBackend::rotation(&parent).to_degrees();
            let (offset_expr, offset) = match dial.counter_rotation() {
                CounterRotation::None => ("0", 0.0),
                _ => ("-P", -p),
            };
            let needle_widget = r + offset;
            let needle_screen = needle_widget + p;
            math_lines[0].set_label(&format!("r = {:7.1}°  (backend)", r));
            math_lines[1].set_label(&format!("P = {:7.1}°  (parent)", p));
            math_lines[2].set_label(&format!("off = {:3} = {:7.1}°", offset_expr, offset));
            math_lines[3].set_label(&format!("needle = r + off = {:7.1}°", needle_widget));
            math_lines[4].set_label(&format!("screen = needle + P = {:7.1}°", needle_screen));
        }
    };
    update_math();
    glib::timeout_add_local(Duration::from_millis(80), {
        let dial = dial.clone();
        move || {
            update_math();
            // Repaint while `P` scrubs - the counter source has no
            // notify hook, so the dial's compensated chrome only
            // redraws when its own backend notifies otherwise.
            dial.widget.queue_draw();
            glib::ControlFlow::Continue
        }
    });
    panel.append(&math_frame);

    panel.upcast()
}
