use gtk4::Align;
use gtk4::DropDown;
use gtk4::Grid;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Scale;
use gtk4::Switch;
use gtk4::prelude::*;
use smearor_commons_geometry::ScaleFactor;
use smearor_wrot_rotation::AnimationKind;
use smearor_wrot_rotation::FillStrategy;
use smearor_wrot_rotation::RotationWidget;

/// Grid of property controls (switches, sliders, dropdowns) driving a
/// `RotationWidget`'s animation, fill and measure behaviour.
pub struct ControlsPanel {
    /// The grid widget to append to a layout.
    grid: Grid,
    /// Toggle for animated transitions.
    animations_switch: Switch,
    /// Animation duration in milliseconds.
    speed_scale: Scale,
    /// Spring overshoot amount.
    overshoot_scale: Scale,
    /// Toggle for drag-to-rotate gestures.
    gesture_switch: Switch,
    /// Toggle for natural (unstretched) child sizing.
    natural_child_switch: Switch,
    /// Toggle stretching the child to fill the rotated viewport.
    fill_switch: Switch,
    /// Fallback strategy where exact fill is infeasible.
    fill_strategy_dropdown: DropDown,
    /// Toggle letting the viewport follow the rotation.
    measure_rotated_switch: Switch,
    /// Three-phase rotation-zoom vs plain rotation.
    animation_kind_dropdown: DropDown,
    /// Scale at the dip of the three-phase zoom.
    zoom_scale: Scale,
}

impl ControlsPanel {
    /// Builds the control grid with all controls at their demo defaults.
    pub fn new() -> Self {
        let grid = Grid::builder().row_spacing(8).column_spacing(12).margin_bottom(12).build();

        let animations_switch = Switch::builder().active(true).halign(Align::Start).build();
        let speed_scale = Scale::with_range(Orientation::Horizontal, 100.0, 3000.0, 50.0);
        speed_scale.set_value(500.0);
        speed_scale.set_hexpand(true);
        let overshoot_scale = Scale::with_range(Orientation::Horizontal, 0.1, 5.0, 0.1);
        overshoot_scale.set_value(1.7);
        overshoot_scale.set_hexpand(true);
        let gesture_switch = Switch::builder().active(true).halign(Align::Start).build();
        let natural_child_switch = Switch::builder().active(false).halign(Align::Start).build();
        let fill_switch = Switch::builder().active(false).halign(Align::Start).build();
        let fill_strategy_dropdown = DropDown::from_strings(&["Fit", "Cover", "Clamp"]);
        let measure_rotated_switch = Switch::builder().active(true).halign(Align::Start).build();
        let animation_kind_dropdown = DropDown::from_strings(&["Rotation + Zoom", "Rotation only"]);
        let zoom_scale = Scale::with_range(Orientation::Horizontal, 0.5, 1.0, 0.05);
        zoom_scale.set_value(0.8);
        zoom_scale.set_hexpand(true);

        let panel = Self {
            grid,
            animations_switch,
            speed_scale,
            overshoot_scale,
            gesture_switch,
            natural_child_switch,
            fill_switch,
            fill_strategy_dropdown,
            measure_rotated_switch,
            animation_kind_dropdown,
            zoom_scale,
        };
        panel.attach_row(0, "Enable Animations:", &panel.animations_switch);
        panel.attach_row(1, "Animation Speed (ms):", &panel.speed_scale);
        panel.attach_row(2, "Overshoot Amount:", &panel.overshoot_scale);
        panel.attach_row(3, "Enable Gesture Rotation:", &panel.gesture_switch);
        panel.attach_row(4, "Natural Child Size:", &panel.natural_child_switch);
        panel.attach_row(5, "Fill:", &panel.fill_switch);
        panel.attach_row(6, "Fill Strategy:", &panel.fill_strategy_dropdown);
        panel.attach_row(7, "Measure Rotated Bounds:", &panel.measure_rotated_switch);
        panel.attach_row(8, "Animation Type:", &panel.animation_kind_dropdown);
        panel.attach_row(9, "Zoom Depth:", &panel.zoom_scale);
        panel
    }

    /// The grid widget to append to a layout.
    pub fn widget(&self) -> &Grid {
        &self.grid
    }

    /// Wires every control to `rotation_widget`.
    pub fn connect(&self, rotation_widget: &RotationWidget) {
        self.animations_switch.connect_active_notify(glib::clone!(
            #[weak]
            rotation_widget,
            move |switch| {
                rotation_widget.set_animations_enabled(switch.is_active());
            }
        ));

        self.speed_scale.connect_value_changed(glib::clone!(
            #[weak]
            rotation_widget,
            move |scale| {
                rotation_widget.set_animation_speed(scale.value() as u64);
            }
        ));

        self.overshoot_scale.connect_value_changed(glib::clone!(
            #[weak]
            rotation_widget,
            move |scale| {
                rotation_widget.set_animation_overshoot(scale.value());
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

        self.fill_switch.connect_active_notify(glib::clone!(
            #[weak]
            rotation_widget,
            move |switch| {
                let enabled = switch.is_active();
                rotation_widget.set_fill_enabled(enabled);
                // `fill` stretches the child across the widget's own
                // allocation, but `Center` alignment keeps that allocation
                // at the measured (natural-bounds) size inside its slot.
                // The switch therefore also toggles the widget to fill its
                // slot - the surface-filling scenario `fill` is meant for.
                let align = if enabled { Align::Fill } else { Align::Center };
                rotation_widget.set_halign(align);
                rotation_widget.set_valign(align);
            }
        ));

        self.fill_strategy_dropdown.connect_selected_notify(glib::clone!(
            #[weak]
            rotation_widget,
            move |dropdown| {
                let strategy = match dropdown.selected() {
                    1 => FillStrategy::Cover,
                    2 => FillStrategy::Clamp,
                    _ => FillStrategy::Fit,
                };
                rotation_widget.set_fill_strategy(strategy);
            }
        ));

        self.measure_rotated_switch.connect_active_notify(glib::clone!(
            #[weak]
            rotation_widget,
            move |switch| {
                rotation_widget.set_measure_rotated_bounds_enabled(switch.is_active());
            }
        ));

        self.animation_kind_dropdown.connect_selected_notify(glib::clone!(
            #[weak]
            rotation_widget,
            move |dropdown| {
                let kind = match dropdown.selected() {
                    1 => AnimationKind::Rotation,
                    _ => AnimationKind::RotationZoom,
                };
                rotation_widget.set_animation_kind(kind);
            }
        ));

        self.zoom_scale.connect_value_changed(glib::clone!(
            #[weak]
            rotation_widget,
            move |scale| {
                rotation_widget.set_animation_zoom(ScaleFactor::new(scale.value()));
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
