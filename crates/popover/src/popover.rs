use crate::imp;
use crate::imp::popover::Dismissal;
use crate::layer::SmearorPopoverLayer;
use glib::Object;
use glib::Propagation;
use glib::SignalHandlerId;
use glib::idle_add_local_once;
use glib::subclass::prelude::*;
use gtk4::Accessible;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::EventController;
use gtk4::EventControllerKey;
use gtk4::GestureClick;
use gtk4::PositionType;
use gtk4::PropagationPhase;
use gtk4::Widget;
use gtk4::gdk::Key;
use gtk4::graphene::Point;
use gtk4::graphene::Rect;
use gtk4::prelude::*;
use gtk4::subclass::prelude::WidgetImpl;
use tracing::warn;

glib::wrapper! {
    /// In-window replacement for `Gtk.Popover` that renders inside a
    /// [`SmearorPopoverLayer`] instead of a separate popup surface.
    ///
    /// Mirrors the commonly used `Gtk.Popover` API (`set_relative_to`,
    /// `set_pointing_to`, `position`, `autohide`, `popup`/`popdown`,
    /// `closed` signal) so existing popover call sites stay nearly
    /// unchanged. Because it lives in the regular widget tree it follows
    /// whatever transformation ancestors apply — most notably a
    /// `RotationWidget`.
    ///
    /// Notable differences: the anchor is only remembered, not re-parented;
    /// `MenuButton` cannot host it (`MenuButton.popover` requires
    /// `IsA<Popover>`); and the popup is clipped to the layer bounds rather
    /// than allowed to leave the window. On subclasses the API is reached
    /// through [`SmearorPopoverExt`].
    pub struct SmearorPopover(ObjectSubclass<imp::popover::SmearorPopoverImpl>)
        @extends Widget,
        @implements Accessible, Buildable, ConstraintTarget;
}

impl Default for SmearorPopover {
    fn default() -> Self {
        Self::new()
    }
}

impl SmearorPopover {
    /// Creates a hidden, anchor-less popover.
    pub fn new() -> Self {
        Object::new()
    }

    /// Anchor widget the popover is positioned relative to, like
    /// `Gtk.Popover::relative-to`. `None` means unanchored.
    pub fn relative_to(&self) -> Option<Widget> {
        self.imp().relative_to.borrow().as_ref().and_then(|anchor| anchor.upgrade())
    }

    /// Anchor setter following `Gtk.Popover`'s `relative-to` semantics.
    /// Unlike `Widget::set_parent` this does not re-parent the popover: the
    /// anchor is only remembered for positioning and dismissal tracking.
    /// `None` clears the anchor.
    ///
    /// Named `set_relative_to` rather than `set_parent` so it does not
    /// collide with `WidgetExt::set_parent` on subclasses.
    pub fn set_relative_to(&self, anchor: Option<&impl IsA<Widget>>) {
        self.imp()
            .relative_to
            .replace(anchor.map(|anchor| anchor.clone().upcast::<Widget>().downgrade()));
    }

    /// Rectangle in anchor coordinates the popover points at; `None` points
    /// at the whole anchor, like `Gtk.Popover::pointing-to`.
    pub fn pointing_to(&self) -> Option<Rect> {
        *self.imp().pointing_to.borrow()
    }

    /// `Gtk.Popover`-compatible setter for `pointing-to`.
    pub fn set_pointing_to(&self, rect: Option<&Rect>) {
        self.imp().pointing_to.replace(rect.copied());
        self.queue_allocate();
    }

    /// `Gtk.Popover`-compatible: shows the popover inside the enclosing
    /// [`SmearorPopoverLayer`], positioned next to its anchor.
    pub fn popup(&self) {
        let Some(anchor) = self.imp().relative_to.borrow().as_ref().and_then(|anchor| anchor.upgrade()) else {
            warn!("SmearorPopover::popup without an anchor; call set_relative_to first");
            return;
        };
        let Some(layer) = SmearorPopoverLayer::for_widget(&anchor) else {
            warn!("SmearorPopover::popup: anchor is not inside a SmearorPopoverLayer");
            return;
        };
        // Builder-declared popovers arrive parented to their template
        // root; a `SmearorPopover` belongs on the layer instead, so detach
        // from any other parent first.
        if let Some(parent) = self.parent()
            && !parent.is::<SmearorPopoverLayer>()
        {
            self.unparent();
        }
        if self.parent().is_none() {
            layer.add_popover(self);
        }
        self.set_visible(true);
        self.install_dismissal(&anchor);
        // No `show` signal is emitted on purpose: `Gtk.Widget::show` is a
        // real signal whose class handler may only run during an actual
        // show transition, and `Gtk.Popover` offers no such signal anyway.
    }

