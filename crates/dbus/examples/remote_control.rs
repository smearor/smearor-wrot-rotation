//! smearor-rotation-dbus remote control demo
//!
//! Minimal application serving `io.smearor.Rotation1` on its D-Bus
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
//! # Spawn-time rotation injected by the process manager:
//! PROCESS_MANAGER_ROTATION=180 cargo run -p smearor-rotation-dbus --example remote_control
//! ```

use gtk4::Application;
use gtk4::ApplicationWindow;
use gtk4::Label;
use gtk4::prelude::*;
use smearor_rotation_dbus::RotationService;
use smearor_wrot_rotation::RotationWidget;

fn main() -> glib::ExitCode {
    let application = Application::builder().application_id("io.smearor.wrot.rotation.dbus_demo").build();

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

    // The process manager may have injected a spawn-time rotation through
    // PROCESS_MANAGER_ROTATION; absent it, the widget starts at 0 degrees.
    let rotation_widget = RotationWidget::new(RotationService::initial_rotation());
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
    let service = std::cell::RefCell::new(service);
    window.connect_close_request(move |_| {
        drop(service.borrow_mut().take());
        glib::Propagation::Proceed
    });

    window.set_child(Some(&rotation_widget));
    window.present();
}
