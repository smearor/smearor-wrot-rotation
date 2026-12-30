//! `CounterRotation` - how a control compensates the rotation its
//! parent applies to it.

/// The frame a control's chrome and needle render in when the
/// control itself sits inside a rotated subtree (a
/// `RotationWidget`-wrapped view).
///
/// A control embedded in the rotated surface inherits the parent's
/// rotation: rim, markers and needle would all turn with it - the
/// double-rotation problem. `counter_rotation` rotates the painted
/// content back around the control's center by the applied rotation;
/// which parts get compensated is the variant's semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CounterRotation {
    /// No compensation - the control rotates with its parent, like
    /// any other widget in the subtree.
    #[default]
    None,
    /// Chrome and needle both counter-rotate: the control stays
    /// upright for the viewer and the needle shows the backend's
    /// angle against the viewer's up - stable and correct while the
    /// parent turns.
    View,
    /// The chrome (rim, markers, labels) counter-rotates like
    /// `View`, but the needle stays anchored to the parent's frame:
    /// it visibly co-rotates with the rotated surface, like an arrow
    /// painted onto it.
    World,
}
