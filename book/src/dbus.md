# D-Bus Control

The `smearor-rotation-dbus` crate serves the `io.smearor.Rotation1`
interface for a `RotationWidget`, so external tools — the smearor process
manager in particular — can rotate the wrapped content at runtime the same
way MPRIS controls media players.

```toml
[dependencies]
smearor-wrot-rotation = "0.3"
smearor-rotation-dbus = "0.3"
```

## Interface `io.smearor.Rotation1`

|             |                        |
|-------------|------------------------|
| Interface   | `io.smearor.Rotation1` |
| Object path | `/io/smearor/Rotation` |

### Methods

| Method                      | Signature                    | Description                                                          |
|-----------------------------|------------------------------|----------------------------------------------------------------------|
| `SetRotation`               | `(d degrees) → ()`           | Absolute rotation in degrees; normalized into `0..360`, animated.    |
| `RotateBy`                  | `(d delta_degrees) → ()`     | Adds `delta_degrees` to the current rotation, animated.              |
| `GetRotation`               | `() → (d degrees)`           | Current rotation in degrees.                                         |
| `SetFill`                   | `(b value) → ()`             | Stretch the child to fill the allocation.                            |
| `GetFill`                   | `() → (b value)`             | Whether `Fill` is enabled.                                           |
| `SetFillStrategy`           | `(s value) → ()`             | `"fit"`, `"cover"` or `"clamp"`.                                     |
| `GetFillStrategy`           | `() → (s value)`             | Current fill strategy.                                               |
| `SetNaturalChildSize`       | `(b value) → ()`             | Allocate the measured natural size.                                  |
| `GetNaturalChildSize`       | `() → (b value)`             | Whether `NaturalChildSize` is enabled.                               |
| `SetMeasureRotatedBounds`   | `(b value) → ()`             | Request the rotated bounding box as the widget's size.               |
| `GetMeasureRotatedBounds`   | `() → (b value)`             | Whether `MeasureRotatedBounds` is enabled.                           |
| `SetGestureRotation`        | `(b value) → ()`             | Two-finger rotate gesture.                                           |
| `GetGestureRotation`        | `() → (b value)`             | Whether `GestureRotation` is enabled.                                |
| `SetAnimations`             | `(b value) → ()`             | Animate rotation transitions.                                        |
| `GetAnimations`             | `() → (b value)`             | Whether `Animations` is enabled.                                     |
| `SetAnimationSpeedMs`       | `(t value) → ()`             | Transition duration in milliseconds.                                 |
| `GetAnimationSpeedMs`       | `() → (t value)`             | Current transition duration.                                         |
| `SetAnimationOvershoot`     | `(d value) → ()`             | Spring overshoot amount.                                             |
| `GetAnimationOvershoot`     | `() → (d value)`             | Current overshoot amount.                                            |
| `SetAnimationZoom`          | `(d value) → ()`             | Scale at the dip of the rotation-zoom animation.                     |
| `GetAnimationZoom`          | `() → (d value)`             | Current zoom-dip scale.                                              |
| `SetAnimationKind`          | `(s value) → ()`             | `"rotation-zoom"` or `"rotation"`.                                   |
| `GetAnimationKind`          | `() → (s value)`             | Current animation kind.                                              |
| `SetInputRegion`            | `(b value) → ()`             | Clamp the surface input region to the rotated rect.                  |
| `GetInputRegion`            | `() → (b value)`             | Whether `InputRegion` is enabled.                                    |

Every `Set<Name>`/`Get<Name>` pair mirrors
`org.freedesktop.DBus.Properties.Set`/`Get` on the equally-named
property — `SetRotation`/`GetRotation` are simply the `Rotation`
instances of that scheme.

### Properties

All properties are read-write and cover the widget's complete
configuration — the same surface `RotationWidget`'s Rust API exposes.
Enum-typed values travel as strings.

| Property               | Type | Access    | Description                                                        |
|------------------------|------|-----------|--------------------------------------------------------------------|
| `Rotation`             | `d`  | readwrite | Current rotation in degrees; writes animate, like `SetRotation`.   |
| `Fill`                 | `b`  | readwrite | Stretch the child to fill the allocation.                          |
| `FillStrategy`         | `s`  | readwrite | `"fit"`, `"cover"` or `"clamp"`.                                   |
| `NaturalChildSize`     | `b`  | readwrite | Allocate the measured natural size instead of the fit.             |
| `MeasureRotatedBounds` | `b`  | readwrite | Request the rotated bounding box as the widget's size.             |
| `GestureRotation`      | `b`  | readwrite | Two-finger rotate gesture.                                         |
| `Animations`           | `b`  | readwrite | Animate rotation transitions.                                      |
| `AnimationSpeedMs`     | `t`  | readwrite | Transition duration in milliseconds.                               |
| `AnimationOvershoot`   | `d`  | readwrite | Spring overshoot amount.                                           |
| `AnimationZoom`        | `d`  | readwrite | Scale at the dip of the rotation-zoom animation.                   |
| `AnimationKind`        | `s`  | readwrite | `"rotation-zoom"` or `"rotation"`.                                 |
| `InputRegion`          | `b`  | readwrite | Clamp the surface input region to the rotated rect.                |

Writes go through the same code path as the widget's setters — changes
made via D-Bus, the Rust API, gestures or animations are
indistinguishable and all emit `PropertiesChanged`.

