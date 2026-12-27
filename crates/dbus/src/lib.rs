//! smearor-rotation-dbus: D-Bus integration for `RotationBackend`
//!
//! Serves the `io.smearor.Rotation1` interface at `/io/smearor/Rotation` on
//! the host application's own D-Bus connection so external tools - the
//! smearor process manager in particular - can rotate the wrapped content
//! at runtime the same way MPRIS controls media players. The served state
//! is a [`RotationBackend`](smearor_wrot_rotation::RotationBackend): a
//! `RotationWidget` ([`RotationService::register`]), a `RotationControl`
//! ([`RotationService::register_control`]) or an engine-side
//! implementation ([`RotationService::register_backend`]), gated by its
//! declared capabilities.
//!
//! ```no_run
//! # use gtk4::gio::prelude::ApplicationExt;
//! # use gtk4::prelude::*;
//! # use smearor_rotation_dbus::RotationService;
//! # use smearor_wrot_rotation::RotationWidget;
//! # fn activate(window: &gtk4::ApplicationWindow, content: &gtk4::Widget) {
//! let widget = RotationWidget::new(RotationService::initial_rotation());
//! widget.set_child(Some(content));
//! window.set_child(Some(&widget));
//! if let Some(application) = window.application() {
//!     // Dropping the service unregisters the object again.
//!     let _service = RotationService::register_for_application(&application, &widget);
//! }
//! # }
//! ```

mod backend_source;
mod environment;
mod method;
mod names;
mod property;
mod service;
mod unknown_method;
mod unknown_property;

pub use environment::EnvironmentOverrides;
pub use names::ENV_PREFIX;
pub use names::ENV_ROTATION;
pub use names::INTERFACE_NAME;
pub use names::OBJECT_PATH;
pub use service::RotationService;
