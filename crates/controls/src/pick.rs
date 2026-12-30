//! `TurnPick` - the exclusive toggle group for a turn family's
//! positions, bound live to a `RotationBackend`.

use crate::glyph::OrientationGlyph;
use crate::glyph::TableSideGlyph;
use gtk4::Box as GtkBox;
use gtk4::Orientation;
use gtk4::ToggleButton;
use gtk4::Widget;
use gtk4::prelude::*;
use smearor_commons_drawing::gtk::GlyphExt;
use smearor_commons_geometry::QuarterTurn;
use smearor_commons_geometry::Turn;
use smearor_rotation_model::RotationMode;
use smearor_wrot_rotation::RotationBackend;
use std::cell::Cell;
use std::marker::PhantomData;
use std::rc::Rc;

/// An exclusive toggle group offering the positions of a turn
/// family: every `T::ALL` position gets one glyph button, the
/// backend's `RotationMode`/`AllowedRotations` report decides which
/// buttons are sensitive and `T::snap_zone` marks the active pick.
///
/// The widget binds [`RotationBackend`] directly, so contract
/// writes, gestures and other controls all reflect into the same
/// buttons through `watch`. `steps` enables only the reported
/// vocabulary positions, `free` enables every position (a pick jumps
/// to that angle), `none` disables the group.
pub struct TurnPick<T: Turn> {
    /// The linked toggle row to pack into layouts.
    pub widget: GtkBox,
    /// The turn each button picks, in `T::ALL` order.
    turns: Vec<T>,
    /// The toggle buttons in `turns` order.
    buttons: Rc<Vec<ToggleButton>>,
    /// The backend the pick reads and writes.
    backend: Rc<dyn RotationBackend>,
    /// Reentrancy guard: resync sets `active` without re-writing.
    syncing: Rc<Cell<bool>>,
    /// Keeps the backend watch alive; dropping disconnects it.
    _watch: Option<Box<dyn FnOnce()>>,
    /// The family marker - the group's positions.
    _marker: PhantomData<T>,
}

impl<T: Turn> TurnPick<T> {
    /// A pick group bound to `backend`; `glyph` paints each position's
    /// button content (`GlyphExt::icon` for the swatch-chrome look).
    pub fn new(backend: Rc<dyn RotationBackend>, glyph: impl Fn(T) -> Widget) -> Self {
        let widget = GtkBox::new(Orientation::Horizontal, 0);
        widget.add_css_class("linked");
        let turns = T::ALL.to_vec();
        let mut anchor: Option<ToggleButton> = None;
        let syncing = Rc::new(Cell::new(false));
        let buttons: Vec<ToggleButton> = turns
            .iter()
            .map(|turn| {
                let button = ToggleButton::new();
                button.set_child(Some(&glyph(*turn)));
                button.set_hexpand(true);
                match &anchor {
                    Some(anchor) => button.set_group(Some(anchor)),
                    None => anchor = Some(button.clone()),
                }
                button.connect_toggled({
                    let backend = backend.clone();
                    let syncing = syncing.clone();
                    let turn = *turn;
                    move |button| {
                        if button.is_active() && !syncing.get() {
                            backend.set_rotation(turn.to_rotation_rad());
                        }
                    }
                });
                widget.append(&button);
                button
            })
            .collect();
        let buttons = Rc::new(buttons);
        let mut pick = Self {
            widget,
            turns,
            buttons: buttons.clone(),
            backend,
            syncing,
            _watch: None,
            _marker: PhantomData,
        };
        pick._watch = pick.backend.watch({
            let buttons = buttons.clone();
            let syncing = pick.syncing.clone();
            let backend = pick.backend.clone();
            let turns = pick.turns.clone();
            Box::new(move |_name| resync(&backend, &turns, buttons.as_slice(), &syncing))
        });
        pick.resync();
        pick
    }

    /// Re-reads the backend and refreshes active/sensitive state -
    /// the hook for consumers whose backend reports changes only via
    /// `poll` (call after polling).
    pub fn resync(&self) {
        resync(&self.backend, &self.turns, self.buttons.as_slice(), &self.syncing);
    }
}

/// Marks the button whose turn's snap zone contains the backend's
/// rotation and enables exactly the positions the reported
/// vocabulary allows.
fn resync<T: Turn>(backend: &Rc<dyn RotationBackend>, turns: &[T], buttons: &[ToggleButton], syncing: &Rc<Cell<bool>>) {
    let rotation = backend.rotation();
    let mode = backend.rotation_mode();
    let allowed = backend.allowed_rotations();
    let active = T::snap_zone(rotation);
    syncing.set(true);
    for (turn, button) in turns.iter().zip(buttons) {
        button.set_active(*turn == active);
        button.set_sensitive(match mode {
            RotationMode::None => false,
            RotationMode::Steps => allowed.contains(turn.to_rotation_rad()),
            RotationMode::Free => true,
        });
    }
    syncing.set(false);
}

impl TurnPick<QuarterTurn> {
    /// The quarter-turn pick rendered as desk-side glyphs - the band
    /// sits on the side each turn brings to the viewer (the
    /// "Ausrichtung" look).
    pub fn side_glyphs(backend: Rc<dyn RotationBackend>, edge: i32) -> Self {
        Self::new(backend, move |turn| TableSideGlyph::for_turn(turn).icon(edge))
    }

    /// The orientation pick rendered as landscape/portrait frame
    /// glyphs - `Deg0`/`Deg180` landscape, `Deg90`/`Deg270` portrait.
    pub fn orientation_glyphs(backend: Rc<dyn RotationBackend>, edge: i32) -> Self {
        Self::new(backend, move |turn| OrientationGlyph::for_turn(turn).icon(edge))
    }
}
