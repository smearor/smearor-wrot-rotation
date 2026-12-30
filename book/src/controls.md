# Rotation Controls

The `smearor-rotation-controls` crate ships ready-made widgets for
*setting* rotations — where `RotationWidget` is the container that
*applies* a rotation to its child, these are the interactive controls
a user turns.

All controls bind to a [`RotationBackend`](api.md): they read its
`rotation`, `rotation_mode`, `allowed_rotations` and
`preferred_rotations`, write through `set_rotation`, and follow live
changes through `watch`. The same control therefore works against
local backends (`SnapTurnBackend`, `OrientationTurnBackend`, a
`RotationWidget` itself) and against a remote `io.smearor.Rotation1`
service.

## TurnPick — a fixed vocabulary picker

`TurnPick` renders one toggle button per variant of a turn enum
(`QuarterTurn`, `SixthTurn`, …) with a glyph chosen by a closure:

```rust
use smearor_rotation_controls::TableSideGlyph;
use smearor_rotation_controls::TurnPick;

let pick = TurnPick::new(backend, |turn| TableSideGlyph::for_turn(turn).icon(40));
```

Buttons outside the backend's `allowed_rotations` are insensitive —
the user sees what exists vs. what is currently allowed. The active
button follows the backend's snap zone, so contract writes from
anywhere resync the pick.

Two glyph families ship with the crate: `TableSideGlyph` (the band
along the occupied edge) and `OrientationGlyph` (a
landscape/portrait outline).

## RotationDial — a free/stepped rotary control

`RotationDial` paints a compass face (rim, tick bars at allowed
positions, hollow dots at preferred positions, a needle) and turns
pointer input into rotation writes:

- **Single pointer** (mouse or touch): tap points the needle at the
  touched direction; dragging tracks the finger's angle.
- **Two fingers**: a rotate gesture turns the needle relative to the
  gesture start — the same write a drag produces, in the same frame.
- **`steps` mode**: values snap to the nearest `AllowedRotations`
  tick. **`free` mode**: the needle moves freely but *magnetizes* to
  `PreferredRotations` within `magnet` (default `7.5°`), releasing
  past `magnet × 1.5` (hysteresis).
- **`none` mode** or an empty `steps` vocabulary renders the dial
  insensitive.

```rust
use smearor_rotation_controls::CounterRotation;
use smearor_rotation_controls::RotationDial;

let dial = RotationDial::new(backend).with_counter_rotation(CounterRotation::View);
```

### CounterRotation — keeping the dial upright in a rotated view

A dial sitting inside a rotated `RotationWidget` (or any rotated
view) would spin with its surface. `CounterRotation` compensates:

| Mode | Chrome (rim, ticks, dots) | Needle | Pointer write |
|---|---|---|---|
| `None` | rotates with the surface (`+P`) | rotates with the surface | `r = θ` |
| `World` | stays viewer-upright (`−P`) | stays anchored to the surface (`r` + `P` on screen) | `r = θ` |
| `View` | stays viewer-upright (`−P`) | viewer-relative (`r` on screen) | `r = θ + P` |

- `None` is the pass-through default — right for controls living at
  screen level.
- `World` keeps the scale readable while the value stays glued to
  the rotating world — the painted-arrow look.
- `View` is the outside-viewer read: the needle's screen direction is
  the rotation value a person looking at the surface perceives.

The compensated rotation `P` defaults to the bound backend's own
`rotation()` — a dial controlling the view it sits in needs nothing
more. `with_counter_source` redirects `P` to any other source (e.g. a
view cell) when dial and view live in different backends.

A head's-up: a `RotationWidget` ships its own two-finger rotate
gesture. A dial *inside* a gesture-rotating parent competes for the
same finger pair — disable the parent's gesture
(`with_gesture_rotation_enabled(false)`) where a dial takes over.

### Frame arcs

`set_frame_arcs(true)` draws two arcs around the rim as a teaching
overlay: an amber arc from screen-up to the parent's up (`P`), and a
blue arc from screen-up to the needle's screen position. The three
frames — world, view, widget — become directly comparable.

## PreferredRotations

`preferred_rotations` is a soft, non-binding vocabulary: targets draw
as hollow dots and act as magnets in `free` mode. They never force a
value — direct `set_rotation` writes pass through unsnapped.

## Examples

```sh
cargo run -p smearor-rotation-controls --example orientation_pick
cargo run -p smearor-rotation-controls --example quarter_turn_pick
cargo run -p smearor-rotation-controls --example rotation_dial
```

The dial example puts the control inside a `RotationWidget` parent
with live panels for every contract knob (mode, allowed, preferred)
and dial knob (counter mode, magnet, parent rotation) — the full
feature surface in one window.
