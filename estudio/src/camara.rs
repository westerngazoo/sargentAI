//! SPEC-0069 §2.10 — the orbit camera's azimuth: each exercise's initial view
//! and the wrap that keeps the rotation free (R-0069 AC8). The motoreel
//! camera itself joins in 69-g1.

use std::f64::consts::TAU;

/// The azimuth `ejercicio` opens on, radians (0 the front); `None` for an
/// exercise the Estudio does not draw yet. The squat: 125°, toward the back.
#[must_use]
pub fn vista_inicial(ejercicio: &str) -> Option<f64> {
    match ejercicio {
        "back_squat" => Some(125f64.to_radians()),
        _ => None,
    }
}

/// `azimut` wrapped into `[0, 2π)`: full turns and negative turns wrap, so
/// the rotation has no end stop. A non-finite azimuth has no angle and gives
/// 0; [`crate::aplicar`] never lets one in.
#[must_use]
pub fn envolver(azimut: f64) -> f64 {
    let r = azimut.rem_euclid(TAU);
    // A tiny negative angle rounds up to exactly 2π, which is 0.
    if r < TAU {
        r
    } else {
        0.0
    }
}
