# D-Bus interface `io.smearor.Rotation1`

Rotation control for a [`RotationWidget`](crates/rotation/src/widget/widget.rs)-wrapped
window subtree. Served by the `smearor-rotation-dbus` crate
([`RotationService`](crates/dbus/src/service.rs)) on the host
application's own D-Bus connection.

|             |                        |
|-------------|------------------------|
| Interface   | `io.smearor.Rotation1` |
| Object path | `/io/smearor/Rotation` |

## Methods

| Method        | Signature                | Description                                                                                                    |
|---------------|--------------------------|----------------------------------------------------------------------------------------------------------------|
| `SetRotation` | `(d degrees) → ()`       | Set the absolute rotation of the content in degrees. Arbitrary values; normalized into `0..360` by the widget. |
| `RotateBy`    | `(d delta_degrees) → ()` | Add `delta_degrees` to the current rotation.                                                                   |
| `GetRotation` | `() → (d degrees)`       | Current rotation in degrees.                                                                                   |
| `SetFill`                   | `(b value) → ()`           | Stretch the child to fill the allocation.                                                                    |
| `GetFill`                   | `() → (b value)`           | Whether `Fill` is enabled.                                                                                   |
| `SetFillStrategy`           | `(s value) → ()`           | `"fit"`, `"cover"` or `"clamp"`.                                                                             |
| `GetFillStrategy`           | `() → (s value)`           | Current fill strategy.                                                                                       |
| `SetNaturalChildSize`       | `(b value) → ()`           | Allocate the measured natural size.                                                                          |
| `GetNaturalChildSize`       | `() → (b value)`           | Whether `NaturalChildSize` is enabled.                                                                       |
| `SetMeasureRotatedBounds`   | `(b value) → ()`           | Request the rotated bounding box as the widget's size.                                                       |
| `GetMeasureRotatedBounds`   | `() → (b value)`           | Whether `MeasureRotatedBounds` is enabled.                                                                   |
| `SetGestureRotation`        | `(b value) → ()`           | Two-finger rotate gesture.                                                                                   |
| `GetGestureRotation`        | `() → (b value)`           | Whether `GestureRotation` is enabled.                                                                        |
| `SetAnimations`             | `(b value) → ()`           | Animate rotation transitions.                                                                                |
| `GetAnimations`             | `() → (b value)`           | Whether `Animations` is enabled.                                                                             |
| `SetAnimationSpeedMs`       | `(t value) → ()`           | Transition duration in milliseconds.                                                                         |
| `GetAnimationSpeedMs`       | `() → (t value)`           | Current transition duration.                                                                                 |
| `SetAnimationOvershoot`     | `(d value) → ()`           | Spring overshoot amount.                                                                                     |
| `GetAnimationOvershoot`     | `() → (d value)`           | Current overshoot amount.                                                                                    |
| `SetAnimationZoom`          | `(d value) → ()`           | Scale at the dip of the rotation-zoom animation.                                                             |
| `GetAnimationZoom`          | `() → (d value)`           | Current zoom-dip scale.                                                                                      |
| `SetAnimationKind`          | `(s value) → ()`           | `"rotation-zoom"` or `"rotation"`.                                                                           |
| `GetAnimationKind`          | `() → (s value)`           | Current animation kind.                                                                                      |
| `SetInputRegion`            | `(b value) → ()`           | Clamp the surface input region to the rotated rect.                                                          |
| `GetInputRegion`            | `() → (b value)`           | Whether `InputRegion` is enabled.                                                                            |

Every `Set<Name>`/`Get<Name>` pair mirrors
`org.freedesktop.DBus.Properties.Set`/`Get` on the equally-named
property - `SetRotation`/`GetRotation` are simply the `Rotation`
instances of that scheme.

## Properties

All `RotationWidget` configuration is exposed as read-write properties.
Enum values travel as strings; writes behave exactly like the widget's
setters and emit `PropertiesChanged` like any other change source.

| Property               | Type | Access    | Description                                                      |
|------------------------|------|-----------|------------------------------------------------------------------|
| `Rotation`             | `d`  | readwrite | Current rotation in degrees; writes animate, like `SetRotation`. |
| `Fill`                 | `b`  | readwrite | Stretch the child to fill the allocation.                        |
| `FillStrategy`         | `s`  | readwrite | `"fit"`, `"cover"` or `"clamp"`.                                 |
| `NaturalChildSize`     | `b`  | readwrite | Allocate the measured natural size instead of the fit.           |
| `MeasureRotatedBounds` | `b`  | readwrite | Request the rotated bounding box as the widget's size.           |
| `GestureRotation`      | `b`  | readwrite | Two-finger rotate gesture.                                       |
| `Animations`           | `b`  | readwrite | Animate rotation transitions.                                    |
| `AnimationSpeedMs`     | `t`  | readwrite | Transition duration in milliseconds.                             |
| `AnimationOvershoot`   | `d`  | readwrite | Spring overshoot amount.                                         |
| `AnimationZoom`        | `d`  | readwrite | Scale at the dip of the rotation-zoom animation.                 |
| `AnimationKind`        | `s`  | readwrite | `"rotation-zoom"` or `"rotation"`.                               |
| `InputRegion`          | `b`  | readwrite | Clamp the surface input region to the rotated rect.              |

## Signals

| Signal            | Signature     | Description                                                                             |
|-------------------|---------------|-----------------------------------------------------------------------------------------|
| `RotationChanged` | `(d degrees)` | Emitted whenever the rotation changes (via any source); debounced to the settled value. |

`org.freedesktop.DBus.Properties.PropertiesChanged` carries every
property changed inside the 200 ms settle window - `Rotation` together
with `RotationChanged`. All properties declare
`org.freedesktop.DBus.Property.EmitsChangedSignal=true`, so clients may
rely on the push notification instead of polling.

## Notes

- The rotation covers the whole subtree below `RotationWidget`; input is transformed accordingly by the widget.
- Values outside `0..360` wrap around — `SetRotation 450` equals `90`.
- The process manager passes the spawn-time configuration via
  `IO_SMEAROR_ROTATION_*` environment variables - one per property, named
  after the D-Bus property below the `IO_SMEAROR_ROTATION` prefix
  (`smearor_rotation_dbus::ENV_PREFIX`). `EnvironmentOverrides::from_env()
  .apply(&widget)` applies them all through the property setters;
  `RotationService::initial_rotation()` parses just
  `IO_SMEAROR_ROTATION_ROTATION` (`smearor_rotation_dbus::ENV_ROTATION`)
  for the deferred-apply case.

## Examples

```bash
DEST=io.gitlab.news_flash.NewsFlash
OBJ=/io/smearor/Rotation
IF=io.smearor.Rotation1

gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetRotation 90
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.RotateBy -45
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.GetRotation

# Setter/getter methods (same effect as Properties.Set/Get):
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetFillStrategy cover
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.GetAnimations

# Properties: read, write, all at once:
gdbus call --session --dest $DEST --object-path $OBJ --method org.freedesktop.DBus.Properties.Get $IF FillStrategy
gdbus call --session --dest $DEST --object-path $OBJ --method org.freedesktop.DBus.Properties.Set $IF FillStrategy "<'cover'>"
gdbus call --session --dest $DEST --object-path $OBJ --method org.freedesktop.DBus.Properties.GetAll $IF
```
