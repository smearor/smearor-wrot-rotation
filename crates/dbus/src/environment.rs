use crate::property::RotationProperty;
use smearor_wrot_rotation::RotationBackend;
use std::env;
use tracing::warn;

/// Widget configuration the process manager injects at spawn through
/// `IO_SMEAROR_ROTATION_*` environment variables.
///
/// One variable per `io.smearor.Rotation1` property - the property's
/// D-Bus name in `SCREAMING_SNAKE_CASE` below
/// [`ENV_PREFIX`](crate::ENV_PREFIX):
///
/// | Variable                                        | Format                          |
/// |-------------------------------------------------|---------------------------------|
/// | `IO_SMEAROR_ROTATION_ROTATION`                  | degrees (`f64`)                 |
/// | `IO_SMEAROR_ROTATION_FILL`                      | `true`/`false`, `1`/`0`, `on`/`off` |
/// | `IO_SMEAROR_ROTATION_FILL_STRATEGY`             | `fit`/`cover`/`clamp`           |
/// | `IO_SMEAROR_ROTATION_NATURAL_CHILD_SIZE`        | `true`/`false`, `1`/`0`, `on`/`off` |
/// | `IO_SMEAROR_ROTATION_MEASURE_ROTATED_BOUNDS`    | `true`/`false`, `1`/`0`, `on`/`off` |
/// | `IO_SMEAROR_ROTATION_GESTURE_ROTATION`          | `true`/`false`, `1`/`0`, `on`/`off` |
/// | `IO_SMEAROR_ROTATION_ANIMATIONS`                | `true`/`false`, `1`/`0`, `on`/`off` |
/// | `IO_SMEAROR_ROTATION_ANIMATION_SPEED_MS`        | `u64` milliseconds              |
/// | `IO_SMEAROR_ROTATION_ANIMATION_OVERSHOOT`       | `f64`                           |
/// | `IO_SMEAROR_ROTATION_ANIMATION_ZOOM`            | `f64` scale                     |
/// | `IO_SMEAROR_ROTATION_ANIMATION_KIND`            | `rotation-zoom`/`rotation`      |
/// | `IO_SMEAROR_ROTATION_INPUT_REGION`              | `true`/`false`, `1`/`0`, `on`/`off` |
///
/// `Rotation` is applied before `Animations` (declaration order), so a
/// spawn-time rotation always lands immediately even when animations
/// get enabled in the same environment.
pub struct EnvironmentOverrides {
    /// Collected `(property, raw value)` pairs, in `RotationProperty::ALL`
    /// order - absent variables stay absent.
    values: Vec<(RotationProperty, String)>,
}

impl EnvironmentOverrides {
    /// Collects every `IO_SMEAROR_ROTATION_*` variable present in the
    /// process environment.
    pub fn from_env() -> Self {
        Self::from_lookup(|name| env::var(name).ok())
    }

    /// Collects via `lookup`; `from_env`'s testable core.
    fn from_lookup(lookup: impl Fn(&'static str) -> Option<String>) -> Self {
        let values = RotationProperty::ALL
            .iter()
            .filter(|property| property.is_writable())
            .filter_map(|property| lookup(property.env_name()).map(|raw| (*property, raw)))
            .collect();
        Self { values }
    }

    /// Whether any `IO_SMEAROR_ROTATION_*` variable was set.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Applies every collected value to `backend` through the property's
    /// setter - the same path a D-Bus `Properties.Set` takes. Unparsable
    /// values are dropped with a warning, matching `initial_rotation`'s
    /// fall-back-to-default behavior.
    pub fn apply(&self, backend: &dyn RotationBackend) {
        for (property, raw) in &self.values {
            let Some(variant) = property.parse_env(raw) else {
                warn!(
                    property = property.dbus_name().as_str(),
                    value = raw,
                    env = property.env_name(),
                    "ignoring unparsable rotation env override"
                );
                continue;
            };
            property.set(backend, &variant);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EnvironmentOverrides;
    use crate::names::ENV_PREFIX;
    use crate::property::RotationProperty;
    use std::collections::HashMap;

    #[test]
    fn collects_only_present_variables() {
        let mut env = HashMap::new();
        env.insert("IO_SMEAROR_ROTATION_FILL", "true".to_string());
        env.insert("IO_SMEAROR_ROTATION_FILL_STRATEGY", "cover".to_string());
        let overrides = EnvironmentOverrides::from_lookup(|name| env.get(name).cloned());
        assert_eq!(overrides.values.len(), 2);
        assert_eq!(overrides.values[0].0, RotationProperty::Fill);
        assert_eq!(overrides.values[1].0, RotationProperty::FillStrategy);
    }

    #[test]
    fn empty_when_nothing_is_set() {
        let overrides = EnvironmentOverrides::from_lookup(|_| None);
        assert!(overrides.is_empty());
    }

    #[test]
    fn parses_all_property_formats() {
        let samples: &[(&str, &str)] = &[
            ("IO_SMEAROR_ROTATION_ROTATION", "90"),
            ("IO_SMEAROR_ROTATION_FILL", "on"),
            ("IO_SMEAROR_ROTATION_FILL_STRATEGY", "clamp"),
            ("IO_SMEAROR_ROTATION_ANIMATIONS", "1"),
            ("IO_SMEAROR_ROTATION_ANIMATION_SPEED_MS", "400"),
            ("IO_SMEAROR_ROTATION_ANIMATION_OVERSHOOT", "1.7"),
            ("IO_SMEAROR_ROTATION_ANIMATION_ZOOM", "0.8"),
            ("IO_SMEAROR_ROTATION_ANIMATION_KIND", "rotation"),
            ("IO_SMEAROR_ROTATION_INPUT_REGION", "off"),
        ];
        for (env_name, raw) in samples {
            let property = RotationProperty::ALL
                .iter()
                .find(|property| property.env_name() == *env_name)
                .unwrap_or_else(|| panic!("no property for {env_name}"));
            assert!(property.parse_env(raw).is_some(), "{env_name}={raw} failed to parse");
        }
        for bad in ["true-ish", "x", ""] {
            assert!(RotationProperty::Fill.parse_env(bad).is_none());
            assert!(RotationProperty::AnimationSpeedMs.parse_env(bad).is_none());
        }
    }

    #[test]
    fn env_names_share_the_prefix() {
        for property in RotationProperty::ALL.iter().filter(|property| property.is_writable()) {
            assert!(property.env_name().starts_with(ENV_PREFIX));
        }
    }
}
