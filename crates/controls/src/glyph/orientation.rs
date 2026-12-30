use crate::icon_color::IconColor;
use crate::icon_color::icon_color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::DrawBackend;
use smearor_commons_drawing::DrawPrimitiveOps;
use smearor_commons_drawing::FillRect;
use smearor_commons_drawing::Glyph;
use smearor_commons_drawing::GlyphCanvas;
use smearor_commons_drawing::GlyphLayer;
use smearor_commons_drawing::StrokeRect;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Turn;
use smearor_commons_geometry::Vec2;

/// Whether the orientation pick's glyph draws landscape or portrait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OrientationGlyph {
    /// A wide frame - content facing the landscape seat.
    #[default]
    Landscape,
    /// A tall frame - content facing the portrait seat.
    Portrait,
}

impl OrientationGlyph {
    /// The glyph for a turn position - odd positions (`Deg90`,
    /// `Deg270`, ...) read as portrait, even ones as landscape.
    pub fn for_turn(turn: impl Turn) -> Self {
        if turn.index() % 2 == 1 { Self::Portrait } else { Self::Landscape }
    }
}

impl Glyph<CairoTarget> for OrientationGlyph {
    const LAYER: GlyphLayer = GlyphLayer::UnderRim;

    /// A paper card with the orientation's aspect - a wide or tall
    /// rim around a centered ink stroke reading as the content's
    /// writing direction.
    fn draw(&self, canvas: &mut GlyphCanvas<'_, CairoTarget>) -> Result<(), <CairoTarget as DrawBackend>::Error> {
        let swatch = canvas.swatch();
        let (width, height) = match self {
            Self::Landscape => (swatch.size.x - 8.0, swatch.size.y - 18.0),
            Self::Portrait => (swatch.size.x - 18.0, swatch.size.y - 8.0),
        };
        let origin = swatch.center() - Vec2::new(width / 2.0, height / 2.0);
        canvas.fill_rect(FillRect::new(Rect::new(origin, Vec2::new(width, height)), icon_color(IconColor::Paper), 1.0))?;
        canvas.stroke_rect(StrokeRect::new(Rect::new(origin, Vec2::new(width, height)), icon_color(IconColor::Ink), 1.5, 1.0))?;
        // The content's reading direction - a short ink stroke.
        let center = swatch.center();
        let half = Vec2::new(if self == &Self::Landscape { 6.0 } else { 0.0 }, if self == &Self::Landscape { 0.0 } else { 6.0 });
        canvas.stroke_bar(center - half, center + half, icon_color(IconColor::Ink))?;
        Ok(())
    }
}
