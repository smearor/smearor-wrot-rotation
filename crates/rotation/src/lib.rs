//! smearor-wrot-rotation: GTK4 widget for rotating any GTK4 widget with input/output transformation

#[cfg(feature = "layer-shell")]
pub mod layer;
pub mod rotation;
pub mod widget;

pub use rotation::SmearorRotation;
pub use smearor_rotation_popover::SmearorPopover;
pub use smearor_rotation_popover::SmearorPopoverExt;
pub use smearor_rotation_popover::SmearorPopoverImpl;
pub use smearor_rotation_popover::SmearorPopoverLayer;
pub use widget::property_name;
pub use widget::rotation::RotationControlHandler;
pub use widget::widget::RotationWidget;