### Signals

| Signal            | Signature     | Description                                                         |
|-------------------|---------------|---------------------------------------------------------------------|
| `RotationChanged` | `(d degrees)` | Emitted when the rotation settles (see debounce below).             |

`org.freedesktop.DBus.Properties.PropertiesChanged` carries every
changed property once per settle window — including `Rotation` together
with `RotationChanged`. All properties declare
`org.freedesktop.DBus.Property.EmitsChangedSignal=true`, so clients may
rely on the push notification instead of polling.

## `RotationService`

```rust
use smearor_rotation_dbus::RotationService;
use smearor_wrot_rotation::RotationWidget;

let widget = RotationWidget::new(RotationService::initial_rotation());
// ... wire the widget into the window ...

if let Some(connection) = application.dbus_connection() {
    let service = RotationService::register(&connection, &widget);
    // keep `service` alive for the window's lifetime; dropping it
    // unregisters the D-Bus object and detaches signal forwarding
}
```

| API | Description |
|-----|-------------|
| `RotationService::register(&DBusConnection, &RotationWidget)` | Registers the object; `None` when registration fails (e.g. no session bus) |
| `RotationService::register_for_application(&Application, &RotationWidget)` | Convenience pulling `application.dbus_connection()` |
| `RotationService::initial_rotation()` | `SmearorRotation` from `IO_SMEAROR_ROTATION_ROTATION`, `0°` when unset/unparsable |
| `EnvironmentOverrides::from_env()` | Collects every set `IO_SMEAROR_ROTATION_*` variable |
| `EnvironmentOverrides::apply(&RotationWidget)` | Applies the collected values through the property setters |
| `Drop` | Unregisters the object, disconnects the `notify` forwarding, cancels pending emissions |

The registration closures keep the widget alive for the service's
lifetime; the `notify` forwarding uses weak references so no reference
cycle is created.

## Process manager integration

The process manager injects the spawn-time configuration through environment
variables - one per property, named after the D-Bus property below the
`IO_SMEAROR_ROTATION` prefix (`smearor_rotation_dbus::ENV_PREFIX`):

| Variable | Format |
|----------|--------|
| `IO_SMEAROR_ROTATION_ROTATION` | degrees (`f64`) |
| `IO_SMEAROR_ROTATION_FILL` | `true`/`false`, `1`/`0`, `on`/`off` |
| `IO_SMEAROR_ROTATION_FILL_STRATEGY` | `fit`/`cover`/`clamp` |
| `IO_SMEAROR_ROTATION_NATURAL_CHILD_SIZE` | `true`/`false`, `1`/`0`, `on`/`off` |
| `IO_SMEAROR_ROTATION_MEASURE_ROTATED_BOUNDS` | `true`/`false`, `1`/`0`, `on`/`off` |
| `IO_SMEAROR_ROTATION_GESTURE_ROTATION` | `true`/`false`, `1`/`0`, `on`/`off` |
| `IO_SMEAROR_ROTATION_ANIMATIONS` | `true`/`false`, `1`/`0`, `on`/`off` |
| `IO_SMEAROR_ROTATION_ANIMATION_SPEED_MS` | `u64` milliseconds |
| `IO_SMEAROR_ROTATION_ANIMATION_OVERSHOOT` | `f64` |
| `IO_SMEAROR_ROTATION_ANIMATION_ZOOM` | `f64` scale |
| `IO_SMEAROR_ROTATION_ANIMATION_KIND` | `rotation-zoom`/`rotation` |
| `IO_SMEAROR_ROTATION_INPUT_REGION` | `true`/`false`, `1`/`0`, `on`/`off` |

```rust
EnvironmentOverrides::from_env().apply(&rotation_widget);
```

applies every variable that is set through the same setters a D-Bus
`Properties.Set` call takes; unparsable values are dropped with a warning.
`Rotation` is applied before `Animations`, so a spawn-time rotation always
lands immediately even when animations get enabled in the same environment.

For just the rotation - e.g. to animate to it after the widget maps -
`RotationService::initial_rotation()` parses `IO_SMEAROR_ROTATION_ROTATION`
(the `smearor_rotation_dbus::ENV_ROTATION` constant) into a
`SmearorRotation`, snapping exact `0`/`90`/`180`/`270` values to the
quarter-turn variants.

## Signal debounce

`notify` fires per frame during gestures and animations.


<img src="img/dbus-debounce.svg" alt="SignalForwarding debounce: a dense stream of notify::rotation ticks is accumulated over a 200ms settle window and emitted as a single PropertiesChanged plus RotationChanged">

The service accumulates all changed properties over 200 ms of settle
time and emits a single `PropertiesChanged` (plus `RotationChanged`
when the rotation itself moved), so subscribers see final values
instead of every intermediate frame.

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
gdbus call --session --dest $DEST --object-path $OBJ --method org.freedesktop.DBus.Properties.Set $IF Animations "<false>"
gdbus call --session --dest $DEST --object-path $OBJ --method org.freedesktop.DBus.Properties.GetAll $IF
```

## Scope

This crate only serves `io.smearor.Rotation1`. Sibling interfaces from the
same family live next to their respective widgets:

- `io.smearor.Surface1` (opacity, click-through, background tint) → `smearor-translucency`
- `io.smearor.Style1` (color scheme, named colors) → `smearor-theme`
