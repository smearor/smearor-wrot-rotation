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
use gtk4::Orientation;
use gtk4::Scale;
use gtk4::SpinButton;
use gtk4::prelude::*;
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

fn main() -> glib::ExitCode {
    run("io.smearor.rotation.controls.dial", "Rotation Dial", build)
}

/// The stage and the parameter panel.
fn build() -> (gtk4::Widget, gtk4::Widget) {
    let adjustable = AdjustableBackend::free(RotationRad::new(0.0));
    let backend: Rc<dyn RotationBackend> = adjustable.clone();
    let dial = RotationDial::new(backend.clone());
    dial.widget.set_size_request(160, 160);

    // The dial sits inside a rotating parent - the counter-rotation
    // source - so `View`/`World` become visible live.
    let parent = RotationWidget::new(SmearorRotation::free(0.0)).with_animations_enabled(true);
    parent.set_child(Some(&dial.widget));
    parent.set_size_request(320, 320);
    dial.set_counter_source({
        let parent = parent.clone();
        Rc::new(move || RotationBackend::rotation(&parent))
    });

    let stage_box = Box::new(Orientation::Vertical, 18);
    stage_box.append(&parent);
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

    panel.upcast()
}
