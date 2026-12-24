use std::fmt;
use std::fmt::Display;

/// Error returned by [`AnimationKind`](crate::AnimationKind)'s `FromStr`
/// when the input names no variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownAnimationKind {
    /// The input that did not match a variant name.
    pub input: String,
}

impl Display for UnknownAnimationKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown animation kind '{}': expected \"rotation-zoom\" or \"rotation\"", self.input)
    }
}

impl std::error::Error for UnknownAnimationKind {}
