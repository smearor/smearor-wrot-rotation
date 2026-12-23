use crate::popover::SmearorPopover;
use glib::Properties;
use glib::SignalHandlerId;
use glib::WeakRef;
use glib::derived_properties;
use glib::object_subclass;
use glib::subclass::Signal;
use glib::subclass::prelude::*;
use gtk4::Allocation;
use gtk4::EventController;
use gtk4::Orientation;
use gtk4::PositionType;
use gtk4::Widget;
use gtk4::graphene::Point;
use gtk4::graphene::Rect;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::cell::Cell;
use std::cell::RefCell;
use std::marker::PhantomData;
use std::sync::LazyLock;

/// Dismissal hooks attached to the popover's root while it is open.
#[derive(Debug)]
pub struct Dismissal {
    /// Root widget the dismissal controllers were added to.
    pub root: WeakRef<Widget>,
    /// Capture-phase controllers catching outside presses and Escape.
    pub controllers: Vec<EventController>,
    /// Anchor widget watched for `unmap`.
    pub anchor: WeakRef<Widget>,
    /// Signal handler of the anchor `unmap` watch.
    pub unmap_handler: Option<SignalHandlerId>,
}

/// Implementation details of [`SmearorPopover`].
///
/// The popover itself spans the whole [`crate::layer::SmearorPopoverLayer`];
/// [`WidgetImpl::size_allocate`] positions the content child next to the
/// anchor and [`WidgetImpl::contains`] limits hit-testing to the child's
/// rect so the rest of the popover's surface is click-through.
#[derive(Debug, Properties)]
#[properties(wrapper_type = SmearorPopover)]
pub struct SmearorPopoverImpl {
    /// Anchor widget the popover is positioned relative to.
    pub relative_to: RefCell<Option<WeakRef<Widget>>>,
    /// Content widget inside the popover (backing field for the `child`
    /// property).
    child: RefCell<Option<Widget>>,
    /// The widget actually parented to the popover and positioned by
    /// `size_allocate`: under the `adwaita` feature a `contents`-named box
    /// wrapping the child, otherwise the child itself.
    frame: RefCell<Option<Widget>>,
    /// Registered `child` property so `Gtk.Builder`/`Blueprint` content
    /// assignment (`child: ...`) works like on `Gtk.Popover`.
    #[property(get = Self::get_child_widget, set = Self::set_child_widget, name = "child", nullable)]
    pub child_property: PhantomData<Option<Widget>>,
    /// Rectangle in anchor coordinates the popover points at; `None` points at the whole anchor.
    pub pointing_to: RefCell<Option<Rect>>,
    /// Side of the anchor the popover is placed on.
    #[property(get, set, builder(PositionType::Bottom))]
    pub position: Cell<PositionType>,
    /// Whether outside clicks close the popover.
    #[property(get, set)]
    pub autohide: Cell<bool>,
    /// Kept for API parity with `Gtk.Popover`; no arrow is rendered.
    #[property(get, set, name = "has-arrow")]
    pub has_arrow: Cell<bool>,
    /// Dismissal hooks installed on the root while the popover is open.
    pub dismissal: RefCell<Option<Dismissal>>,
}

impl SmearorPopoverImpl {
    fn get_child_widget(&self) -> Option<Widget> {
        self.child.borrow().clone()
    }

    fn set_child_widget(&self, child: Option<&Widget>) {
        if let Some(old) = self.frame.borrow_mut().take() {
            old.unparent();
        }
        self.child.borrow_mut().take();
        if let Some(child) = child {
            let frame = self.frame_for(child);
            WidgetExt::set_parent(&frame, self.obj().upcast_ref::<Widget>());
            self.child.replace(Some(child.clone()));
            self.frame.replace(Some(frame));
        }
    }

    /// The positioned element for `child`: under `adwaita` a `contents`
    /// CSS node (carrying the popover chrome - background, radius, shadow,
    /// padding), otherwise the child itself.
    #[cfg(feature = "adwaita")]
    fn frame_for(&self, child: &Widget) -> Widget {
        let frame = crate::contents::SmearorPopoverContents::new();
        WidgetExt::set_parent(child, &frame);
        frame.upcast()
    }

    /// The positioned element for `child`.
    #[cfg(not(feature = "adwaita"))]
    fn frame_for(&self, child: &Widget) -> Widget {
        child.clone()
    }

    /// Content widget inside the popover.
    pub fn child(&self) -> Option<Widget> {
        self.child.borrow().clone()
    }
}

impl Default for SmearorPopoverImpl {
    fn default() -> Self {
        Self {
            relative_to: RefCell::new(None),
            child: RefCell::new(None),
            frame: RefCell::new(None),
            pointing_to: RefCell::new(None),
            child_property: PhantomData,
            position: Cell::new(PositionType::Bottom),
            autohide: Cell::new(true),
            has_arrow: Cell::new(true),
            dismissal: RefCell::new(None),
        }
    }
}

