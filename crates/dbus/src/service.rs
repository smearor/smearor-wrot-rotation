use crate::backend_source::BackendSource;
use crate::method::RotationMethod;
use crate::names::ENV_ROTATION;
use crate::names::INTERFACE_NAME;
use crate::names::INTERFACE_XML;
use crate::names::OBJECT_PATH;
use crate::property::RotationProperty;
use glib::prelude::*;
use gtk4::Application;
use gtk4::gio::DBusConnection;
use gtk4::gio::DBusNodeInfo;
use gtk4::gio::RegistrationId;
use gtk4::gio::prelude::ApplicationExt;
use smearor_commons_contract::well_known::ERROR_UNKNOWN_METHOD;
use smearor_commons_daemon::glib_forward::SignalForwarding;
use smearor_commons_geometry::Degrees;
use smearor_wrot_rotation::RotationBackend;
use smearor_wrot_rotation::RotationControl;
use smearor_wrot_rotation::RotationWidget;
use smearor_wrot_rotation::SmearorRotation;
use std::env;
use std::rc::Rc;
use std::str::FromStr;
use tracing::error;
use tracing::info;
use tracing::warn;

/// Owns the `io.smearor.Rotation1` registration on an application's D-Bus
/// connection. The served object is a [`RotationBackend`] - a
/// [`RotationWidget`], a [`RotationControl`] or an engine-side
/// implementation; its [`RotationBackend::capabilities`] select which
/// contract members get declared. Dropping the service unregisters the
/// object and detaches signal forwarding.
#[derive(Debug)]
pub struct RotationService {
    /// Connection the object was registered on; needed to unregister.
    connection: DBusConnection,
    /// Registration of the `io.smearor.Rotation1` object; `Option` so
    /// `Drop` can take it without moving out of `&mut self`.
    registration_id: Option<RegistrationId>,
    /// Debounced `RotationChanged`/`PropertiesChanged` forwarding.
    forwarding: SignalForwarding<BackendSource, RotationProperty>,
}

impl RotationService {
    /// Registers `io.smearor.Rotation1` at [`OBJECT_PATH`] on `connection`
    /// and drives `backend` from incoming method calls. `None` when the
    /// interface XML fails to parse or the registration is refused (e.g.
    /// no session bus). The registration closures keep `backend` alive
    /// for the lifetime of the service.
    ///
    /// The interface is restricted to `backend.capabilities()`; value
    /// reads (`Get`/`GetAll`/`PropertiesChanged`) and
    /// [`RotationBackend::watch`]-driven change forwarding run through
    /// the trait - no GObject is required on the far end. The
    /// registration closures hold `backend` for the registration's
    /// lifetime; the forwarding reads through a weak handle, so nothing
    /// else has to keep it alive.
    pub fn register_backend(connection: &DBusConnection, backend: Rc<dyn RotationBackend>) -> Option<Self> {
        let interface = match DBusNodeInfo::for_xml(&backend.capabilities().interface_xml(INTERFACE_XML))
            .ok()
            .and_then(|node| node.lookup_interface(INTERFACE_NAME))
        {
            Some(interface) => interface,
            None => {
                error!("rotation service: failed to parse interface XML");
                return None;
            }
        };

        let method_backend = backend.clone();
        let get_backend = backend.clone();
        let set_backend = backend.clone();
        let registration_id = connection
            .register_object(OBJECT_PATH, &interface)
            .method_call(
                move |_connection, _sender, _path, _interface, method, parameters, invocation| match RotationMethod::from_str(method) {
                    Ok(method) => method.dispatch(&*method_backend, &parameters, invocation),
                    Err(_) => invocation.return_dbus_error(ERROR_UNKNOWN_METHOD, method),
                },
            )
            .property(move |_connection, _sender, _path, _interface, property| match RotationProperty::from_str(property) {
                Ok(property) => property.variant(&*get_backend),
                // gio only calls this for declared properties; a
                // default-variant fallback cannot leave the handler.
                Err(_) => ().to_variant(),
            })
            .set_property(move |_connection, _sender, _path, _interface, property, value| match RotationProperty::from_str(property) {
                Ok(property) => property.set(&*set_backend, &value),
                Err(_) => false,
            })
            .build();

        match registration_id {
            Ok(registration_id) => {
                info!(%OBJECT_PATH, %INTERFACE_NAME, "rotation service: D-Bus interface registered");
                let mut forwarding = SignalForwarding::new(connection, BackendSource::new(&backend));
                forwarding.watch_fn(|notify| backend.watch(notify), |_| true);
                Some(Self {
                    connection: connection.clone(),
                    registration_id: Some(registration_id),
                    forwarding,
                })
            }
            Err(error) => {
                warn!(%error, "rotation service: failed to register D-Bus object");
                None
            }
        }
    }

    /// The widget path of [`RotationService::register_backend`] - the
    /// widget's own `RotationBackend` impl declares every contract
    /// property and forwards `notify` from itself and its `RotatedLayout`.
    pub fn register(connection: &DBusConnection, widget: &RotationWidget) -> Option<Self> {
        Self::register_backend(connection, Rc::new(widget.clone()))
    }

    /// The control path of [`RotationService::register_backend`].
    pub fn register_control(connection: &DBusConnection, control: &RotationControl) -> Option<Self> {
        Self::register_backend(connection, Rc::new(control.clone()))
    }

    /// Registers the service on the application's D-Bus connection, when it
    /// has one. Convenience over [`RotationService::register`] for the
    /// common `GtkApplication`/`AdwApplication` case; `None` when the
    /// application is not registered on a bus.
    pub fn register_for_application(application: &impl IsA<Application>, widget: &RotationWidget) -> Option<Self> {
        application
            .upcast_ref::<Application>()
            .dbus_connection()
            .and_then(|connection| Self::register(&connection, widget))
    }

    /// Initial rotation requested by the process manager via
    /// [`ENV_ROTATION`], or `0` degrees when unset or unparsable.
    pub fn initial_rotation() -> SmearorRotation {
        env::var(ENV_ROTATION)
            .ok()
            .and_then(|value| value.parse::<f64>().ok())
            .map(Degrees::new)
            .map(SmearorRotation::new)
            .unwrap_or_default()
    }
}

impl Drop for RotationService {
    fn drop(&mut self) {
        self.forwarding.disconnect();
        if let Some(registration_id) = self.registration_id.take()
            && let Err(error) = self.connection.unregister_object(registration_id)
        {
            warn!(%error, "rotation service: failed to unregister D-Bus object");
        }
    }
}
