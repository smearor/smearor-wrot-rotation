//! The wire vocabulary of `io.smearor.Rotation1`.
//!
//! Everything here is `std`-only at the default feature set so headless
//! producers (process manager, launchers, tooling) can depend on the
//! contract without pulling GUI stacks. Optional integrations are
//! gated per dependency: `glib` adds the `glib::Enum` wiring used by
//! `smearor-wrot-rotation`'s `ParamSpec`s, `schemars` and
//! `async-graphql` add schema derivations for model-shaped consumers.
//!
//! The `Rotation` scalar itself lives in `smearor-commons-geometry`;
//! this crate owns the `IO_SMEAROR_ROTATION_*` names and the
//! `io.smearor.Rotation1` enum vocabulary.

mod allowed_rotations;
mod animation_kind;
mod board_spin_source;
pub mod env;
mod fill_strategy;
mod invalid_rotation_property;
pub mod property;
mod rotation_capabilities;
mod rotation_config;
mod rotation_mode;
mod rotation_property;
mod rotation_report;
mod supported_properties;
mod unknown_animation_kind;
mod unknown_fill_strategy;
mod unknown_rotation_mode;

pub use allowed_rotations::AllowedRotations;
pub use animation_kind::AnimationKind;
pub use board_spin_source::BoardSpinSource;
pub use fill_strategy::FillStrategy;
pub use invalid_rotation_property::InvalidRotationProperty;
pub use rotation_capabilities::RotationCapabilities;
pub use rotation_config::RotationConfig;
pub use rotation_mode::RotationMode;
pub use rotation_property::RotationProperty;
pub use rotation_report::RotationReport;
pub use supported_properties::SupportedProperties;
pub use unknown_animation_kind::UnknownAnimationKind;
pub use unknown_fill_strategy::UnknownFillStrategy;
pub use unknown_rotation_mode::UnknownRotationMode;
