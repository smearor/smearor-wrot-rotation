use crate::names::ERROR_INVALID_ARGS;
use crate::unknown_method::UnknownMethod;
use glib::Variant;
use glib::prelude::*;
use gtk4::gio::DBusMethodInvocation;
use smearor_commons_geometry::Degrees;
use smearor_commons_geometry::RotationRad;
use smearor_wrot_rotation::RotationControlHandler;
use smearor_wrot_rotation::RotationWidget;
use smearor_wrot_rotation::SmearorRotation;
use std::str::FromStr;

/// A method declared by `io.smearor.Rotation1` (see
/// `io.smearor.Rotation1.xml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RotationMethod {
    /// `SetRotation(d degrees)` - sets the absolute rotation, animated.
    SetRotation,
    /// `RotateBy(d delta_degrees)` - adds to the current rotation, animated.
    RotateBy,
    /// `GetRotation() -> (d degrees)` - returns the current rotation.
    GetRotation,
}

impl RotationMethod {
    /// Dispatches the call against `widget` and replies on `invocation`.
    /// Parameter mismatches are answered with
    /// `org.freedesktop.DBus.Error.InvalidArgs`.
    pub(crate) fn dispatch(&self, widget: &RotationWidget, parameters: &Variant, invocation: DBusMethodInvocation) {
        match self {
            Self::SetRotation => match parameters.get::<(f64,)>() {
                Some((degrees,)) => {
                    widget.set_rotation_with_animation(SmearorRotation::new(Degrees::new(degrees)).into());
                    invocation.return_value(None);
                }
                None => self.invalid_args(invocation),
            },
            Self::RotateBy => match parameters.get::<(f64,)>() {
                Some((delta_degrees,)) => {
                    let target = widget.rotation() + RotationRad::from_degrees(Degrees::new(delta_degrees));
                    widget.set_rotation_with_animation(target);
                    invocation.return_value(None);
                }
                None => self.invalid_args(invocation),
            },
            Self::GetRotation => {
                let degrees: f64 = widget.rotation().degrees().into();
                invocation.return_value(Some(&(degrees,).to_variant()));
            }
        }
    }

    /// Replies `InvalidArgs` with this method's expected signature.
    fn invalid_args(&self, invocation: DBusMethodInvocation) {
        let hint = match self {
            Self::SetRotation => "expected (degrees: d)",
            Self::RotateBy => "expected (delta_degrees: d)",
            Self::GetRotation => "expected ()",
        };
        invocation.return_dbus_error(ERROR_INVALID_ARGS, hint);
    }
}

impl FromStr for RotationMethod {
    type Err = UnknownMethod;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "SetRotation" => Ok(Self::SetRotation),
            "RotateBy" => Ok(Self::RotateBy),
            "GetRotation" => Ok(Self::GetRotation),
            other => Err(UnknownMethod(other.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RotationMethod;
    use std::str::FromStr;

    #[test]
    fn parses_declared_method_names() {
        assert_eq!(RotationMethod::from_str("SetRotation"), Ok(RotationMethod::SetRotation));
        assert_eq!(RotationMethod::from_str("RotateBy"), Ok(RotationMethod::RotateBy));
        assert_eq!(RotationMethod::from_str("GetRotation"), Ok(RotationMethod::GetRotation));
    }

    #[test]
    fn rejects_unknown_method_names() {
        assert!(RotationMethod::from_str("set_rotation").is_err());
        assert!(RotationMethod::from_str("Rotate").is_err());
        assert!(RotationMethod::from_str("").is_err());
    }
}
