use crate::AnimationKind;
use crate::FillStrategy;
use crate::RotationProperty;
use crate::env;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::Rotation;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_timing::Milliseconds;

/// Spawn-time rotation contract - injected as `IO_SMEAROR_ROTATION_*`
/// environment variables on every (re)start; the desired-state seed
/// for the child's `io.smearor.Rotation1` contract. `None` fields emit
/// no variable, leaving the child's own defaults in place.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[must_use]
pub struct RotationConfig {
    /// View orientation - the typed commons `Rotation` (snapped
    /// `QuarterTurn`/`SixthTurn`/`EighthTurn` or `Free`), injected as
    /// `IO_SMEAROR_ROTATION_ROTATION` degrees.
    pub rotation: Option<Rotation>,
    /// `IO_SMEAROR_ROTATION_FILL` - grow the child to fill the rotated
    /// allocation.
    pub fill: Option<bool>,
    /// `IO_SMEAROR_ROTATION_FILL_STRATEGY` - how `fill` resolves angles
    /// whose exact rotated-bounds solve is infeasible.
    pub fill_strategy: Option<FillStrategy>,
    /// `IO_SMEAROR_ROTATION_NATURAL_CHILD_SIZE` - measure the child at
    /// its natural size.
    pub natural_child_size: Option<bool>,
    /// `IO_SMEAROR_ROTATION_MEASURE_ROTATED_BOUNDS` - report rotated
    /// bounds to the layout.
    pub measure_rotated_bounds: Option<bool>,
    /// `IO_SMEAROR_ROTATION_GESTURE_ROTATION` - enable touch rotation
    /// gestures.
    pub gesture_rotation: Option<bool>,
    /// `IO_SMEAROR_ROTATION_ANIMATIONS` - animate rotation transitions.
    pub animations: Option<bool>,
    /// `IO_SMEAROR_ROTATION_ANIMATION_SPEED_MS` - transition duration in
    /// milliseconds.
    pub animation_speed_ms: Option<Milliseconds>,
    /// `IO_SMEAROR_ROTATION_ANIMATION_OVERSHOOT` - overshoot factor of
    /// the rotation spring.
    pub animation_overshoot: Option<Factor>,
    /// `IO_SMEAROR_ROTATION_ANIMATION_ZOOM` - zoom-out scale during
    /// animated rotations.
    pub animation_zoom: Option<ScaleFactor>,
    /// `IO_SMEAROR_ROTATION_ANIMATION_KIND` - `rotation-zoom` or plain
    /// `rotation`.
    pub animation_kind: Option<AnimationKind>,
    /// `IO_SMEAROR_ROTATION_INPUT_REGION` - rotate the input region
    /// along with the view.
    pub input_region: Option<bool>,
}

