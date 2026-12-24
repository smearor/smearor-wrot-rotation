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

mod animation_kind;
pub mod env;
pub mod property;
mod fill_strategy;
mod unknown_animation_kind;
mod unknown_fill_strategy;

pub use animation_kind::AnimationKind;
pub use fill_strategy::FillStrategy;
pub use unknown_animation_kind::UnknownAnimationKind;
pub use unknown_fill_strategy::UnknownFillStrategy;
