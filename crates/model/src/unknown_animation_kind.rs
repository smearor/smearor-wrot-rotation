use thiserror::Error;

/// Error returned by [`AnimationKind`](crate::AnimationKind)'s `FromStr`
/// when the input names no variant.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown animation kind '{input}': expected \"rotation-zoom\" or \"rotation\"")]
pub struct UnknownAnimationKind {
    /// The input that did not match a variant name.
    pub input: String,
}
