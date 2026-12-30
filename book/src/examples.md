# Examples

The library ships with example applications demonstrating the `RotationWidget` in action. All of them serve the [`io.smearor.Rotation1`](dbus.md) interface on their D-Bus connection, so they can be remote-controlled like smearor-managed applications.

## Interactive Demo

A single `RotationWidget` with live controls for all configurable properties.

![Interactive Demo](assets/interactive-demo.png)

### Launch

```sh
cargo run -p smearor-wrot-rotation --example interactive_demo
```

### Description

The interactive demo provides a control panel with:

- **Animation switch**: Toggle animations on/off
- **Speed slider**: Adjust animation duration (100–3000ms)
- **Overshoot slider**: Adjust spring overshoot intensity (0.1–5.0)
- **Gesture rotation switch**: Enable/disable two-finger twist gestures
- **Snap buttons**: Instantly rotate to 0°, 90°, 180°, or 270° with animation
- **Manual angle slider**: Set arbitrary rotation (0–360°) without animation

The rotated content contains interactive widgets (button, text entry, status label) to verify that coordinate transformation works correctly at all angles.

## Nested Demo

Two nested `RotationWidget` instances demonstrating that coordinate translation, input region masking, and animations work correctly in nested layouts.

![Nested Demo](assets/nested-demo.png)

### Launch

```sh
cargo run -p smearor-wrot-rotation --example nested_demo
```

### Description

The nested demo features:

- **Outer widget**: Gesture rotation enabled, with its own snap buttons and manual angle slider
- **Inner widget**: Gesture rotation disabled by default to avoid gesture conflicts, with independent snap buttons and controls
- **Both widgets**: Independent animation, speed, and overshoot settings

The inner widget's controls are placed inside the outer rotation, so they rotate together with the outer widget. This demonstrates that:

1. Coordinate transformation works through multiple rotation layers
2. Input region masking correctly handles nested rotated bounds
3. Gesture rotation can be selectively enabled/disabled per widget to prevent conflicts
4. Interactive widgets (buttons, text entries) remain fully clickable at all nested rotation angles

Only the outer widget serves `io.smearor.Rotation1` - the object path is a singleton per application, and the outer rotation is the window rotation the process manager controls.

## Remote Control Demo

A minimal application shipping with `smearor-rotation-dbus`: a window whose content rotates in response to `io.smearor.Rotation1` calls.

### Launch

```sh
cargo run -p smearor-rotation-dbus --example remote_control

# Spawn-time configuration injected by the process manager:
IO_SMEAROR_ROTATION_ROTATION=180 IO_SMEAROR_ROTATION_FILL=true cargo run -p smearor-rotation-dbus --example remote_control
```

### Remote control

```sh
gdbus call --session --dest io.smearor.wrot.rotation.dbus_demo \
    --object-path /io/smearor/Rotation \
    --method io.smearor.Rotation1.SetRotation 90

gdbus call --session --dest io.smearor.wrot.rotation.dbus_demo \
    --object-path /io/smearor/Rotation \
    --method io.smearor.Rotation1.RotateBy -15
```

## Rotation Controls

The `smearor-rotation-controls` crate ships three interactive demos
for its widgets (see [Rotation Controls](controls.md)):

```sh
cargo run -p smearor-rotation-controls --example orientation_pick
cargo run -p smearor-rotation-controls --example quarter_turn_pick
cargo run -p smearor-rotation-controls --example rotation_dial
```

The dial example stages the `RotationDial` inside a `RotationWidget`
parent with live panels for the whole contract surface
(`RotationMode`, `AllowedRotations`, `PreferredRotations`) and the
dial knobs (`CounterRotation`, magnet radius, parent rotation). A
second dial drives the parent's own rotation, frame arcs and frame
markers visualize the world/view/widget frames, and an angle-maths
section shows the intermediate values.
