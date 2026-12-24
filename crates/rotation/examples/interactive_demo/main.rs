//! smearor-wrot-rotation interactive demo
//!
//! This example showcases the `RotationWidget` layout, coordinates translation,
//! and snappy animations inside a modern libadwaita application.
//!
//! The demo also serves `io.smearor.Rotation1` on its D-Bus connection, so it
//! can be remote-controlled like a smearor-managed application:
//!
//! ```sh
//! gdbus call --session --dest io.smearor.wrot.rotation.demo \
//!     --object-path /io/smearor/Rotation \
//!     --method io.smearor.Rotation1.RotateBy 45
//! ```

#[allow(dead_code)]
#[path = "../shared/angle_controls.rs"]
mod angle_controls;
mod controls_panel;
#[path = "../shared/layout_notify.rs"]
mod layout_notify;
#[allow(dead_code)]
#[path = "../shared/rotated_content.rs"]
mod rotated_content;
#[path = "../shared/rotation_service_guard.rs"]
mod rotation_service_guard;
#[path = "../shared/snap_buttons.rs"]
mod snap_buttons;

use angle_controls::AngleControls;
use controls_panel::ControlsPanel;
use gtk4::Align;
use gtk4::CssProvider;
use gtk4::Frame;
use gtk4::Orientation;
use gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION;
use gtk4::gdk::Display;
use gtk4::prelude::*;
use gtk4::style_context_add_provider_for_display;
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
use snap_buttons::SnapButtons;

fn main() -> glib::ExitCode {
    let application = Application::builder().application_id("io.smearor.wrot.rotation.demo").build();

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
        .title("smearor-wrot-rotation - Interactive Demo")
        .default_width(600)
        .default_height(650)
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

    let controls_panel = ControlsPanel::new();
    main_box.append(controls_panel.widget());

    let snap_buttons = SnapButtons::new("Snap to");
    main_box.append(snap_buttons.widget());

    // Create the RotationWidget; the process manager may have injected a
    // spawn-time rotation through IO_SMEAROR_ROTATION_ROTATION
    let rotation_widget = RotationWidget::new(RotationService::initial_rotation());
    rotation_widget.set_animations_enabled(true);
    rotation_widget.set_animation_speed(500);
    rotation_widget.set_animation_overshoot(1.7);
    rotation_widget.set_gesture_rotation_enabled(true);

    // Ensure it expands to fill remaining space nicely
    rotation_widget.set_hexpand(true);
    rotation_widget.set_vexpand(true);
    rotation_widget.set_halign(Align::Center);
    rotation_widget.set_valign(Align::Center);

    // Tint the rotated child's allocated extent so the allocation-mode
    // switches are visually obvious: without `fill` only the
    // aspect-fitted area is tinted; enabled, the tint covers the whole
    // viewport at 0° and keeps covering it while rotating.
    let css_provider = CssProvider::new();
    css_provider.load_from_string(".demo-child-extent { background-color: rgba(61, 174, 233, 0.3); }");
    if let Some(display) = Display::default() {
        style_context_add_provider_for_display(&display, &css_provider, STYLE_PROVIDER_PRIORITY_APPLICATION);
    }

    // Interactive card inside the RotationWidget to test input transform
    let content = RotatedContent::new("Rotated Content", "I am rotated!")
        .with_clicked_status("Status: Button Clicked! Input transform works!")
        .build();
    content.add_css_class("demo-child-extent");
    rotation_widget.set_child(Some(&content));

    // Frame for the rotated widget to clearly visualize the bounds
    let viewport_frame = Frame::builder()
        .label("Rotation Viewport Bounds")
        .hexpand(true)
        .vexpand(true)
        .margin_top(12)
        .margin_bottom(12)
        .build();
    viewport_frame.set_child(Some(&rotation_widget));
    main_box.append(&viewport_frame);

    // Angle readout and arbitrary-rotation slider at the bottom
    let angle_controls = AngleControls::new("Current Angle", "Manual Angle (Arbitrary Rotation):");
    angle_controls.append_to(&main_box);

    controls_panel.connect(&rotation_widget);
    snap_buttons.connect(&rotation_widget);
    angle_controls.connect(&rotation_widget);

    // Serve io.smearor.Rotation1 at /io/smearor/Rotation; the close-request
    // handler drops the service, which unregisters the D-Bus object.
    RotationServiceGuard::new(application, &rotation_widget).unregister_on_close(&window);

    // Adwaita window layout: header bar on top, demo content below
    let toolbar_view = ToolbarView::new();
    toolbar_view.add_top_bar(&HeaderBar::new());
    toolbar_view.set_content(Some(&main_box));
    window.set_content(Some(&toolbar_view));
    window.present();
}
