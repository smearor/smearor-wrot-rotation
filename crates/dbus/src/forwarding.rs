use crate::forward_state::ForwardState;
use crate::property::RotationProperty;
use glib::SignalHandlerId;
use glib::SourceId;
use glib::Variant;
use glib::WeakRef;
use glib::prelude::*;
use gtk4::LayoutManager;
use gtk4::gio::DBusConnection;
use gtk4::prelude::WidgetExt;
use smearor_wrot_rotation::RotationWidget;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use tracing::warn;

/// Debounced forwarding of `notify` on the widget and its layout to the bus.
/// Properties changed inside the settle window are accumulated and emitted
/// as a single `PropertiesChanged`; `RotationChanged` fires when `Rotation`
/// is among them. Held by [`crate::RotationService`];
/// [`SignalForwarding::disconnect`] detaches the handlers and cancels a
/// pending emission.
#[derive(Debug)]
pub(crate) struct SignalForwarding {
    /// Layout object carrying the layout-level properties; weak so dropping
    /// the widget does not keep its layout alive.
    layout: WeakRef<LayoutManager>,
    /// Widget object carrying the config properties; weak to avoid a
    /// reference cycle (the service is dropped through a window handler).
    widget: WeakRef<RotationWidget>,
    /// Handler of the layout's `notify` connection; `None` when the widget
    /// has no layout manager.
    layout_handler: Option<SignalHandlerId>,
    /// Handler of the widget's `notify` connection.
    widget_handler: Option<SignalHandlerId>,
    /// Pending debounced emission; removed on disconnect so a signal cannot
    /// fire after the service (and possibly its connection) is gone.
    pending: Rc<RefCell<Option<SourceId>>>,
}

impl SignalForwarding {
    /// Connects `notify` on the widget's layout (rotation and layout-level
    /// properties) and on the widget itself (config properties). All
    /// covered properties are accumulated per settle window and emitted
    /// debounced (covers gesture drags, animations and D-Bus calls alike).
    pub(crate) fn new(connection: &DBusConnection, widget: &RotationWidget) -> Self {
        let changed: Rc<RefCell<HashMap<&'static str, Variant>>> = Rc::new(RefCell::new(HashMap::new()));
        let pending: Rc<RefCell<Option<SourceId>>> = Rc::new(RefCell::new(None));
        let widget_ref = widget.downgrade();

        let layout_handler = widget.layout_manager().map(|layout| {
            let forwarding = ForwardState {
                connection: connection.clone(),
                widget: widget_ref.clone(),
                pending: pending.clone(),
                changed: changed.clone(),
            };
            layout.connect_notify_local(None, move |_, pspec| {
                if let Some(property) = RotationProperty::from_pspec_name(pspec.name()) {
                    forwarding.mark_changed(property);
                }
            })
        });
        if layout_handler.is_none() {
            warn!("rotation service: no layout manager, rotation signals disabled");
        }

        let forwarding = ForwardState {
            connection: connection.clone(),
            widget: widget_ref.clone(),
            pending: pending.clone(),
            changed,
        };
        let widget_handler = widget.connect_notify_local(None, move |_, pspec| {
            if let Some(property) = RotationProperty::from_pspec_name(pspec.name())
                && property.is_widget_property()
            {
                forwarding.mark_changed(property);
            }
        });

        Self {
            layout: widget.layout_manager().map(|layout| layout.downgrade()).unwrap_or_default(),
            widget: widget_ref,
            layout_handler,
            widget_handler: Some(widget_handler),
            pending,
        }
    }

    /// Detaches the notify handlers and cancels a pending debounced
    /// emission.
    pub(crate) fn disconnect(&mut self) {
        if let Some(source_id) = self.pending.borrow_mut().take() {
            source_id.remove();
        }
        if let (Some(layout), Some(handler)) = (self.layout.upgrade(), self.layout_handler.take()) {
            layout.disconnect(handler);
        }
        if let (Some(widget), Some(handler)) = (self.widget.upgrade(), self.widget_handler.take()) {
            widget.disconnect(handler);
        }
    }
}
