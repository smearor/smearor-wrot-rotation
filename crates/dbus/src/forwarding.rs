use crate::names::INTERFACE_NAME;
use crate::names::OBJECT_PATH;
use crate::names::PROPERTIES_INTERFACE;
use glib::ControlFlow;
use glib::SignalHandlerId;
use glib::SourceId;
use glib::WeakRef;
use glib::prelude::*;
use glib::timeout_add_local;
use gtk4::LayoutManager;
use gtk4::gio::DBusConnection;
use gtk4::prelude::WidgetExt;
use smearor_commons_geometry::Degrees;
use smearor_wrot_rotation::RotationControlHandler;
use smearor_wrot_rotation::RotationWidget;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;
use tracing::warn;

/// How long the rotation has to stay unchanged before `RotationChanged` and
/// `PropertiesChanged` are emitted. Gesture and animation updates notify per
/// frame; the debounce collapses them into a single settled value.
const SIGNAL_SETTLE_DELAY: Duration = Duration::from_millis(200);

/// Debounced forwarding of the widget's `notify::rotation` to the bus.
/// Held by [`crate::RotationService`]; [`SignalForwarding::disconnect`]
/// detaches the handler and cancels a pending emission.
#[derive(Debug)]
pub(crate) struct SignalForwarding {
    /// Layout object carrying the `rotation` property; weak so dropping the
    /// widget does not keep its layout alive.
    layout: WeakRef<LayoutManager>,
    /// Handler of the `notify::rotation` connection on the layout; `None`
    /// when the widget has no layout manager.
    notify_handler: Option<SignalHandlerId>,
    /// Pending debounced emission; removed on disconnect so a signal cannot
    /// fire after the service (and possibly its connection) is gone.
    pending: Rc<RefCell<Option<SourceId>>>,
}

impl SignalForwarding {
    /// Connects `notify::rotation` on the widget's layout and emits
    /// `RotationChanged`/`PropertiesChanged` once the rotation settles
    /// (covers gesture drags, animations and D-Bus calls alike).
    pub(crate) fn new(connection: &DBusConnection, widget: &RotationWidget) -> Self {
        let pending: Rc<RefCell<Option<SourceId>>> = Rc::new(RefCell::new(None));
        let Some(layout) = widget.layout_manager() else {
            warn!("rotation service: no layout manager, rotation signals disabled");
            return Self {
                layout: WeakRef::new(),
                notify_handler: None,
                pending,
            };
        };

        let connection = connection.clone();
        let widget = widget.downgrade();
        let pending_callback = pending.clone();
        let notify_handler = layout.connect_notify_local(Some("rotation"), move |_, _| {
            let Some(widget) = widget.upgrade() else {
                return;
            };
            if let Some(source_id) = pending_callback.borrow_mut().take() {
                source_id.remove();
            }
            let connection = connection.clone();
            let pending_inner = pending_callback.clone();
            *pending_callback.borrow_mut() = Some(timeout_add_local(SIGNAL_SETTLE_DELAY, move || {
                *pending_inner.borrow_mut() = None;
                Self::emit_rotation_changed(&connection, widget.rotation().degrees());
                ControlFlow::Break
            }));
        });
        Self {
            layout: layout.downgrade(),
            notify_handler: Some(notify_handler),
            pending,
        }
    }

    /// Detaches the notify handler and cancels a pending debounced emission.
    pub(crate) fn disconnect(&mut self) {
        if let Some(source_id) = self.pending.borrow_mut().take() {
            source_id.remove();
        }
        if let (Some(layout), Some(notify_handler)) = (self.layout.upgrade(), self.notify_handler.take()) {
            layout.disconnect(notify_handler);
        }
    }

    fn emit_rotation_changed(connection: &DBusConnection, degrees: Degrees) {
        let degrees: f64 = degrees.into();
        if let Err(error) = connection.emit_signal(None, OBJECT_PATH, INTERFACE_NAME, "RotationChanged", Some(&(degrees,).to_variant())) {
            warn!(%error, "rotation service: failed to emit RotationChanged");
        }

        let changed_properties = HashMap::from([("Rotation".to_owned(), degrees.to_variant())]);
        let properties_changed = (INTERFACE_NAME, changed_properties, Vec::<String>::new()).to_variant();
        if let Err(error) = connection.emit_signal(None, OBJECT_PATH, PROPERTIES_INTERFACE, "PropertiesChanged", Some(&properties_changed)) {
            warn!(%error, "rotation service: failed to emit PropertiesChanged");
        }
    }
}
