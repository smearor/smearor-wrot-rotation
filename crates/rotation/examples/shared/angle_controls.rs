use gtk4::Label;
use gtk4::Orientation;
use gtk4::Scale;
use gtk4::prelude::*;
use smearor_wrot_rotation::RotationControlHandler;
use smearor_wrot_rotation::RotationWidget;
use smearor_wrot_rotation::SmearorRotation;

/// Angle readout and manual-rotation slider driving a `RotationWidget`.
#[derive(Clone)]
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

    /// Sets the slider and refreshes the readout; the slider's
    /// `value_changed` handler applies the rotation to the widget.
    pub fn set_angle(&self, degrees: f64) {
        self.manual_scale.set_value(degrees);
        self.angle_label.set_label(&format!("{}: {degrees:.2}°", self.readout_prefix));
    }

    /// Lets the slider apply arbitrary rotations to `rotation_widget` and
    /// keeps the readout in sync.
    pub fn connect(&self, rotation_widget: &RotationWidget) {
        let angle_label = self.angle_label.clone();
        let readout_prefix = self.readout_prefix.clone();
        self.manual_scale.connect_value_changed(glib::clone!(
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
    }
}
