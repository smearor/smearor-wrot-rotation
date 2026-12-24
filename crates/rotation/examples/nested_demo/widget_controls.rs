use gtk4::Align;
use gtk4::Grid;
use gtk4::Label;
use gtk4::Switch;
use gtk4::prelude::*;
use smearor_wrot_rotation::RotationWidget;

/// Grid of toggle controls for a `RotationWidget`: animations, gesture
/// rotation, natural child size and rotated-bounds measuring.
pub struct WidgetControls {
    /// The grid widget to append to a layout.
    grid: Grid,
    /// Toggle for animated transitions.
    animations_switch: Switch,
    /// Toggle for drag-to-rotate gestures.
    gesture_switch: Switch,
    /// Toggle for natural (unstretched) child sizing.
    natural_child_switch: Switch,
    /// Toggle letting the viewport follow the rotation.
    measure_rotated_switch: Switch,
}

impl WidgetControls {
    /// Builds the grid; control labels are prefixed `"<prefix> <name>:"`.
    pub fn new(prefix: &str) -> Self {
        let grid = Grid::builder().row_spacing(8).column_spacing(12).margin_bottom(8).build();
        let controls = Self {
            grid,
            animations_switch: Switch::builder().active(true).halign(Align::Start).build(),
            gesture_switch: Switch::builder().active(true).halign(Align::Start).build(),
            natural_child_switch: Switch::builder().active(false).halign(Align::Start).build(),
            measure_rotated_switch: Switch::builder().active(true).halign(Align::Start).build(),
        };
        controls.attach_row(0, &format!("{prefix} Animations:"), &controls.animations_switch);
        controls.attach_row(1, &format!("{prefix} Gesture Rotation:"), &controls.gesture_switch);
        controls.attach_row(2, &format!("{prefix} Natural Child Size:"), &controls.natural_child_switch);
        controls.attach_row(3, &format!("{prefix} Measure Rotated Bounds:"), &controls.measure_rotated_switch);
        controls
    }

    /// Pre-sets the gesture-rotation toggle (default enabled).
    pub fn with_gesture_rotation_enabled(self, enabled: bool) -> Self {
        self.gesture_switch.set_active(enabled);
        self
    }

    /// The grid widget to append to a layout.
    pub fn widget(&self) -> &Grid {
        &self.grid
    }

    /// Wires every toggle to `rotation_widget`.
    pub fn connect(&self, rotation_widget: &RotationWidget) {
        self.animations_switch.connect_active_notify(glib::clone!(
            #[weak]
            rotation_widget,
            move |switch| {
                rotation_widget.set_animations_enabled(switch.is_active());
            }
        ));

        self.gesture_switch.connect_active_notify(glib::clone!(
            #[weak]
            rotation_widget,
            move |switch| {
                rotation_widget.set_gesture_rotation_enabled(switch.is_active());
            }
        ));

        self.natural_child_switch.connect_active_notify(glib::clone!(
            #[weak]
            rotation_widget,
            move |switch| {
                rotation_widget.set_natural_child_size_enabled(switch.is_active());
            }
        ));

        self.measure_rotated_switch.connect_active_notify(glib::clone!(
            #[weak]
            rotation_widget,
            move |switch| {
                rotation_widget.set_measure_rotated_bounds_enabled(switch.is_active());
            }
        ));
    }

    /// Attaches a labelled row (`label` in column 0, `control` in column 1).
    fn attach_row(&self, row: i32, label: &str, control: &impl IsA<gtk4::Widget>) {
        let label_widget = Label::new(Some(label));
        label_widget.set_halign(Align::Start);
        self.grid.attach(&label_widget, 0, row, 1, 1);
        self.grid.attach(control, 1, row, 1, 1);
    }
}
