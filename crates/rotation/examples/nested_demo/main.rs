//! smearor-wrot-rotation nested interactive demo
//!
//! This example showcases two nested `RotationWidget` instances, demonstrating
//! that gesture rotation, coordinate translation, and animations work correctly
//! in a nested libadwaita application. The outer widget has gesture rotation
//! enabled, while the inner widget has gesture rotation disabled by default to
//! avoid gesture conflicts.
//!
//! The outer `RotationWidget` serves `io.smearor.Rotation1` on the demo's D-Bus
//! connection - the object path is a singleton per application, and the outer
//! widget represents the window rotation the process manager controls:
//!
//! ```sh
//! gdbus call --session --dest io.smearor.wrot.rotation.nested_demo \
//!     --object-path /io/smearor/Rotation \
//!     --method io.smearor.Rotation1.RotateBy 45
//! ```

#[path = "../shared/angle_controls.rs"]
mod angle_controls;
#[path = "../shared/layout_notify.rs"]
mod layout_notify;
#[path = "../shared/rotated_content.rs"]
mod rotated_content;
#[path = "../shared/rotation_service_guard.rs"]
mod rotation_service_guard;
#[path = "../shared/snap_buttons.rs"]
mod snap_buttons;
mod widget_controls;

use angle_controls::AngleControls;
use gtk4::Align;
use gtk4::Frame;
use gtk4::Orientation;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::Application;
use libadwaita::ApplicationWindow;
use libadwaita::HeaderBar;
use libadwaita::ToolbarView;
use libadwaita::prelude::*;
use rotated_content::RotatedContent;
use rotation_service_guard::RotationServiceGuard;
use smearor_rotation_dbus::RotationService;
use smearor_wrot_rotation::RotationWidget;
use smearor_wrot_rotation::SmearorRotation;
use snap_buttons::SnapButtons;
use widget_controls::WidgetControls;

fn main() -> glib::ExitCode {
    let application = Application::builder().application_id("io.smearor.wrot.rotation.nested_demo").build();

    application.connect_startup(|_| {
        if let Err(error) = adw::init() {
            eprintln!("warning: failed to initialize libadwaita: {error}");
        }
    });
    application.connect_activate(build_ui);
    application.run()
}

fn build_ui(application: &Application) {
    let window = ApplicationWindow::builder()
        .application(application)
        .title("smearor-wrot-rotation - Nested Demo")
        .default_width(700)
        .default_height(750)
        .build();

    // Main vertical layout container
    let main_box = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(12)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .build();

    // Controls for the outer widget (stay outside the rotation)
    let outer_controls = WidgetControls::new("Outer");
    main_box.append(outer_controls.widget());

    let outer_snap_buttons = SnapButtons::new("Outer");
    main_box.append(outer_snap_buttons.widget());

    // Inner controls — placed inside the outer RotationWidget so they rotate with it
    let inner_controls = WidgetControls::new("Inner").with_gesture_rotation_enabled(false);
    let inner_snap_buttons = SnapButtons::new("Inner");
    let inner_angle_controls = AngleControls::new("Inner Angle", "Inner Manual Angle:");
    inner_angle_controls.scale().set_size_request(200, -1);

    let inner_controls_box = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(8)
        .halign(Align::Center)
        .valign(Align::Center)
        .build();
    inner_controls_box.append(inner_controls.widget());
    inner_controls_box.append(inner_snap_buttons.widget());
    inner_angle_controls.append_to(&inner_controls_box);

    // Create the inner RotationWidget with gesture rotation disabled by default
    let inner_rotation_widget = RotationWidget::new(SmearorRotation::DEG_0)
        .with_gesture_rotation_enabled(false)
        .with_animations_enabled(true);
    inner_rotation_widget.set_animation_speed(500);
    inner_rotation_widget.set_animation_overshoot(1.7);
    inner_rotation_widget.set_hexpand(true);
    inner_rotation_widget.set_vexpand(true);
    inner_rotation_widget.set_halign(Align::Center);
    inner_rotation_widget.set_valign(Align::Center);

    let inner_content = RotatedContent::new("Inner Rotated Content", "I am doubly rotated!")
        .with_entry_placeholder("Type nested rotated text...")
        .with_clicked_status("Status: Clicked! Nested input transform works!")
        .with_size(200)
        .build();
    inner_rotation_widget.set_child(Some(&inner_content));
    inner_controls_box.append(&inner_rotation_widget);

    // Wrap inner controls in a frame so the outer rotation content is visually framed
    let outer_child_frame = Frame::builder()
        .label("Outer Rotated Content (contains inner controls)")
        .width_request(400)
        .height_request(400)
        .build();

    let outer_child_box = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(12)
        .margin_top(16)
        .margin_bottom(16)
        .margin_start(16)
        .margin_end(16)
        .halign(Align::Center)
        .valign(Align::Center)
        .build();
    outer_child_box.append(&inner_controls_box);
    outer_child_frame.set_child(Some(&outer_child_box));

    // Create the outer RotationWidget with gesture rotation enabled; the
    // process manager may have injected a spawn-time rotation through
    // IO_SMEAROR_ROTATION_ROTATION
    let outer_rotation_widget = RotationWidget::new(RotationService::initial_rotation())
        .with_gesture_rotation_enabled(true)
        .with_animations_enabled(true);
    outer_rotation_widget.set_animation_speed(500);
    outer_rotation_widget.set_animation_overshoot(1.7);
    outer_rotation_widget.set_hexpand(true);
    outer_rotation_widget.set_vexpand(true);
    outer_rotation_widget.set_halign(Align::Center);
    outer_rotation_widget.set_valign(Align::Center);
    outer_rotation_widget.set_child(Some(&outer_child_frame));

    // Frame for the outer rotated widget to visualize bounds
    let viewport_frame = Frame::builder()
        .label("Outer Rotation Viewport Bounds")
        .hexpand(true)
        .vexpand(true)
        .margin_top(12)
        .margin_bottom(12)
        .build();
    viewport_frame.set_child(Some(&outer_rotation_widget));
    main_box.append(&viewport_frame);

    // Outer angle readout and manual slider (outside the rotation)
    let outer_angle_controls = AngleControls::new("Outer Angle", "Outer Manual Angle:");
    outer_angle_controls.append_to(&main_box);

    outer_controls.connect(&outer_rotation_widget);
    inner_controls.connect(&inner_rotation_widget);
    outer_snap_buttons.connect(&outer_rotation_widget);
    inner_snap_buttons.connect(&inner_rotation_widget);
    outer_angle_controls.connect(&outer_rotation_widget);
    inner_angle_controls.connect(&inner_rotation_widget);

    // Serve io.smearor.Rotation1 at /io/smearor/Rotation for the outer
    // widget; the close-request handler drops the service, which
    // unregisters the D-Bus object.
    RotationServiceGuard::new(application, &outer_rotation_widget).unregister_on_close(&window);

    // Adwaita window layout: header bar on top, demo content below
    let toolbar_view = ToolbarView::new();
    toolbar_view.add_top_bar(&HeaderBar::new());
    toolbar_view.set_content(Some(&main_box));
    window.set_content(Some(&toolbar_view));
    window.present();
}
