use crate::angle_controls::AngleControls;
use gtk4::Align;
use gtk4::Button;
use gtk4::Orientation;
use gtk4::prelude::*;
use smearor_commons_geometry::RotationRad;
use smearor_wrot_rotation::RotationWidget;

/// The quarter-turn angles the buttons snap to, in degrees.
const SNAP_ANGLES: [f64; 4] = [0.0, 90.0, 180.0, 270.0];

/// Row of quarter-turn snap buttons driving a `RotationWidget` with
/// animation.
pub struct SnapButtons {
    /// Horizontal button row to append to a layout.
    container: gtk4::Box,
    /// One button per entry of `SNAP_ANGLES`.
    buttons: [Button; 4],
}

impl SnapButtons {
    /// Builds the row; each button is labelled `"<prefix> <angle>°"`.
    pub fn new(prefix: &str) -> Self {
        let buttons = SNAP_ANGLES.map(|angle| Button::with_label(&format!("{prefix} {angle:.0}°")));
        let container = gtk4::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(8)
            .halign(Align::Center)
            .build();
        for button in &buttons {
            container.append(button);
        }
        Self { container, buttons }
    }

    /// The button row widget.
    pub fn widget(&self) -> &gtk4::Box {
        &self.container
    }

    /// Wires every button to animate `rotation_widget` to its quarter turn
    /// and to sync `angle_controls`.
    pub fn connect(&self, rotation_widget: &RotationWidget, angle_controls: &AngleControls) {
        for (button, angle) in self.buttons.iter().zip(SNAP_ANGLES) {
            let angle_controls = angle_controls.clone();
            button.connect_clicked(glib::clone!(
                #[weak]
                rotation_widget,
                move |_| {
                    rotation_widget.set_rotation_with_animation(RotationRad::from_degrees(angle));
                    angle_controls.set_angle(angle);
                }
            ));
        }
    }
}
