use gtk4::Align;
use gtk4::Button;
use gtk4::Entry;
use gtk4::Frame;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::prelude::*;

/// Interactive card placed inside a `RotationWidget` to exercise the input
/// transform: a heading, a clickable button, a status line and a text entry.
/// Builder-style; [`RotatedContent::build`] materializes the framed card.
pub struct RotatedContent {
    /// Frame title shown above the card.
    frame_label: String,
    /// Centered heading text.
    heading: String,
    /// Placeholder of the text entry.
    entry_placeholder: String,
    /// Status text shown after the button is clicked.
    clicked_status: String,
    /// Square request size of the frame.
    size: i32,
}

impl RotatedContent {
    /// Starts a card with `frame_label` as frame title and `heading` as
    /// centered text; the remaining texts take generic defaults.
    pub fn new(frame_label: &str, heading: &str) -> Self {
        Self {
            frame_label: frame_label.to_owned(),
            heading: heading.to_owned(),
            entry_placeholder: "Type rotated text...".to_owned(),
            clicked_status: "Status: Clicked! Input transform works!".to_owned(),
            size: 240,
        }
    }

    /// Overrides the text entry's placeholder.
    pub fn with_entry_placeholder(mut self, placeholder: &str) -> Self {
        self.entry_placeholder = placeholder.to_owned();
        self
    }

    /// Overrides the status text shown when the button is clicked.
    pub fn with_clicked_status(mut self, status: &str) -> Self {
        self.clicked_status = status.to_owned();
        self
    }

    /// Overrides the frame's square request size (default 240).
    pub fn with_size(mut self, size: i32) -> Self {
        self.size = size;
        self
    }

    /// Materializes the card into a `Frame` ready to be set as the
    /// `RotationWidget` child.
    pub fn build(self) -> Frame {
        let frame = Frame::builder()
            .label(&self.frame_label)
            .width_request(self.size)
            .height_request(self.size)
            .build();

        let content_box = gtk4::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(12)
            .margin_top(16)
            .margin_bottom(16)
            .margin_start(16)
            .margin_end(16)
            .halign(Align::Center)
            .valign(Align::Center)
            .build();

        let heading_label = Label::new(Some(&self.heading));
        let click_button = Button::with_label("Click Me!");
        let status_label = Label::new(Some("Status: Ready"));
        let clicked_status = self.clicked_status;
        click_button.connect_clicked(glib::clone!(
            #[weak]
            status_label,
            move |_| {
                status_label.set_label(&clicked_status);
            }
        ));
        let text_entry = Entry::builder().placeholder_text(&self.entry_placeholder).build();

        content_box.append(&heading_label);
        content_box.append(&click_button);
        content_box.append(&status_label);
        content_box.append(&text_entry);
        frame.set_child(Some(&content_box));
        frame
    }
}
