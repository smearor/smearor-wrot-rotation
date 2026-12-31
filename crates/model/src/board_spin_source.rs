//! [`BoardSpinSource`] - the rotation source a board-spin backend
//! binds `io.smearor.Rotation1` onto.

use smearor_commons_geometry::RotationRad;

/// A game board's view-spin source: the rotation the board layout
/// carries plus the power flag gating touch twist gestures.
///
/// Games implement it on the simulation type owning the laid-out
/// board - the spin is a pure layout offset every board coordinate
/// shares, so drawing and hit tests stay consistent. The engine
/// fires no change signal: the backend's `poll` diffs the values
/// once per tick.
pub trait BoardSpinSource {
    /// The view rotation the board currently carries.
    fn spin(&self) -> RotationRad;

    /// Pins the view rotation absolutely - the contract write path:
    /// an explicit write IS the pick, it is not power-gated.
    fn set_spin(&mut self, rotation: RotationRad);

    /// Whether the board answers touch twist gestures - the
    /// `GestureRotation` property's source.
    fn rotate_enabled(&self) -> bool;

    /// Writes the gesture power flag - a contract `Set` is a
    /// settings pick like a card toggle.
    fn set_rotate_enabled(&mut self, enabled: bool);
}
