use crate::names::INTERFACE_NAME;
use crate::names::OBJECT_PATH;
use crate::names::PROPERTIES_INTERFACE;
use crate::names::SIGNAL_PROPERTIES_CHANGED;
use crate::names::SIGNAL_ROTATION_CHANGED;
use crate::property::RotationProperty;
use glib::ControlFlow;
use glib::SourceId;
use glib::Variant;
use glib::WeakRef;
use glib::prelude::*;
use glib::timeout_add_local;
use gtk4::gio::DBusConnection;
use smearor_wrot_rotation::RotationWidget;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;
use tracing::warn;

/// How long the rotation has to stay unchanged before `RotationChanged` and
/// `PropertiesChanged` are emitted. Gesture and animation updates notify per
/// frame; the debounce collapses them into a single settled value.
pub(crate) const SIGNAL_SETTLE_DELAY: Duration = Duration::from_millis(200);

/// Shared state carried into the `notify` callbacks: records the changed
/// property and (re)arms the debounced emission.
pub(crate) struct ForwardState {
    /// Connection to emit `RotationChanged`/`PropertiesChanged` on.
    pub(crate) connection: DBusConnection,
    /// Widget the property values are read from.
    pub(crate) widget: WeakRef<RotationWidget>,
    /// Pending debounced emission.
    pub(crate) pending: Rc<RefCell<Option<SourceId>>>,
    /// Accumulated changes of the current settle window.
    pub(crate) changed: Rc<RefCell<HashMap<&'static str, Variant>>>,
}

impl ForwardState {
    /// Records `property`'s current value and (re)arms the settle timer.
    pub(crate) fn mark_changed(&self, property: RotationProperty) {
        let Some(widget) = self.widget.upgrade() else {
            return;
        };
        self.changed.borrow_mut().insert(property.dbus_name(), property.variant(&widget));
        if let Some(source_id) = self.pending.borrow_mut().take() {
            source_id.remove();
        }
        let forwarding = Self {
            connection: self.connection.clone(),
            widget: self.widget.clone(),
            pending: self.pending.clone(),
            changed: self.changed.clone(),
        };
        *self.pending.borrow_mut() = Some(timeout_add_local(SIGNAL_SETTLE_DELAY, move || {
            *forwarding.pending.borrow_mut() = None;
            forwarding.emit_changed();
            ControlFlow::Break
        }));
    }

    /// Emits the accumulated changes: `RotationChanged` when `Rotation`
    /// changed, plus a single `PropertiesChanged` carrying all of them.
    fn emit_changed(&self) {
        let changed = std::mem::take(&mut *self.changed.borrow_mut());
        if changed.is_empty() {
            return;
        }
        if let Some(rotation) = changed.get(RotationProperty::Rotation.dbus_name()).and_then(|variant| variant.get::<f64>())
            && let Err(error) = self
                .connection
                .emit_signal(None, OBJECT_PATH, INTERFACE_NAME, SIGNAL_ROTATION_CHANGED, Some(&(rotation,).to_variant()))
        {
            warn!(%error, "rotation service: failed to emit RotationChanged");
        }
        let properties_changed = (INTERFACE_NAME, changed, Vec::<String>::new()).to_variant();
        if let Err(error) = self
            .connection
            .emit_signal(None, OBJECT_PATH, PROPERTIES_INTERFACE, SIGNAL_PROPERTIES_CHANGED, Some(&properties_changed))
        {
            warn!(%error, "rotation service: failed to emit PropertiesChanged");
        }
    }
}
