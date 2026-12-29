use thiserror::Error;

/// Error returned by [`RotationMode`](crate::RotationMode)'s `FromStr`
/// when the input names no variant.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown rotation mode '{input}': expected \"none\", \"steps\" or \"free\"")]
pub struct UnknownRotationMode {
    /// The input that did not match a variant name.
    pub input: String,
}
