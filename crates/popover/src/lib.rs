//! smearor-rotation-popover: in-window `Gtk.Popover` replacement for GTK4
//!
//! [`SmearorPopover`] renders inside a [`SmearorPopoverLayer`] instead of a
//! separate popup surface, so it follows whatever transformation ancestors
//! apply - most notably `smearor-wrot-rotation`'s `RotationWidget`.

#[cfg(feature = "adwaita")]
pub mod contents;
pub mod imp;
pub mod layer;
#[allow(clippy::module_inception)]
pub mod popover;

pub use layer::SmearorPopoverLayer;
pub use popover::SmearorPopover;
pub use popover::SmearorPopoverExt;
pub use popover::SmearorPopoverImpl;