impl RotationConfig {
    /// The `IO_SMEAROR_ROTATION_*` environment pairs for every set
    /// field, in contract order.
    pub fn env_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(rotation) = self.rotation {
            pairs.push((env::IO_SMEAROR_ROTATION_ROTATION, rotation.degrees().to_string()));
        }
        if let Some(fill) = self.fill {
            pairs.push((env::IO_SMEAROR_ROTATION_FILL, fill.to_string()));
        }
        if let Some(strategy) = self.fill_strategy {
            pairs.push((env::IO_SMEAROR_ROTATION_FILL_STRATEGY, strategy.to_string()));
        }
        if let Some(natural_child_size) = self.natural_child_size {
            pairs.push((env::IO_SMEAROR_ROTATION_NATURAL_CHILD_SIZE, natural_child_size.to_string()));
        }
        if let Some(measure_rotated_bounds) = self.measure_rotated_bounds {
            pairs.push((env::IO_SMEAROR_ROTATION_MEASURE_ROTATED_BOUNDS, measure_rotated_bounds.to_string()));
        }
        if let Some(gesture_rotation) = self.gesture_rotation {
            pairs.push((env::IO_SMEAROR_ROTATION_GESTURE_ROTATION, gesture_rotation.to_string()));
        }
        if let Some(animations) = self.animations {
            pairs.push((env::IO_SMEAROR_ROTATION_ANIMATIONS, animations.to_string()));
        }
        if let Some(speed) = self.animation_speed_ms {
            pairs.push((env::IO_SMEAROR_ROTATION_ANIMATION_SPEED_MS, speed.to_string()));
        }
        if let Some(overshoot) = self.animation_overshoot {
            pairs.push((env::IO_SMEAROR_ROTATION_ANIMATION_OVERSHOOT, overshoot.to_string()));
        }
        if let Some(zoom) = self.animation_zoom {
            pairs.push((env::IO_SMEAROR_ROTATION_ANIMATION_ZOOM, zoom.to_string()));
        }
        if let Some(kind) = self.animation_kind {
            pairs.push((env::IO_SMEAROR_ROTATION_ANIMATION_KIND, kind.to_string()));
        }
        if let Some(input_region) = self.input_region {
            pairs.push((env::IO_SMEAROR_ROTATION_INPUT_REGION, input_region.to_string()));
        }
        pairs
    }

    /// Applies one `io.smearor.Rotation1` property to the desired
    /// state - the typed inverse of [`Self::env_pairs`].
    pub fn apply(&mut self, property: RotationProperty) {
        match property {
            RotationProperty::Rotation(degrees) => self.rotation = Some(Rotation::from_degrees(degrees)),
            RotationProperty::Fill(fill) => self.fill = Some(fill),
            RotationProperty::FillStrategy(strategy) => self.fill_strategy = Some(strategy),
            RotationProperty::NaturalChildSize(natural_child_size) => self.natural_child_size = Some(natural_child_size),
            RotationProperty::MeasureRotatedBounds(measure_rotated_bounds) => self.measure_rotated_bounds = Some(measure_rotated_bounds),
            RotationProperty::GestureRotation(gesture_rotation) => self.gesture_rotation = Some(gesture_rotation),
            RotationProperty::Animations(animations) => self.animations = Some(animations),
            RotationProperty::AnimationSpeedMs(speed) => self.animation_speed_ms = Some(speed),
            RotationProperty::AnimationOvershoot(overshoot) => self.animation_overshoot = Some(overshoot),
            RotationProperty::AnimationZoom(zoom) => self.animation_zoom = Some(zoom),
            RotationProperty::AnimationKind(kind) => self.animation_kind = Some(kind),
            RotationProperty::InputRegion(input_region) => self.input_region = Some(input_region),
            RotationProperty::SupportedProperties(_)
            | RotationProperty::RotationMode(_)
            | RotationProperty::AllowedRotations(_)
            | RotationProperty::PreferredRotations(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_contract::DBusProperty;

    /// An empty group emits no environment variables.
    #[test]
    fn test_env_pairs_empty() {
        assert!(RotationConfig::default().env_pairs().is_empty());
    }

    /// Every field maps to its `IO_SMEAROR_ROTATION_*` name in contract
    /// order.
    #[test]
    fn test_env_pairs_full() {
        let config = RotationConfig {
            rotation: Some(Rotation::from_degrees(90.0)),
            fill: Some(true),
            fill_strategy: Some(FillStrategy::Cover),
            natural_child_size: Some(true),
            measure_rotated_bounds: Some(false),
            gesture_rotation: Some(true),
            animations: Some(true),
            animation_speed_ms: Some(Milliseconds::new(500)),
            animation_overshoot: Some(Factor::new(1.5)),
            animation_zoom: Some(ScaleFactor::new(0.8)),
            animation_kind: Some(AnimationKind::Rotation),
            input_region: Some(false),
        };
        assert_eq!(
            config.env_pairs(),
            vec![
                ("IO_SMEAROR_ROTATION_ROTATION", "90".to_string()),
                ("IO_SMEAROR_ROTATION_FILL", "true".to_string()),
                ("IO_SMEAROR_ROTATION_FILL_STRATEGY", "cover".to_string()),
                ("IO_SMEAROR_ROTATION_NATURAL_CHILD_SIZE", "true".to_string()),
                ("IO_SMEAROR_ROTATION_MEASURE_ROTATED_BOUNDS", "false".to_string()),
                ("IO_SMEAROR_ROTATION_GESTURE_ROTATION", "true".to_string()),
                ("IO_SMEAROR_ROTATION_ANIMATIONS", "true".to_string()),
                ("IO_SMEAROR_ROTATION_ANIMATION_SPEED_MS", "500".to_string()),
                ("IO_SMEAROR_ROTATION_ANIMATION_OVERSHOOT", "1.5".to_string()),
                ("IO_SMEAROR_ROTATION_ANIMATION_ZOOM", "0.8".to_string()),
                ("IO_SMEAROR_ROTATION_ANIMATION_KIND", "rotation".to_string()),
                ("IO_SMEAROR_ROTATION_INPUT_REGION", "false".to_string()),
            ]
        );
    }

    /// `apply` round-trips with the contract's wire codec: properties
    /// parsed via `RotationProperty::from_wire` land in the matching
    /// config fields.
    #[test]
    fn test_apply() {
        let mut config = RotationConfig::default();
        config.apply(RotationProperty::from_wire(&crate::property::ROTATION, "180").expect("parses"));
        assert_eq!(config.rotation, Some(Rotation::from_degrees(180.0)));
        config.apply(RotationProperty::FillStrategy(FillStrategy::Clamp));
        assert_eq!(config.fill_strategy, Some(FillStrategy::Clamp));
        config.apply(RotationProperty::GestureRotation(true));
        assert_eq!(config.gesture_rotation, Some(true));
    }
}
