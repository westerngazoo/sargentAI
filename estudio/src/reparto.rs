//! SPEC-0069 §2.11 — the layout of `fbf/docs/estudio/README.md` in canvas px
//! (1080 × 1920, 1 pt = 2.769 px), and the canvas's image units. 69-d holds
//! the figure's region; the rest joins in 69-f1.

use motoreel::Pt2;

/// The canvas, px.
pub const LIENZO: (f64, f64) = (1080.0, 1920.0);
/// The scene's and the sinks' view window, image units (1080/600 × 1920/600).
pub const VISTA: (f64, f64) = (1.8, 3.2);
/// Px per image unit.
pub const ESCALA: f64 = 600.0;
/// The figure's region, px: x.
pub const FIGURA_X: (f64, f64) = (92.0, 988.0);
/// The figure's region, px: y (down).
pub const FIGURA_Y: (f64, f64) = (250.0, 940.0);

/// `p` (image units, centred, y up) in canvas px (y down).
#[must_use]
pub fn px(p: Pt2) -> (f64, f64) {
    (p.x * ESCALA + LIENZO.0 / 2.0, LIENZO.1 / 2.0 - p.y * ESCALA)
}

/// Canvas px `(x, y)` in image units: the inverse of [`px`].
pub(crate) fn unidades(x: f64, y: f64) -> Pt2 {
    Pt2 {
        x: (x - LIENZO.0 / 2.0) / ESCALA,
        y: (LIENZO.1 / 2.0 - y) / ESCALA,
    }
}
