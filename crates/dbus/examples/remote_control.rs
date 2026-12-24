//! smearor-rotation-dbus remote control demo
//!
//! Minimal libadwaita application serving `io.smearor.Rotation1` on its D-Bus
//! connection, so the window content can be rotated externally the same way
//! the smearor process manager does it:
//!
//! ```sh
//! gdbus call --session --dest io.smearor.wrot.rotation.dbus_demo \
//!     --object-path /io/smearor/Rotation \
//!     --method io.smearor.Rotation1.SetRotation 90
//!
//! gdbus call --session --dest io.smearor.wrot.rotation.dbus_demo \
//!     --object-path /io/smearor/Rotation \
//!     --method io.smearor.Rotation1.RotateBy -15
//!
//! # Spawn-time configuration injected by the process manager:
//! IO_SMEAROR_ROTATION_ROTATION=180 IO_SMEAROR_ROTATION_FILL=true cargo run -p smearor-rotation-dbus --example remote_control
//! ```

use gtk4::Label;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::Application;
use libadwaita::ApplicationWindow;
use libadwaita::HeaderBar;
use libadwaita::ToolbarView;
use libadwaita::prelude::*;
use smearor_rotation_dbus::EnvironmentOverrides;
use smearor_rotation_dbus::RotationService;
use smearor_wrot_rotation::RotationWidget;
use smearor_wrot_rotation::SmearorRotation;
use std::cell::RefCell;

fn main() -> glib::ExitCode {
    let application = Application::builder().application_id("io.smearor.wrot.rotation.dbus_demo").build();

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
        .title("smearor-rotation-dbus - Remote Control Demo")
        .default_width(480)
        .default_height(360)
        .build();

    // The process manager may have injected spawn-time configuration
    // through IO_SMEAROR_ROTATION_* variables; absent them, the widget
    // starts at its defaults.
    let rotation_widget = RotationWidget::new(SmearorRotation::default());
    EnvironmentOverrides::from_env().apply(&rotation_widget);
    rotation_widget.set_animations_enabled(true);

    let child_label = Label::builder()
        .label("Rotate me via D-Bus:\ngdbus call --session --dest io.smearor.wrot.rotation.dbus_demo --object-path /io/smearor/Rotation --method io.smearor.Rotation1.RotateBy 45")
        .justify(gtk4::Justification::Center)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(24)
        .margin_end(24)
        .build();
    rotation_widget.set_child(Some(&child_label));

    // Serve io.smearor.Rotation1 at /io/smearor/Rotation; the close-request
    // handler drops the service, which unregisters the D-Bus object.
    let service = RotationService::register_for_application(application, &rotation_widget);
    if service.is_none() {
        eprintln!("warning: no session bus, running without D-Bus control");
    }
    let service = RefCell::new(service);
    window.connect_close_request(move |_| {
        drop(service.borrow_mut().take());
        glib::Propagation::Proceed
    });

    // Adwaita window layout: header bar on top, demo content below
    let toolbar_view = ToolbarView::new();
    toolbar_view.add_top_bar(&HeaderBar::new());
    toolbar_view.set_content(Some(&rotation_widget));
    window.set_content(Some(&toolbar_view));
    window.present();
}