    /// `Gtk.Popover`-compatible alias for [`SmearorPopover::popup`].
    pub fn present(&self) {
        self.popup();
    }

    /// `Gtk.Popover`-compatible: hides the popover and emits `closed`.
    pub fn popdown(&self) {
        if !self.is_visible() {
            return;
        }
        self.set_visible(false);
        self.remove_dismissal();
        self.emit_by_name::<()>("closed", &[]);
    }

    /// `Gtk.Popover`-compatible convenience for the `closed` signal.
    pub fn connect_closed<F: Fn(&Self) + 'static>(&self, f: F) -> SignalHandlerId {
        self.connect_local("closed", true, move |values| {
            if let Ok(popover) = values[0].get::<Self>() {
                f(&popover);
            }
            None
        })
    }

    /// Installs capture-phase controllers on the root so outside clicks and
    /// Escape dismiss the popover, and watches the anchor for `unmap`.
    fn install_dismissal(&self, anchor: &Widget) {
        self.remove_dismissal();
        let Some(root) = anchor.root().map(|root| root.upcast::<Widget>()) else {
            return;
        };

        let mut controllers: Vec<EventController> = Vec::new();

        let popover = self.downgrade();
        let key = EventControllerKey::new();
        key.set_propagation_phase(PropagationPhase::Capture);
        key.connect_key_pressed(move |_, key, _, _| {
            let Some(popover) = popover.upgrade() else {
                return Propagation::Proceed;
            };
            if key == Key::Escape {
                // Deferred: `popdown` removes this controller while it is
                // dispatching the key event, which GTK does not survive.
                idle_add_local_once(move || popover.popdown());
                Propagation::Stop
            } else {
                Propagation::Proceed
            }
        });
        controllers.push(key.clone().upcast());
        root.add_controller(key);

        if self.autohide() {
            let popover = self.downgrade();
            let anchor = anchor.downgrade();
            let click_root = root.clone();
            let click = GestureClick::new();
            click.set_propagation_phase(PropagationPhase::Capture);
            click.connect_pressed(move |_, _, x, y| {
                let Some(popover) = popover.upgrade() else {
                    return;
                };
                // Presses on the anchor are left to the anchor itself (e.g. a
                // ToggleButton toggling off); the widget may already be gone.
                let inside_anchor = anchor.upgrade().and_then(|anchor| {
                    click_root
                        .compute_point(&anchor, &Point::new(x as f32, y as f32))
                        .map(|point| anchor.contains(f64::from(point.x()), f64::from(point.y())))
                });
                if inside_anchor == Some(true) {
                    return;
                }
                let inside = click_root
                    .compute_point(popover.upcast_ref::<Widget>(), &Point::new(x as f32, y as f32))
                    .map(|point| popover.contains(f64::from(point.x()), f64::from(point.y())))
                    .unwrap_or(false);
                if !inside {
                    // Deferred: `popdown` removes this controller while it is
                    // dispatching the press, which GTK does not survive.
                    idle_add_local_once(move || popover.popdown());
                }
            });
            controllers.push(click.clone().upcast());
            root.add_controller(click);
        }

        let popover = self.downgrade();
        let unmap_handler = anchor.connect_unmap(move |_| {
            if let Some(popover) = popover.upgrade() {
                popover.popdown();
            }
        });

        self.imp().dismissal.replace(Some(Dismissal {
            root: root.downgrade(),
            controllers,
            anchor: anchor.downgrade(),
            unmap_handler: Some(unmap_handler),
        }));
    }

    /// Removes the dismissal hooks installed by [`SmearorPopover::install_dismissal`].
    fn remove_dismissal(&self) {
        let Some(dismissal) = self.imp().dismissal.borrow_mut().take() else {
            return;
        };
        if let Some(root) = dismissal.root.upgrade() {
            for controller in dismissal.controllers {
                root.remove_controller(&controller);
            }
        }
        if let Some(anchor) = dismissal.anchor.upgrade()
            && let Some(handler_id) = dismissal.unmap_handler
        {
            anchor.disconnect(handler_id);
        }
    }
}

/// Extension trait forwarding [`SmearorPopover`]'s API to subclasses, in
/// the spirit of gtk-rs `*Ext` traits: methods like `popup` or
/// `set_relative_to` are inherent only on `SmearorPopover` itself, so
/// subclasses (e.g. `CompositeTemplate` types) reach them through this
/// trait instead of `upcast_ref` boilerplate.
pub trait SmearorPopoverExt: IsA<SmearorPopover> {
    /// See [`SmearorPopover::popup`].
    fn popup(&self) {
        self.upcast_ref::<SmearorPopover>().popup();
    }

