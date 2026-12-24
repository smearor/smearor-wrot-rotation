# Layout and Input Transformation

## Layout Manager

`RotationWidget` delegates its measurement and layout to a custom `RotatedLayout` manager.

- **`measure`**: Computes the size of the rotated bounding box containing the rotated child widget. For a child with natural size $(W \times H)$ rotated by angle $\theta$, the bounding box dimensions are:
  - $\text{bbox\_width} = W \cdot |\cos\theta| + H \cdot |\sin\theta|$
  - $\text{bbox\_height} = W \cdot |\sin\theta| + H \cdot |\cos\theta|$
- **`allocate`**: Translates to the center, applies the GSK transformation matrix (rotate, scale), and translates back to draw the child on the screen.

## Coordinate Transformation

Because the child is physically rotated on the screen, GDK's native event location checks would normally deliver clicks to incorrect parts of the child widget.


<img src="img/input-transform.svg" alt="input_transform maps a pointer position in rotated screen space back into unrotated child space by rotating around the widget center by minus theta">

`RotationWidget` implements a reverse coordinate mapping function:

```rust
pub fn input_transform(&self, x: f64, y: f64) -> (f64, f64)
```

This function maps screen-relative coordinates back to child-relative coordinates, ensuring full button clickability, slider adjustments, and focus changes work flawlessly inside the rotated box.

## Precise Input Region Masks

Transparent parts of the widget's bounding box are made click-through via:

```rust
pub trait RotatedRegionCalculator
```

This rasterization line-scanning routine calculates a pixel-precise polygon region representing the actual rotated visual frame. This region is then supplied to the window's GDK surface using `set_input_region()`.

## Gesture Rotation

The `RotationWidget` processes `GestureRotate` events by default. This can be optionally disabled via `set_gesture_rotation_enabled(false)` or `with_gesture_rotation_enabled(false)` at construction time. When disabled, the gesture controller's propagation phase is set to `None`, meaning it receives no events at all — the callbacks are never called, and the controller does not claim two-finger gesture sequences. This ensures child widgets retain full access to multi-touch gestures (e.g., pinch-to-zoom). The controller remains registered on the widget, allowing the feature to be toggled at runtime. Coordinate transformation and input region masks continue to function normally for programmatic rotations regardless of the gesture setting.

For a full visual overview of the input transform flow and architecture, see the [Architecture](architecture.md) page.
