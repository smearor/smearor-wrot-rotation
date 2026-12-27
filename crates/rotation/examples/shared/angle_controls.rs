use glib::signal_handler_block;
use glib::signal_handler_unblock;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Scale;
use gtk4::prelude::*;
use smearor_commons_contract::PspecExt;
use smearor_wrot_rotation::RotationControlHandler;
use smearor_wrot_rotation::RotationWidget;
use smearor_wrot_rotation::SmearorRotation;
use smearor_wrot_rotation::property_name;

/// Angle readout and manual-rotation slider driving a `RotationWidget`.
/// `connect` wires both directions: the slider applies arbitrary rotations,
/// and `notify::rotation` on the widget's layout syncs slider + readout back
/// when the rotation is driven externally (snap buttons, gestures, D-Bus) -
/// including the intermediate values during animations.
pub struct AngleControls {
    /// Prefix of the readout text, e.g. "Outer Angle" becomes "Outer Angle: 90.00°".
    readout_prefix: String,
    /// Readout label showing the current angle.
    angle_label: Label,
    /// Heading label above the slider.
    heading_label: Label,
    /// Slider for arbitrary rotation in degrees (0-360).
    manual_scale: Scale,
}

impl AngleControls {
    /// Builds the readout label, heading and slider; `readout_prefix` becomes
    /// the readout's `<readout_prefix>: <angle>°` text, `heading` the label
    /// shown above the slider.
    pub fn new(readout_prefix: &str, heading: &str) -> Self {
        Self {
            readout_prefix: readout_prefix.to_owned(),
            angle_label: Label::new(Some(&format!("{readout_prefix}: 0.00°"))),
            heading_label: Label::new(Some(heading)),
            manual_scale: Scale::with_range(Orientation::Horizontal, 0.0, 360.0, 1.0),
        }
    }

    /// Appends readout, heading and slider to `container`, in that order.
    pub fn append_to(&self, container: &gtk4::Box) {
        container.append(&self.angle_label);
        container.append(&self.heading_label);
        container.append(&self.manual_scale);
    }

    /// The manual-rotation slider, e.g. to tweak its size request.
    pub fn scale(&self) -> &Scale {
        &self.manual_scale
    }

    /// Lets the slider apply arbitrary rotations to `rotation_widget` and
    /// syncs slider + readout back from the widget's `rotation` property.
    /// The sync blocks the slider's `value_changed` handler so observed
    /// values are not fed back into the widget - feeding them back would
    /// fight the running animation on every frame.
    pub fn connect(&self, rotation_widget: &RotationWidget) {
        let angle_label = self.angle_label.clone();
        let readout_prefix = self.readout_prefix.clone();
        let scale_handler = self.manual_scale.connect_value_changed(glib::clone!(
            #[weak]
            rotation_widget,
            #[weak]
            angle_label,
            move |scale| {
                let angle = scale.value();
                rotation_widget.set_rotation(SmearorRotation::free(angle as f32));
                angle_label.set_label(&format!("{readout_prefix}: {angle:.2}°"));
            }
        ));

        let Some(layout) = rotation_widget.layout_manager() else {
            return;
        };
        let scale = self.manual_scale.clone();
        let angle_label = self.angle_label.downgrade();
        let rotation_widget = rotation_widget.downgrade();
        let readout_prefix = self.readout_prefix.clone();
        layout.connect_notify_pspec(property_name::ROTATION, move |_, _| {
            let (Some(rotation_widget), Some(angle_label)) = (rotation_widget.upgrade(), angle_label.upgrade()) else {
                return;
            };
            let degrees: f64 = rotation_widget.rotation().degrees().into();
            signal_handler_block(&scale, &scale_handler);
            scale.set_value(degrees);
            signal_handler_unblock(&scale, &scale_handler);
            angle_label.set_label(&format!("{readout_prefix}: {degrees:.2}°"));
        });
    }
}
