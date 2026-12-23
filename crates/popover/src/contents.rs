use glib::Object;
use gtk4::Accessible;
use gtk4::Buildable;
use gtk4::ConstraintTarget;

mod imp {
    pub use crate::imp::contents::SmearorPopoverContentsImpl;
}

glib::wrapper! {
    /// Internal `contents` CSS node wrapping a
    /// [`crate::popover::SmearorPopover`]'s child under the
    /// `adwaita` feature so the theme paints the popover chrome on it.
    pub struct SmearorPopoverContents(ObjectSubclass<imp::SmearorPopoverContentsImpl>)
        @extends gtk4::Box, gtk4::Widget,
        @implements Accessible, Buildable, ConstraintTarget;
}

impl SmearorPopoverContents {
    /// An empty contents node.
    pub fn new() -> Self {
        Object::new()
    }
}

impl Default for SmearorPopoverContents {
    fn default() -> Self {
        Self::new()
    }
}
