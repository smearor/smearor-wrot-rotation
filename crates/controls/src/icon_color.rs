//! Shared look of the pick glyphs and the dial: the ink and paper
//! palette the glyph contents and the dial chrome draw in - the
//! swatch chrome's `SwatchColor` slots are commons-drawing's.

use smearor_commons_color::Color;
use smearor_commons_color::StaticPalette;
use smearor_commons_color::palette_definition;
use smearor_commons_color::static_palette;

palette_definition! {
    /// The pick glyph's named color slots - the swatch chrome's
    /// `SwatchColor` slots are commons-drawing's, these are the glyph
    /// content's own.
    pub enum IconColor {
        /// The dark ink every glyph and rim strokes in.
        Ink => "ink",
        /// The paper tone of the caption strips and mini cards the
        /// glyphs draw.
        Paper => "paper",
        /// The world frame's amber - the parent surface's marker.
        World => "world",
        /// The view frame's blue - the screen-pinned marker.
        View => "view"
    }
}

/// The sRGB values of the [`IconColor`] slots.
static ICON_PALETTE: StaticPalette<IconColor, f64> = static_palette! {
    IconColor::Ink => Color::<f64>::new(0.1, 0.1, 0.1),
    IconColor::Paper => Color::<f64>::new(0.93, 0.94, 0.9),
    IconColor::World => Color::<f64>::new(0.69, 0.45, 0.1),
    IconColor::View => Color::<f64>::new(0.29, 0.44, 0.71),
};

/// The color registered under `slot` in the icon palette - black on
/// a miss, unreachable while the definition stays complete.
pub fn icon_color(slot: IconColor) -> Color<f64> {
    ICON_PALETTE.get_or(&slot, Color::<f64>::BLACK)
}
