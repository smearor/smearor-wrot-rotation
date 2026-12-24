use std::fmt;
use std::fmt::Display;

/// A `io.smearor.Rotation1` property access carried a name the interface
/// does not declare - gio answers the caller with an error on its own, so
/// this only surfaces in logs.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct UnknownProperty(pub String);

impl Display for UnknownProperty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown property: {}", self.0)
    }
}

impl std::error::Error for UnknownProperty {}
