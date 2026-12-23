use std::fmt;
use std::fmt::Display;

/// A `io.smearor.Rotation1` method call carried a name the interface does
/// not declare - reported back to the caller as
/// `org.freedesktop.DBus.Error.UnknownMethod`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct UnknownMethod(pub String);

impl Display for UnknownMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown method: {}", self.0)
    }
}

impl std::error::Error for UnknownMethod {}
