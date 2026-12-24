use std::fmt;
use std::fmt::Display;

/// Error returned by [`FillStrategy`](crate::FillStrategy)'s `FromStr`
/// when the input names no variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownFillStrategy {
    /// The input that did not match a variant name.
    pub input: String,
}

impl Display for UnknownFillStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown fill strategy '{}': expected \"fit\", \"cover\" or \"clamp\"", self.input)
    }
}

impl std::error::Error for UnknownFillStrategy {}