    /// See [`SmearorPopover::present`].
    fn present(&self) {
        self.upcast_ref::<SmearorPopover>().present();
    }

    /// See [`SmearorPopover::popdown`].
    fn popdown(&self) {
        self.upcast_ref::<SmearorPopover>().popdown();
    }

    /// See [`SmearorPopover::relative_to`].
    fn relative_to(&self) -> Option<Widget> {
        self.upcast_ref::<SmearorPopover>().relative_to()
    }

    /// See [`SmearorPopover::set_relative_to`].
    fn set_relative_to(&self, anchor: Option<&impl IsA<Widget>>) {
        self.upcast_ref::<SmearorPopover>().set_relative_to(anchor);
    }

    /// See [`SmearorPopover::pointing_to`].
    fn pointing_to(&self) -> Option<Rect> {
        self.upcast_ref::<SmearorPopover>().pointing_to()
    }

    /// See [`SmearorPopover::set_pointing_to`].
    fn set_pointing_to(&self, rect: Option<&Rect>) {
        self.upcast_ref::<SmearorPopover>().set_pointing_to(rect);
    }

    /// The `position` property (`Gtk.PositionType`), like `Gtk.Popover::position`.
    fn position(&self) -> PositionType {
        self.upcast_ref::<SmearorPopover>().position()
    }

    /// Setter for the `position` property.
    fn set_position(&self, position: PositionType) {
        self.upcast_ref::<SmearorPopover>().set_position(position);
    }

    /// The `autohide` property: whether an outside press closes the popover.
    fn autohide(&self) -> bool {
        self.upcast_ref::<SmearorPopover>().autohide()
    }

    /// Setter for the `autohide` property.
    fn set_autohide(&self, autohide: bool) {
        self.upcast_ref::<SmearorPopover>().set_autohide(autohide);
    }

    /// The `has-arrow` property (parity with `Gtk.Popover`; currently a no-op).
    fn has_arrow(&self) -> bool {
        self.upcast_ref::<SmearorPopover>().has_arrow()
    }

    /// Setter for the `has-arrow` property.
    fn set_has_arrow(&self, has_arrow: bool) {
        self.upcast_ref::<SmearorPopover>().set_has_arrow(has_arrow);
    }

    /// See [`SmearorPopover::connect_closed`]; the handler receives the
    /// receiver's own subclass type.
    fn connect_closed<F: Fn(&Self) + 'static>(&self, f: F) -> SignalHandlerId {
        self.upcast_ref::<SmearorPopover>().connect_local("closed", true, move |values| {
            if let Ok(popover) = values[0].get::<SmearorPopover>() {
                // Safe: `Self: IsA<SmearorPopover>` and the emitted
                // instance is always a `Self` on this signal.
                f(unsafe { popover.unsafe_cast_ref::<Self>() });
            }
            None
        })
    }
}

impl<T: IsA<SmearorPopover>> SmearorPopoverExt for T {}

/// Subclassing support, following the `Gtk.Popover`/`PopoverImpl` pattern.
pub trait SmearorPopoverImpl: WidgetImpl {}

unsafe impl<T: SmearorPopoverImpl> IsSubclassable<T> for SmearorPopover {
    fn class_init(class: &mut ::glib::Class<Self>) {
        Self::parent_class_init::<T>(class);
    }
}

#[cfg(test)]
mod tests {
    use super::SmearorPopover;
    use crate::layer::SmearorPopoverLayer;
    use gtk4::ApplicationWindow;
    use gtk4::Button;
    use gtk4::init;
    use gtk4::prelude::*;

    #[test]
    fn popup_attaches_to_enclosing_layer() {
        if init().is_err() {
            return;
        }
        let window = ApplicationWindow::default();
        let layer = SmearorPopoverLayer::new();
        let anchor = Button::new();
        layer.set_content(Some(&anchor));
        window.set_child(Some(&layer));
        // set_visible is clamped while the parent chain is hidden, so the
        // window must be shown before popup.
        window.present();

        let popover = SmearorPopover::new();
        popover.set_relative_to(Some(&anchor));
        popover.popup();

        assert!(popover.is_visible());
        assert_eq!(popover.parent(), Some(layer.clone().upcast()));
        popover.popdown();
        assert!(!popover.is_visible());
    }

    #[test]
    fn popup_without_layer_warns_and_stays_hidden() {
        if init().is_err() {
            return;
        }
        let anchor = Button::new();
        let popover = SmearorPopover::new();
        popover.set_relative_to(Some(&anchor));
        popover.popup();
        assert!(!popover.is_visible());
    }
}
