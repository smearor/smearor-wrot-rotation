use crate::icon_color::IconColor;
use crate::icon_color::icon_color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::DrawBackend;
use smearor_commons_drawing::DrawPrimitiveOps;
use smearor_commons_drawing::FillRect;
use smearor_commons_drawing::Glyph;
use smearor_commons_drawing::GlyphCanvas;
use smearor_commons_drawing::GlyphLayer;
use smearor_commons_geometry::QuarterTurn;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;
use smearor_commons_layout::TableSide;

/// The side-toggle glyph: the caption band the desk face carries
/// on `TableSide` - the same spot the background metadata strip or
/// plaque card sits on the real board.
pub struct TableSideGlyph(pub TableSide);

impl TableSideGlyph {
    /// The desk side a [`QuarterTurn`](QuarterTurn)
    /// pick faces - rotating the board clockwise by `Deg90` lands the
    /// caption band on `Left`, so the seat order is
    /// `Bottom, Left, Top, Right` for `Deg0..=Deg270`.
    pub fn for_turn(turn: QuarterTurn) -> Self {
        use QuarterTurn;
        Self(match turn {
            QuarterTurn::Deg0 => TableSide::Bottom,
            QuarterTurn::Deg90 => TableSide::Left,
            QuarterTurn::Deg180 => TableSide::Top,
            QuarterTurn::Deg270 => TableSide::Right,
        })
    }
}

impl Glyph<CairoTarget> for TableSideGlyph {
    const LAYER: GlyphLayer = GlyphLayer::UnderRim;

    /// A paper band hugging `side`, a short text stroke marking it as
    /// the caption's seat - drawn under the swatch's rim so the band
    /// reads as part of the desk.
    fn draw(&self, canvas: &mut GlyphCanvas<'_, CairoTarget>) -> Result<(), <CairoTarget as DrawBackend>::Error> {
        let swatch = canvas.swatch();
        let (band, along_x) = match self.0 {
            TableSide::Bottom => (Rect::new(Vec2::new(swatch.min.x, swatch.max().y - 8.0), Vec2::new(swatch.size.x, 8.0)), true),
            TableSide::Top => (Rect::new(swatch.min, Vec2::new(swatch.size.x, 8.0)), true),
            TableSide::Left => (Rect::new(swatch.min, Vec2::new(8.0, swatch.size.y)), false),
            TableSide::Right => (Rect::new(Vec2::new(swatch.max().x - 8.0, swatch.min.y), Vec2::new(8.0, swatch.size.y)), false),
        };
        canvas.fill_rect(FillRect::new(band, icon_color(IconColor::Paper), 1.0))?;
        // The caption's text stroke, running along the band.
        let center = band.center();
        let half = Vec2::new(if along_x { 7.0 } else { 0.0 }, if along_x { 0.0 } else { 7.0 });
        canvas.stroke_bar(center - half, center + half, icon_color(IconColor::Ink))?;
        Ok(())
    }
}
