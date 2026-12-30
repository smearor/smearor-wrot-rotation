//! `TurnPick<QuarterTurn>` as the orientation pick: landscape/portrait
//! glyphs bound to an `OrientationTurnBackend` - its `[Deg0, Deg90]`
//! vocabulary is built in.
//! The panel writes contract-style `set_rotation` values (including
//! off-vocabulary angles that snap) and a `RotationWidget` stage shows
//! the rotation applied to real content.

#[allow(dead_code)]
#[path = "../shared/scaffold.rs"]
mod scaffold;

use gtk4::Box;
use gtk4::Button;
use gtk4::Frame;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::prelude::*;
use scaffold::readout;
use scaffold::rotation_stage;
use scaffold::row;
use scaffold::run;
use scaffold::section;
use smearor_commons_drawing::gtk::GlyphExt;
use smearor_commons_geometry::QuarterTurn;
use smearor_commons_geometry::RotationRad;
use smearor_rotation_controls::OrientationGlyph;
use smearor_rotation_controls::TurnPick;
use smearor_wrot_rotation::OrientationTurnBackend;
use smearor_wrot_rotation::RotationBackend;
use std::cell::Cell;
use std::rc::Rc;

fn main() -> glib::ExitCode {
    run("io.smearor.rotation.controls.orientation", "Orientation Pick", build)
}

/// The stage and the parameter panel.
fn build() -> (gtk4::Widget, gtk4::Widget) {
    let orientation = Rc::new(Cell::new(QuarterTurn::Deg0));
    let backend: Rc<dyn RotationBackend> = Rc::new(OrientationTurnBackend::new(
        orientation.clone(),
        Rc::new({
            let orientation = orientation.clone();
            move |turn| orientation.set(turn)
        }),
        Rc::new(|| {}),
    ));
    let pick = TurnPick::<QuarterTurn>::new(backend.clone(), |turn| OrientationGlyph::for_turn(turn).icon(40));

    // The stage: the pick group next to a rotated content card.
    let stage_box = Box::new(Orientation::Vertical, 18);
    let card = Frame::new(Some("Content"));
    card.set_child(Some(&Label::new(Some("Landscape / Portrait"))));
    card.set_size_request(220, 140);
    let rotated = rotation_stage(&backend, &card);
    stage_box.append(&pick.widget);
    stage_box.append(&rotated);
    pick.widget.set_halign(gtk4::Align::Center);

    // The panel: live readout plus contract-style writes - off-vocabulary
    // values demonstrate the backend's own snapping.
    let panel = Box::new(Orientation::Vertical, 12);
    let (backend_frame, backend_box) = section("Backend");
    backend_box.append(&row("Rotation", &readout(&backend)));
    for degrees in [0.0, 30.0, 60.0, 90.0, 135.0, 270.0] {
        let button = Button::with_label(&format!("set_rotation({degrees}°)"));
        button.connect_clicked({
            let backend = backend.clone();
            move |_| backend.set_rotation(RotationRad::from_degrees(degrees))
        });
        backend_box.append(&button);
    }
    panel.append(&backend_frame);
    (stage_box.upcast(), panel.upcast())
}
