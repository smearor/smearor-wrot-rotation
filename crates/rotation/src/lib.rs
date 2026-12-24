//! smearor-wrot-rotation: GTK4 widget for rotating any GTK4 widget with input/output transformation

pub mod animation_kind;
#[cfg(feature = "layer-shell")]
pub mod layer;
pub mod rotation;
pub mod unknown_animation_kind;
pub mod widget;

pub use animation_kind::AnimationKind;
pub use rotation::SmearorRotation;
pub use smearor_rotation_popover::SmearorPopover;
pub use smearor_rotation_popover::SmearorPopoverExt;
pub use smearor_rotation_popover::SmearorPopoverImpl;
pub use smearor_rotation_popover::SmearorPopoverLayer;
pub use unknown_animation_kind::UnknownAnimationKind;
pub use widget::fill_strategy::FillStrategy;
pub use widget::property_name;
pub use widget::rotation::RotationControlHandler;
pub use widget::unknown_fill_strategy::UnknownFillStrategy;
pub use widget::widget::RotationWidget;
