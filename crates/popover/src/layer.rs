use crate::imp::layer::SmearorPopoverLayerImpl;
use crate::popover::SmearorPopover;
use glib::Object;
use glib::subclass::prelude::*;
use gtk4::Accessible;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::Widget;
use gtk4::prelude::*;

glib::wrapper! {
    /// Layer holding the window content plus every [`SmearorPopover`].
    ///
    /// All children - the content and each open popover - receive the full
    /// layer allocation; a [`SmearorPopover`] positions its own child next
    /// to its anchor inside that space. Keeping the layer inside a
    /// `RotationWidget` makes popovers rotate with the window
    /// content instead of rendering as separate popup surfaces.
    pub struct SmearorPopoverLayer(ObjectSubclass<SmearorPopoverLayerImpl>)
        @extends Widget,
        @implements Accessible, Buildable, ConstraintTarget;
}

impl Default for SmearorPopoverLayer {
    fn default() -> Self {
        Self::new()
    }
}

impl SmearorPopoverLayer {
    /// Creates an empty layer; the window content is attached via
    /// [`SmearorPopoverLayer::set_content`].
    pub fn new() -> Self {
        Object::new()
    }

    /// The layer enclosing `anchor`, or `None` when `anchor` is not inside one.
    pub fn for_widget(anchor: &impl IsA<Widget>) -> Option<Self> {
        anchor.ancestor(Self::static_type()).and_downcast()
    }

    /// Attaches the regular window content; receives the full layer area.
    pub fn set_content(&self, content: Option<&impl IsA<Widget>>) {
        if let Some(old) = self.imp().content.borrow_mut().take() {
            old.unparent();
        }
        if let Some(content) = content {
            let widget = content.clone().upcast::<Widget>();
            WidgetExt::set_parent(&widget, self.upcast_ref::<Widget>());
            self.imp().content.replace(Some(widget));
        }
    }

    /// The regular window content held by the layer.
    pub fn content(&self) -> Option<Widget> {
        self.imp().content.borrow().clone()
    }

    /// Parents a popover into the layer (topmost position); callers only
    /// need [`SmearorPopover::popup`].
    pub fn add_popover(&self, popover: &SmearorPopover) {
        WidgetExt::set_parent(popover.upcast_ref::<Widget>(), self.upcast_ref::<Widget>());
    }

    /// Removes a popover from the layer.
    pub fn remove_popover(&self, popover: &SmearorPopover) {
        if popover.parent().is_some_and(|parent| parent == *self.upcast_ref::<Widget>()) {
            WidgetExt::unparent(popover.upcast_ref::<Widget>());
        }
    }
}
