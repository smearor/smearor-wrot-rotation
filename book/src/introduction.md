# Introduction

Welcome to the documentation for `smearor-wrot-rotation`.

This library provides a custom, hardware-accelerated GTK4 container widget—`RotationWidget`—capable of smoothly rotating any child GTK4 widget.

## Why smearor-wrot-rotation?

Rotating elements in modern desktop managers or complex graphical overlays is notoriously difficult, particularly because of input event routing and window boundary management. The `RotationWidget` solves these problems by providing:

1. **Custom GTK4 Layout Subclassing**: Integrates seamlessly with the GTK4 size measurement and layout allocation pipeline.
2. **Reverse Coordinate Mapping**: Maps external pointer (mouse and touch) events to rotated coordinates so the child can be fully interactive.
3. **Transparent Click-Through Regions**: Dynamically sets exact physical bounds onto the native window surface, letting mouse events pass through empty space.
4. **In-Window Popovers**: `SmearorPopover`/`SmearorPopoverLayer` (crate `smearor-rotation-popover`) render popover UI inside the rotated widget tree instead of on a separate popup surface.
5. **D-Bus Control**: The companion crate `smearor-rotation-dbus` serves `io.smearor.Rotation1`, letting external tools rotate the window content at runtime.

## Getting Started

Head over to the [Quick Start](quickstart.md) page to get up and running in minutes. For a visual overview of how the widget works internally, see the [Architecture](architecture.md) page.
