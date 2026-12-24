use gtk4::Application;
use gtk4::ApplicationWindow;
use gtk4::prelude::*;
use smearor_rotation_dbus::RotationService;
use smearor_wrot_rotation::RotationWidget;
use std::cell::RefCell;

/// Keeps the `io.smearor.Rotation1` registration alive until the demo window
/// is closed; dropping it unregisters the D-Bus object.
pub struct RotationServiceGuard {
    /// The live registration; `None` when no session bus was available.
    service: RefCell<Option<RotationService>>,
}

impl RotationServiceGuard {
    /// Registers `io.smearor.Rotation1` for `rotation_widget` on the
    /// application's D-Bus connection. Without a session bus the demo runs
    /// normally, just not remote-controllable.
    pub fn new(application: &impl IsA<Application>, rotation_widget: &RotationWidget) -> Self {
        let service = RotationService::register_for_application(application, rotation_widget);
        if service.is_none() {
            eprintln!("warning: no session bus, running without D-Bus control");
        }
        Self {
            service: RefCell::new(service),
        }
    }

    /// Drops the service when `window` closes, which unregisters the D-Bus
    /// object while the connection is still alive.
    pub fn unregister_on_close(self, window: &impl IsA<ApplicationWindow>) {
        window.upcast_ref::<ApplicationWindow>().connect_close_request(move |_| {
            drop(self.service.borrow_mut().take());
            glib::Propagation::Proceed
        });
    }
}
