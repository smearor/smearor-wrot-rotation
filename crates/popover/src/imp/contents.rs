use crate::contents::SmearorPopoverContents;
use glib::object_subclass;
use gtk4::Box;
use gtk4::subclass::prelude::*;

/// Implementation details of [`SmearorPopoverContents`].
///
/// Exists only to carry the CSS node name `contents`: Adwaita's
/// `popover > contents` rule paints the popover chrome (background,
/// border-radius, shadow, padding) on it.
#[derive(Debug, Default)]
pub struct SmearorPopoverContentsImpl;

#[object_subclass]
impl ObjectSubclass for SmearorPopoverContentsImpl {
    const NAME: &'static str = "SmearorPopoverContents";
    type Type = SmearorPopoverContents;
    type ParentType = Box;

    fn class_init(klass: &mut Self::Class) {
        klass.set_css_name("contents");
    }
}

impl ObjectImpl for SmearorPopoverContentsImpl {}

impl WidgetImpl for SmearorPopoverContentsImpl {}

impl BoxImpl for SmearorPopoverContentsImpl {}
