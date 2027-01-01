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
use smearor_commons_contract::ContractCapabilities;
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
        Self::register_backend_at(connection, OBJECT_PATH, backend)
    }

    /// Like [`Self::register_backend`], but the object hangs at
    /// `object_path` instead of [`OBJECT_PATH`] - the instance
    /// variant. `PropertiesChanged` and contract signals emit from
    /// `object_path`, so watchers on `/io/smearor/Rotation/<id>` only
    /// see emissions coming from exactly that path.
    pub fn register_backend_at(connection: &DBusConnection, object_path: &str, backend: Rc<dyn RotationBackend>) -> Option<Self> {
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
            .register_object(object_path, &interface)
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
                info!(%object_path, %INTERFACE_NAME, "rotation service: D-Bus interface registered");
                let mut forwarding = SignalForwarding::new_at(connection, BackendSource::new(&backend), object_path);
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

#[cfg(test)]
mod tests {
    use crate::backend_source::BackendSource;
    use crate::names::INTERFACE_NAME;
    use crate::names::INTERFACE_XML;
    use crate::names::OBJECT_PATH;
    use crate::property::RotationProperty;
    use glib::MainContext;
    use glib::Variant;
    use glib::prelude::*;
    use gtk4::gio;
    use gtk4::gio::DBusNodeInfo;
    use smearor_commons_contract::ContractCapabilities;
    use smearor_commons_contract::PspecName;
    use smearor_commons_contract::well_known::PROPERTIES_INTERFACE;
    use smearor_commons_contract::well_known::SIGNAL_PROPERTIES_CHANGED;
    use smearor_commons_daemon::glib_forward::ContractSource;
    use smearor_commons_daemon::glib_forward::SignalForwarding;
    use smearor_commons_geometry::Degrees;
    use smearor_commons_geometry::RotationRad;
    use smearor_rotation_model::RotationCapabilities;
    use smearor_wrot_rotation::RotationBackend;
    use smearor_wrot_rotation::WatchCallback;
    use smearor_wrot_rotation::property_name;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    use std::time::Duration;
    use std::time::Instant;

    /// A minimal `RotationBackend`: `Rotation` in a cell, `caps =
    /// ROTATION`, a captured `watch` callback the test fires manually.
    struct MockBackend {
        /// Current rotation - `rotation`/`set_rotation` round-trips it.
        rotation: Cell<RotationRad>,
        /// The callback `watch` was armed with, if any.
        watch_cb: RefCell<Option<WatchCallback>>,
    }

    impl std::fmt::Debug for MockBackend {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("MockBackend").field("rotation", &self.rotation).finish()
        }
    }

    impl Default for MockBackend {
        fn default() -> Self {
            Self {
                rotation: Cell::new(RotationRad::ZERO),
                watch_cb: RefCell::new(None),
            }
        }
    }

    impl MockBackend {
        /// Invokes the armed `watch` callback, as a backend would on a
        /// state change.
        fn fire(&self, name: PspecName<'static>) {
            if let Some(callback) = &*self.watch_cb.borrow() {
                callback(name);
            }
        }
    }

    impl RotationBackend for MockBackend {
        fn rotation(&self) -> RotationRad {
            self.rotation.get()
        }

        fn set_rotation(&self, rotation: RotationRad) {
            self.rotation.set(rotation);
        }

        fn capabilities(&self) -> RotationCapabilities {
            RotationCapabilities::ROTATION
        }

        fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
            *self.watch_cb.borrow_mut() = Some(callback);
            Some(Box::new(|| {}))
        }
    }

    /// A `ROTATION`-only backend declares just its property's members:
    /// `Rotation`, `SetRotation`/`GetRotation`, `RotateBy` and
    /// `RotationChanged`.
    #[test]
    fn minimal_backend_filters_interface_xml() {
        let backend = MockBackend::default();
        let xml = backend.capabilities().interface_xml(INTERFACE_XML);
        let node = DBusNodeInfo::for_xml(&xml).expect("filtered XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Rotation1 must exist");
        assert!(interface.lookup_property("Rotation").is_some());
        assert!(interface.lookup_method("SetRotation").is_some());
        assert!(interface.lookup_method("GetRotation").is_some());
        assert!(interface.lookup_method("RotateBy").is_some());
        assert!(interface.lookup_signal("RotationChanged").is_some());
        for property in RotationProperty::ALL {
            if matches!(
                property,
                RotationProperty::Rotation
                    | RotationProperty::SupportedProperties
                    | RotationProperty::RotationMode
                    | RotationProperty::AllowedRotations
                    | RotationProperty::PreferredRotations
            ) {
                continue;
            }
            let name = property.dbus_name();
            assert!(interface.lookup_property(name.as_str()).is_none(), "{name} should be filtered");
            assert!(interface.lookup_method(&format!("Set{name}")).is_none());
            assert!(interface.lookup_method(&format!("Get{name}")).is_none());
        }
        // The read-only report properties are always declared -
        // meta-information, not capability-gated surface.
        for name in ["SupportedProperties", "RotationMode", "AllowedRotations", "PreferredRotations"] {
            assert!(interface.lookup_property(name).is_some(), "{name} is always declared");
            assert!(interface.lookup_method(&format!("Get{name}")).is_some());
            assert!(interface.lookup_method(&format!("Set{name}")).is_none());
        }
    }

    /// `set` rejects writes the backend's capabilities do not declare -
    /// the `false` `dispatch` answers with `InvalidArgs` - and applies
    /// declared ones through the trait.
    #[test]
    fn unsupported_property_set_is_rejected() {
        let backend = MockBackend::default();
        assert!(!RotationProperty::Fill.set(&backend, &true.to_variant()));
        assert!(!RotationProperty::Animations.set(&backend, &true.to_variant()));
        assert!(RotationProperty::Rotation.set(&backend, &Degrees::new(90.0).to_variant()));
        assert_eq!(backend.rotation(), RotationRad::QUARTER_TURN);
        // And `variant` reads the same state back.
        assert_eq!(RotationProperty::Rotation.variant(&backend).get::<f64>(), Some(Degrees::new(90.0).as_f64()));
    }

    /// `GetAll`/`Get` on `SupportedProperties` answers exactly the
    /// names the backend declares - the `as` consumers' property
    /// gating reads.
    #[test]
    fn supported_properties_reports_the_declared_names() {
        let backend = MockBackend::default();
        let variant = RotationProperty::SupportedProperties.variant(&backend);
        assert_eq!(
            variant.get::<Vec<String>>(),
            Some(vec![
                "Rotation".to_string(),
                "SupportedProperties".to_string(),
                "RotationMode".to_string(),
                "AllowedRotations".to_string(),
                "PreferredRotations".to_string()
            ])
        );
        // And stays read-only.
        assert!(!RotationProperty::SupportedProperties.set(&backend, &variant));
    }

    /// The vocabulary properties report the trait defaults on a
    /// backend that does not override them - `free`, an empty `ad` -
    /// and reject writes like `SupportedProperties`.
    #[test]
    fn vocabulary_properties_report_the_free_defaults() {
        let backend = MockBackend::default();
        assert_eq!(RotationProperty::RotationMode.variant(&backend).get::<String>().as_deref(), Some("free"));
        assert_eq!(RotationProperty::AllowedRotations.variant(&backend).get::<Vec<f64>>(), Some(vec![]));
        assert_eq!(RotationProperty::PreferredRotations.variant(&backend).get::<Vec<f64>>(), Some(vec![]));
        // Read-only like `SupportedProperties`.
        assert!(!RotationProperty::RotationMode.set(&backend, &"steps".to_variant()));
        assert!(!RotationProperty::AllowedRotations.set(&backend, &vec![0.0_f64].to_variant()));
        assert!(!RotationProperty::PreferredRotations.set(&backend, &vec![0.0_f64].to_variant()));
    }

    /// `watch_fn` arms the backend's `watch`; its `PspecName` callback
    /// maps through `from_pspec_name` into a debounced
    /// `PropertiesChanged` carrying the live backend value. Uses the
    /// session bus when one is available, and skips otherwise.
    #[test]
    fn backend_watch_emits_properties_changed() {
        let Ok(connection) = gio::bus_get_sync(gio::BusType::Session, None::<&gio::Cancellable>) else {
            return;
        };
        let mock = Rc::new(MockBackend {
            rotation: Cell::new(RotationRad::HALF_TURN),
            watch_cb: RefCell::new(None),
        });
        let backend: Rc<dyn RotationBackend> = mock.clone();
        let mut forwarding = SignalForwarding::new(&connection, BackendSource::new(&backend));
        forwarding.watch_fn(|notify| backend.watch(notify), |_| true);

        let seen: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let check = seen.clone();
        let _subscription = connection.subscribe_to_signal(
            None,
            Some(PROPERTIES_INTERFACE),
            Some(SIGNAL_PROPERTIES_CHANGED),
            Some(OBJECT_PATH),
            None,
            gio::DBusSignalFlags::NONE,
            move |signal| {
                let Some((_interface, changed, _invalidated)) = signal.parameters.get::<(String, HashMap<String, Variant>, Vec<String>)>() else {
                    return;
                };
                check.set(changed.contains_key("Rotation"));
            },
        );

        mock.fire(property_name::ROTATION);

        // The 200 ms settle window plus the bus round-trip: poll the
        // default main context until the signal lands.
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline && !seen.get() {
            MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(seen.get(), "PropertiesChanged with Rotation was not emitted");
        assert_eq!(
            BackendSource::new(&backend)
                .variant_of(&RotationProperty::Rotation)
                .and_then(|v| v.get::<f64>()),
            Some(180.0)
        );
    }
}
