use thiserror::Error;

/// Error returned by [`FillStrategy`](crate::FillStrategy)'s `FromStr`
/// when the input names no variant.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown fill strategy '{input}': expected \"fit\", \"cover\" or \"clamp\"")]
pub struct UnknownFillStrategy {
    /// The input that did not match a variant name.
    pub input: String,
}
