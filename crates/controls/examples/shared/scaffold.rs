//! Demo scaffolding - window chrome, panel rows and the polled
//! backend bindings shared across the controls examples.

use glib::object::IsA;
use gtk4::Align;
use gtk4::Box;
use gtk4::CheckButton;
use gtk4::Frame;
use gtk4::Grid;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::prelude::*;
use libadwaita::Application;
use libadwaita::ApplicationWindow;
use libadwaita::HeaderBar;
use libadwaita::ToolbarView;
use smearor_commons_geometry::RotationRad;
use smearor_rotation_model::AllowedRotations;
use smearor_wrot_rotation::RotationBackend;
use smearor_wrot_rotation::RotationWidget;
use smearor_wrot_rotation::SmearorRotation;
use std::rc::Rc;
use std::time::Duration;

/// Marker styling for the frame badges (`W`/`V`) used by
/// `rotation_dial` to visualize the coordinate frames.
pub fn frame_markers_css() -> &'static str {
    ".world-marker, .view-marker { font-weight: bold; font-size: 20px; padding: 4px 10px; border-radius: 9999px; }
.world-marker { background: #b07219; color: #1a1d21; }\n.mono { font-family: monospace; }\n.parent-frame { border: 3px dashed #b07219; border-radius: 8px; }
.view-marker { background: #4a6fb5; color: #ffffff; border: 2px dashed #ffffff; }"
}

/// Runs a libadwaita application; `build` returns `(stage, panel)` -
/// the rotated stage and the parameter sidebar.
pub fn run(app_id: &'static str, title: &'static str, build: impl Fn() -> (Widget, Widget) + 'static) -> glib::ExitCode {
    let app = Application::builder().application_id(app_id).build();
    app.connect_activate(move |app| {
        let (stage, panel) = build();
        stage.set_hexpand(true);
        stage.set_vexpand(true);
        stage.set_valign(Align::Center);
        stage.set_halign(Align::Center);
        panel.set_width_request(280);
        let split = Box::new(Orientation::Horizontal, 18);
        split.set_margin_top(18);
        split.set_margin_bottom(18);
        split.set_margin_start(18);
        split.set_margin_end(18);
        split.append(&stage);
        split.append(&panel);
        let toolbar = ToolbarView::new();
        toolbar.add_top_bar(&HeaderBar::new());
        toolbar.set_content(Some(&split));
        let window = ApplicationWindow::builder()
            .application(app)
            .title(title)
            .default_width(820)
            .default_height(560)
            .content(&toolbar)
            .build();
        window.present();
    });
    app.run()
}

/// A titled panel section - `(frame, content)`; append rows to
/// `content`.
pub fn section(title: &str) -> (Frame, Box) {
    let frame = Frame::new(Some(title));
    let content = Box::new(Orientation::Vertical, 6);
    content.set_margin_top(6);
    content.set_margin_bottom(10);
    content.set_margin_start(10);
    content.set_margin_end(10);
    frame.set_child(Some(&content));
    (frame, content)
}

/// A `label: widget` row.
pub fn row(label: &str, widget: &impl IsA<Widget>) -> Box {
    let row = Box::new(Orientation::Horizontal, 8);
    let caption = Label::new(Some(label));
    caption.set_halign(Align::Start);
    caption.set_hexpand(true);
    row.append(&caption);
    row.append(widget);
    row
}

/// A label tracking `backend.rotation()` in degrees, refreshed by a
/// poll timer - the single `watch` slot belongs to the control under
/// test, and the poll path exercises `resync`-style updates.
pub fn readout(backend: &Rc<dyn RotationBackend>) -> Label {
    let label = Label::new(None);
    label.set_halign(Align::End);
    let update = {
        let label = label.clone();
        let backend = backend.clone();
        move || label.set_label(&format!("{:.1}°", backend.rotation().to_degrees()))
    };
    update();
    glib::timeout_add_local(Duration::from_millis(80), move || {
        update();
        glib::ControlFlow::Continue
    });
    label
}

/// A `RotationWidget` following `backend.rotation()` via the poll
/// timer - animated so remote writes land smoothly.
pub fn rotation_stage(backend: &Rc<dyn RotationBackend>, child: &impl IsA<Widget>) -> RotationWidget {
    let stage = RotationWidget::new(SmearorRotation::free(backend.rotation().to_degrees())).with_animations_enabled(true);
    stage.set_child(Some(child));
    let widget = stage.clone();
    glib::timeout_add_local(Duration::from_millis(80), {
        let backend = backend.clone();
        move || {
            RotationBackend::set_rotation(&widget, backend.rotation());
            glib::ControlFlow::Continue
        }
    });
    stage
}

/// Eight check buttons for the 45° positions; every toggle rebuilds
/// the checked subset and hands it to `apply`.
pub fn position_checks(apply: impl Fn(AllowedRotations) + 'static) -> Grid {
    let grid = Grid::new();
    grid.set_column_spacing(8);
    grid.set_row_spacing(4);
    let buttons: Rc<Vec<CheckButton>> = Rc::new(
        (0..8)
            .map(|index| {
                let button = CheckButton::with_label(&format!("{}°", index * 45));
                grid.attach(&button, index % 4, index / 4, 1, 1);
                button
            })
            .collect(),
    );
    let apply = Rc::new(apply);
    for button in buttons.iter() {
        button.connect_toggled({
            let buttons = buttons.clone();
            let apply = apply.clone();
            move |_| {
                let angles: Vec<RotationRad> = buttons
                    .iter()
                    .enumerate()
                    .filter(|(_, button)| button.is_active())
                    .map(|(index, _)| RotationRad::from_degrees(index as f64 * 45.0))
                    .collect();
                apply(AllowedRotations::from(angles));
            }
        });
    }
    grid
}
