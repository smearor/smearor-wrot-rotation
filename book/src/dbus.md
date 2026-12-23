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

| Method        | Signature                | Description                                                              |
|---------------|--------------------------|--------------------------------------------------------------------------|
| `SetRotation` | `(d degrees) → ()`       | Absolute rotation in degrees; normalized into `0..360`, animated.        |
| `RotateBy`    | `(d delta_degrees) → ()` | Adds `delta_degrees` to the current rotation, animated.                  |
| `GetRotation` | `() → (d degrees)`       | Current rotation in degrees.                                             |

### Properties

| Property   | Type | Access | Description                             |
|------------|------|--------|-----------------------------------------|
| `Rotation` | `d`  | read   | Current rotation in degrees (`0..360`). |

### Signals

| Signal            | Signature     | Description                                                         |
|-------------------|---------------|---------------------------------------------------------------------|
| `RotationChanged` | `(d degrees)` | Emitted when the rotation settles (see debounce below).             |

`org.freedesktop.DBus.Properties.PropertiesChanged` is emitted together
with `RotationChanged`.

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
| `RotationService::initial_rotation()` | `SmearorRotation` from `PROCESS_MANAGER_ROTATION`, `0°` when unset/unparsable |
| `Drop` | Unregisters the object, disconnects `notify::rotation`, cancels pending emissions |

The registration closures keep the widget alive for the service's
lifetime; the `notify::rotation` forwarding uses a weak reference so no
reference cycle is created.

## Process manager integration

The process manager injects the spawn-time rotation through an environment
variable:

```rust
// constant exported as `smearor_rotation_dbus::ENV_ROTATION`
PROCESS_MANAGER_ROTATION=90
```

`RotationService::initial_rotation()` parses it into a `SmearorRotation`
(snapping exact `0`/`90`/`180`/`270` values to the quarter-turn variants).

## Signal debounce

`notify::rotation` fires per frame during gestures and animations. The
service debounces it by 200 ms of settle time before emitting
`RotationChanged` + `PropertiesChanged`, so subscribers see the final
value instead of every intermediate frame.

## Examples

```bash
DEST=io.gitlab.news_flash.NewsFlash
OBJ=/io/smearor/Rotation
IF=io.smearor.Rotation1

gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetRotation 90
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.RotateBy -45
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.GetRotation

# All properties at once:
gdbus call --session --dest $DEST --object-path $OBJ --method org.freedesktop.DBus.Properties.GetAll $IF
```

## Scope

This crate only serves `io.smearor.Rotation1`. Sibling interfaces from the
same family live next to their respective widgets:

- `io.smearor.Surface1` (opacity, click-through, background tint) → `smearor-translucency`
- `io.smearor.Style1` (color scheme, named colors) → `smearor-theme`
