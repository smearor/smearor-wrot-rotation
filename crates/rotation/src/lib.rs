//! smearor-wrot-rotation: GTK4 widget for rotating any GTK4 widget with input/output transformation

pub mod backend;
pub mod control;
#[cfg(feature = "layer-shell")]
pub mod layer;
pub mod orientation_turn_backend;
pub mod rotation;
pub mod snap_turn;
pub mod snap_turn_backend;
pub mod spin_backend;
pub mod widget;

pub use backend::RotationBackend;
pub use backend::WatchCallback;
pub use control::RotationControl;
pub use orientation_turn_backend::OrientationTurnBackend;
pub use rotation::SmearorRotation;
pub use smearor_rotation_popover::SmearorPopover;
pub use smearor_rotation_popover::SmearorPopoverExt;
pub use smearor_rotation_popover::SmearorPopoverImpl;
pub use smearor_rotation_popover::SmearorPopoverLayer;
pub use snap_turn::SnapTurn;
pub use snap_turn_backend::SnapTurnBackend;
pub use spin_backend::SpinBackend;
pub use widget::property_name;
pub use widget::rotation::RotationControlHandler;
pub use widget::widget::RotationWidget;
