//! Pixel fit (feature `pixel-fit`): small text on Windows as sharp as on macOS.
//!
//! NSH draws grayscale text on Windows by the outlines of its glyphs. On a
//! monitor at 100% or 125% the tops of small letters then end between two rows
//! of pixels, and lines of text look soft. Core Text moves them onto a row for
//! the same fonts at the same sizes; this is its rule, measured on macOS 27:
//!
//! - Up to 18 pixels to an em the round lowercase letters end on a whole
//!   pixel, more often the one above than the one below.
//! - Capitals follow, stretched as much, unless that moves them far from
//!   where they were.
//! - Horizontal strokes keep their thickness, what is between them takes up
//!   the difference, and nothing below the baseline moves.
//! - Fonts for Chinese, Japanese or Korean, and fonts without Latin letters,
//!   are left alone, and so is larger text.
//!
//! It moves heights only. Widths and line breaks do not change.

use nsh_core::{FaceHeights, GlyphFit, geometry::ScaledPixels, prelude::*};

/// The largest text that is fitted, in pixels to an em.
const LARGEST: f32 = 18.0;

/// How far short of a pixel above a letter may end and still go up to it.
fn reach(size: f32) -> f32 {
    if size < 11.0 { 0.625 } else { 0.78 }
}

/// Fits the small text of the app `registry` is for.
pub(crate) fn register(registry: &mut Registry) {
    registry.fit_glyphs_with(fit);
}

/// The fit of a face's glyphs at `size`; `None` leaves them as they are.
pub fn fit(face: &FaceHeights<'_>, size: ScaledPixels) -> Option<GlyphFit> {
    let size = size.0;
    let east_asian = ['中', 'あ', '가'].into_iter().any(|c| face.of(c).is_some());
    if size > LARGEST || east_asian {
        return None;
    }
    let (bottom, top) = face.of('-')?;
    let stroke = (top - bottom) * size;
    let lower = face.of('o')?.1 * size;
    let capital = face.of('H')?.1 * size;
    if stroke <= 0.0 || lower <= stroke * 3.0 || capital <= lower + stroke {
        return None;
    }

    let fitted_lower = (lower + reach(size)).floor().max(1.0);
    let aligned = (capital * fitted_lower / lower + 0.44).floor();
    let fitted_capital = if (-0.1..=0.75).contains(&(aligned - capital)) {
        aligned
    } else {
        capital
    };
    let stops = [
        (0.0, 0.0),
        (stroke, stroke),
        (lower - stroke, fitted_lower - stroke),
        (lower, fitted_lower),
        (capital - stroke, fitted_capital - stroke),
        (capital, fitted_capital),
    ];
    GlyphFit::new(
        stops
            .map(|(from, to)| (ScaledPixels(from), ScaledPixels(to)))
            .to_vec(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sans-serif with a 0.52 em x-height, `o` a little over it.
    fn latin(c: char) -> Option<(f32, f32)> {
        match c {
            'o' => Some((-0.01, 0.53)),
            'H' => Some((0.0, 0.71)),
            '-' => Some((0.22, 0.29)),
            _ => None,
        }
    }

    fn fitted(size: f32, height: f32) -> Option<f32> {
        let fit = fit(&FaceHeights::new(&latin), ScaledPixels(size))?;
        Some(fit.apply(ScaledPixels(height * size)).0)
    }

    #[test]
    fn small_letters_end_on_whole_pixels() {
        for size in 10..=18 {
            let size = size as f32;
            let top = fitted(size, 0.53).unwrap();
            assert!((top - top.round()).abs() < 1e-4, "{size}: {top}");
            assert!((top - 0.53 * size).abs() < 0.8, "{size}: {top}");
        }
        assert_eq!(fitted(13.0, 0.53), Some(7.0));
        assert_eq!(fitted(13.0, -0.2), Some(-0.2 * 13.0));
    }

    #[test]
    fn large_text_and_east_asian_fonts_keep_their_shapes() {
        assert_eq!(fitted(18.5, 0.53), None);
        let han = |c| {
            if c == '中' {
                Some((-0.08, 0.84))
            } else {
                latin(c)
            }
        };
        assert_eq!(fit(&FaceHeights::new(&han), ScaledPixels(13.0)), None);
        assert_eq!(fit(&FaceHeights::new(&|_| None), ScaledPixels(13.0)), None);
    }
}
