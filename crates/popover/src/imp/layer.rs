use crate::layer::SmearorPopoverLayer;
use glib::object_subclass;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::cell::RefCell;

/// Implementation details of [`SmearorPopoverLayer`].
///
/// The layer is a bin: every child - the content plus each open popover -
/// receives the full allocation. Popovers position their own child inside
/// that space. A `Gtk.Widget` without a layout manager does not allocate
/// children by itself, hence the explicit `measure`/`size_allocate` below.
#[derive(Debug, Default)]
pub struct SmearorPopoverLayerImpl {
    /// The regular window content held by the layer.
    pub content: RefCell<Option<Widget>>,
}

#[object_subclass]
impl ObjectSubclass for SmearorPopoverLayerImpl {
    const NAME: &'static str = "SmearorPopoverLayer";
    type Type = SmearorPopoverLayer;
    type ParentType = Widget;
}

impl ObjectImpl for SmearorPopoverLayerImpl {
    fn dispose(&self) {
        let mut child = self.obj().first_child();
        while let Some(current) = child {
            child = current.next_sibling();
            current.unparent();
        }
    }
}

impl WidgetImpl for SmearorPopoverLayerImpl {
    /// Largest minimum/natural size across visible children.
    fn measure(&self, orientation: Orientation, for_size: i32) -> (i32, i32, i32, i32) {
        let mut minimum = 0;
        let mut natural = 0;
        let mut child = self.obj().first_child();
        while let Some(widget) = child {
            if widget.is_visible() {
                let (child_minimum, child_natural, _, _) = widget.measure(orientation, for_size);
                minimum = minimum.max(child_minimum);
                natural = natural.max(child_natural);
            }
            child = widget.next_sibling();
        }
        (minimum, natural, -1, -1)
    }

    /// Every visible child gets the layer's full allocation; hidden children
    /// (e.g. a closed [`crate::popover::SmearorPopover`]) are not
    /// allocated so they cannot claim space.
    fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
        self.parent_size_allocate(width, height, baseline);
        let mut child = self.obj().first_child();
        while let Some(widget) = child {
            if widget.is_visible() {
                widget.allocate(width, height, baseline, None);
            }
            child = widget.next_sibling();
        }
    }
}
