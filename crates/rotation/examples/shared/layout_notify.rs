use glib::ParamSpec;
use gtk4::prelude::*;
use smearor_commons_contract::PspecExt;
use smearor_commons_contract::PspecName;
use smearor_wrot_rotation::RotationWidget;

/// Connects `callback` to `notify::<pspec>` on the widget's layout
/// manager - the object carrying the layout-level properties (`fill`,
/// `fill-strategy`, `natural-child-size`, `measure-rotated-bounds`). The
/// callback still receives the widget so property reads stay uniform;
/// the widget is held weakly so the widget -> layout -> handler chain
/// does not create a reference cycle.
pub fn connect_layout_notify(widget: &RotationWidget, pspec: PspecName<'static>, callback: impl Fn(&RotationWidget, &ParamSpec) + 'static) {
    let Some(layout) = widget.layout_manager() else {
        return;
    };
    let widget_weak = widget.downgrade();
    layout.connect_notify_pspec(pspec, move |_, pspec| {
        if let Some(widget) = widget_weak.upgrade() {
            callback(&widget, pspec);
        }
    });
}
