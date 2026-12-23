# Popovers in Rotated Windows

`Gtk.Popover` renders its content on a separate popup surface that does not
follow the transform of a `RotationWidget` — it would stay upright while the
window below it is rotated. `SmearorPopover` is an in-window replacement
that renders inside the regular widget tree, so it rotates together with
everything else.

The widgets live in the `smearor-rotation-popover` crate (the popover does
not depend on the rotation widget); `smearor-wrot-rotation` re-exports them
for compatibility, so both `smearor_rotation_popover::SmearorPopover` and
`smearor_wrot_rotation::SmearorPopover` work.

## Widgets

### `SmearorPopoverLayer`

A bin container that holds the window content plus every open popover. All
children receive the full layer allocation; a popover positions its own
child next to its anchor inside that space. The layer sits *inside* the
`RotationWidget`:

```rust
use smearor_rotation_popover::SmearorPopoverLayer;
use smearor_wrot_rotation::{RotationWidget, SmearorRotation};

let layer = SmearorPopoverLayer::new();
layer.set_content(Some(&window_content));

let rotation_widget = RotationWidget::new(SmearorRotation::new(90.0));
rotation_widget.set_child(Some(&layer));
window.set_child(Some(&rotation_widget));
```

| Method | Description |
|--------|-------------|
| `SmearorPopoverLayer::new()` | Creates an empty layer |
| `set_content(Option<&impl IsA<Widget>>)` | Attaches the regular window content |
| `content()` | The window content held by the layer |
| `for_widget(&impl IsA<Widget>)` | The layer enclosing a widget, if any |
| `add_popover` / `remove_popover` | Parenting used by `popup`; rarely called directly |

### `SmearorPopover`

Mirrors the commonly used `Gtk.Popover` API so existing call sites stay
nearly unchanged:

```rust
use smearor_rotation_popover::SmearorPopover;
use gtk4::Button;

let popover = SmearorPopover::new();
popover.set_relative_to(Some(&anchor_button));
popover.set_child(Some(&popover_content));  // `child` is a registered property
popover.popup();                            // `present()` is an alias

popover.connect_closed(|_| println!("closed"));
popover.popdown();
```

| API | Gtk.Popover equivalent | Description |
|-----|------------------------|-------------|
| `set_relative_to` / `relative_to` | `relative-to` | Anchor widget (remembered, not re-parented) |
| `set_pointing_to` / `pointing_to` | `pointing-to` | Rectangle in anchor coordinates to point at |
| `position` / `set_position` | `position` | `Gtk.PositionType`, default `Bottom` |
| `autohide` / `set_autohide` | `autohide` | Outside press closes the popover (default `true`) |
| `has_arrow` / `set_has_arrow` | `has-arrow` | API parity only; no arrow is rendered |
| `child` | `child` | Registered property — works from `Gtk.Builder`/Blueprint |
| `popup` / `present` | `popup` / `present` | Shows the popover on the enclosing layer |
| `popdown` | `popdown` | Hides the popover, emits `closed` |
| `connect_closed` | `closed` signal | Fired on `popdown` |

### Behavior

- **Dismissal**: while open, capture-phase controllers on the root window
  close the popover on `Escape` and on outside presses (when `autohide`),
  and the anchor is watched for `unmap`.
- **Re-anchoring**: the popover repositions itself on every layer
  `size_allocate`, so window resizes and rotation changes keep it glued to
  its anchor.
- **Hit-testing**: the popover spans the whole layer but only its child's
  rect is pickable — clicks elsewhere pass through (and trigger autohide).

### Subclassing

`SmearorPopover` follows the gtk-rs subclassing pattern:

- `SmearorPopoverImpl` — the `WidgetImpl`-style trait for `imp` modules.
- `SmearorPopoverExt` — extension trait forwarding the API to subclasses,
  so `CompositeTemplate` types call `self.popup()` instead of
  `upcast_ref` boilerplate. `connect_closed` on the trait hands the
  subclass type to the closure.

```rust
glib::wrapper! {
    pub struct SharePopover(ObjectSubclass<imp::SharePopover>)
        @extends gtk4::Widget, SmearorPopover;
}

impl SmearorPopoverImpl for imp::SharePopover {}
```

## Adwaita chrome (optional `adwaita` feature)

With the `adwaita` feature enabled the popover's CSS node is named
`popover`, gains the `background` style class, and the child is wrapped in
a `contents`-named box — the selector chain Adwaita themes
(`popover > contents`), so the themed popover chrome (background,
border-radius, shadow, padding) is painted on it:

```toml
[dependencies]
smearor-rotation-popover = { version = "0.3", features = ["adwaita"] }
```

The feature does not add a `libadwaita` dependency; it only activates the
CSS node names, which any matching theme picks up.

## Differences from `Gtk.Popover`

- The popover is clipped to the layer bounds rather than allowed to leave
  the window.
- The anchor is only remembered, not re-parented.
- `Gtk.MenuButton` cannot host it (`MenuButton.popover` requires
  `IsA<Popover>`); anchor it with `set_relative_to` and show it from the
  button's `clicked`/`toggled` handler instead.
