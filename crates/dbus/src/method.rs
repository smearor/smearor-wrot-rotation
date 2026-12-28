use crate::property::RotationProperty;
use crate::unknown_method::UnknownMethod;
use glib::Variant;
use gtk4::gio::DBusMethodInvocation;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::well_known::ERROR_INVALID_ARGS;
use smearor_commons_geometry::Degrees;
use smearor_commons_geometry::RotationRad;
use smearor_rotation_model::RotationCapabilities;
use smearor_wrot_rotation::RotationBackend;
use std::str::FromStr;

/// A method declared by `io.smearor.Rotation1` (see
/// `io.smearor.Rotation1.xml`). Beyond the rotation-specific calls, every
/// property `X` of the interface is reachable through a `SetX`/`GetX`
/// method pair - `SetRotation`/`GetRotation` are simply the
/// `Rotation`-property instances of that scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RotationMethod {
    /// `RotateBy(d delta_degrees)` - adds to the current rotation, animated.
    RotateBy,
    /// `SetX(v value)` - applies `value` to property `X`, e.g.
    /// `SetRotation`, `SetFill`, `SetFillStrategy`.
    Set(RotationProperty),
    /// `GetX() -> (v value)` - returns property `X`'s current value, e.g.
    /// `GetRotation`, `GetFill`, `GetFillStrategy`.
    Get(RotationProperty),
}

impl RotationMethod {
    /// Dispatches the call against `backend` and replies on
    /// `invocation`. Parameter mismatches - and writes a backend does
    /// not declare the capability for - are answered with
    /// `org.freedesktop.DBus.Error.InvalidArgs`.
    pub(crate) fn dispatch(&self, backend: &dyn RotationBackend, parameters: &Variant, invocation: DBusMethodInvocation) {
        match self {
            Self::RotateBy => match parameters.get::<(f64,)>() {
                Some((delta_degrees,)) if backend.capabilities().contains(RotationCapabilities::ROTATION) => {
                    let target = backend.rotation() + RotationRad::from_degrees(Degrees::new(delta_degrees));
                    backend.set_rotation(target);
                    invocation.return_value(None);
                }
                _ => self.invalid_args(invocation),
            },
            Self::Set(property) => {
                let valid = parameters.n_children() == 1 && property.set(backend, &parameters.child_value(0));
                if valid {
                    invocation.return_value(None);
                } else {
                    self.invalid_args(invocation);
                }
            }
            Self::Get(property) => {
                let result = Variant::tuple_from_iter([property.variant(backend)]);
                invocation.return_value(Some(&result));
            }
        }
    }

    /// Replies `InvalidArgs` with this method's expected signature.
    fn invalid_args(&self, invocation: DBusMethodInvocation) {
        let hint = match self {
            Self::RotateBy => "expected (delta_degrees: d)",
            Self::Set(property) => match property {
                RotationProperty::Rotation => "expected (degrees: d)",
                _ => "expected (value)",
            },
            Self::Get(_) => "expected ()",
        };
        invocation.return_dbus_error(ERROR_INVALID_ARGS, hint);
    }
}

impl FromStr for RotationMethod {
    type Err = UnknownMethod;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "RotateBy" => Ok(Self::RotateBy),
            _ => name
                .strip_prefix("Set")
                .and_then(|property| RotationProperty::from_str(property).ok().filter(RotationProperty::is_writable).map(Self::Set))
                .or_else(|| {
                    name.strip_prefix("Get")
                        .and_then(|property| RotationProperty::from_str(property).ok().map(Self::Get))
                })
                .ok_or_else(|| UnknownMethod(name.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RotationMethod;
    use crate::property::RotationProperty;
    use std::str::FromStr;

    #[test]
    fn parses_declared_method_names() {
        assert_eq!(RotationMethod::from_str("SetRotation"), Ok(RotationMethod::Set(RotationProperty::Rotation)));
        assert_eq!(RotationMethod::from_str("RotateBy"), Ok(RotationMethod::RotateBy));
        assert_eq!(RotationMethod::from_str("GetRotation"), Ok(RotationMethod::Get(RotationProperty::Rotation)));
        assert_eq!(RotationMethod::from_str("SetFill"), Ok(RotationMethod::Set(RotationProperty::Fill)));
        assert_eq!(RotationMethod::from_str("GetAnimationKind"), Ok(RotationMethod::Get(RotationProperty::AnimationKind)));
    }

    #[test]
    fn rejects_unknown_method_names() {
        assert!(RotationMethod::from_str("set_rotation").is_err());
        assert!(RotationMethod::from_str("Rotate").is_err());
        assert!(RotationMethod::from_str("SetFoo").is_err());
        assert!(RotationMethod::from_str("").is_err());
    }
}