#[object_subclass]
impl ObjectSubclass for SmearorPopoverImpl {
    const NAME: &'static str = "SmearorPopover";
    type Type = SmearorPopover;
    type ParentType = Widget;

    /// Adwaita styles `popover` elements and gives their `contents` node
    /// the chrome (background, border-radius, shadow).
    #[cfg(feature = "adwaita")]
    fn class_init(klass: &mut Self::Class) {
        klass.set_css_name("popover");
    }
}

#[derived_properties]
impl ObjectImpl for SmearorPopoverImpl {
    fn signals() -> &'static [Signal] {
        static SIGNALS: LazyLock<Vec<Signal>> = LazyLock::new(|| vec![Signal::builder("closed").build()]);
        SIGNALS.as_ref()
    }

    fn constructed(&self) {
        self.parent_constructed();
        #[cfg(feature = "adwaita")]
        self.obj().add_css_class("background");
        self.obj().set_visible(false);
    }

    fn dispose(&self) {
        if let Some(frame) = self.frame.borrow_mut().take() {
            frame.unparent();
        }
        self.child.borrow_mut().take();
        self.obj().unparent();
    }
}

impl WidgetImpl for SmearorPopoverImpl {
    /// `gtk_widget_do_pick` consults `contains` only as a leaf check: a
    /// full-size container without an override claims every point, which
    /// would make the popover swallow all input on the layer. Delegating
    /// to the child keeps only the child's rect pickable.
    fn contains(&self, x: f64, y: f64) -> bool {
        let popover = self.obj();
        let frame_borrow = self.frame.borrow();
        let Some(frame) = frame_borrow.as_ref() else {
            return false;
        };
        popover
            .compute_point(frame, &Point::new(x as f32, y as f32))
            .map(|point| frame.contains(f64::from(point.x()), f64::from(point.y())))
            .unwrap_or_default()
    }

    /// Positions the content child next to the anchor: the anchor's
    /// pointing rectangle is transformed into popover coordinates (which
    /// equal layer coordinates, as the popover is a full-size bin child),
    /// the `position` edge is applied and the result clamped into the
    /// allocation. Re-anchoring on layer resizes falls out of
    /// `size_allocate` for free.
    fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
        self.parent_size_allocate(width, height, baseline);

        let popover = self.obj();
        let child_borrow = self.frame.borrow();
        let Some(child) = child_borrow.as_ref() else {
            return;
        };
        let Some(anchor) = self.relative_to.borrow().as_ref().and_then(|anchor| anchor.upgrade()) else {
            child.size_allocate(&Allocation::new(0, 0, width, height), baseline);
            return;
        };

        let rect = self
            .pointing_to
            .borrow()
            .unwrap_or_else(|| Rect::new(0.0, 0.0, anchor.width() as f32, anchor.height() as f32));
        let bounds = anchor.compute_transform(&*popover).map(|matrix| matrix.transform_bounds(&rect)).unwrap_or(rect);

        let (_minimum_width, child_width, _, _) = child.measure(Orientation::Horizontal, -1);
        let (_minimum_height, child_height, _, _) = child.measure(Orientation::Vertical, child_width);
        let anchor_x = f64::from(bounds.x());
        let anchor_y = f64::from(bounds.y());
        let anchor_width = f64::from(bounds.width());
        let anchor_height = f64::from(bounds.height());
        let child_width = f64::from(child_width);
        let child_height = f64::from(child_height);

        const GAP: f64 = 6.0;
        const EDGE: f64 = 6.0;
        let (x, y) = match self.position.get() {
            PositionType::Top => (anchor_x + anchor_width / 2.0 - child_width / 2.0, anchor_y - child_height - GAP),
            PositionType::Bottom => (anchor_x + anchor_width / 2.0 - child_width / 2.0, anchor_y + anchor_height + GAP),
            PositionType::Left => (anchor_x - child_width - GAP, anchor_y + anchor_height / 2.0 - child_height / 2.0),
            PositionType::Right => (anchor_x + anchor_width + GAP, anchor_y + anchor_height / 2.0 - child_height / 2.0),
            _ => (anchor_x, anchor_y + anchor_height + GAP),
        };
        let x = x.clamp(EDGE, (f64::from(width) - child_width - EDGE).max(EDGE));
        let y = y.clamp(EDGE, (f64::from(height) - child_height - EDGE).max(EDGE));
        child.size_allocate(&Allocation::new(x as i32, y as i32, child_width as i32, child_height as i32), baseline);
    }
}
