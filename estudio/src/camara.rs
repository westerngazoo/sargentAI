//! SPEC-0069 §2.10 — the orbit camera: each exercise's initial view, the wrap
//! that keeps the rotation free (R-0069 AC8), the pelvis order it decides
//! (AC9), and the motoreel camera about the figure.

use std::f64::consts::TAU;

use garust::{Motor3, Pga3};
use motoreel::Camera;

use crate::reparto;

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

/// The orbit's distance from its centre, m (fbf's studio, `tres_d/camara.rs`).
pub(crate) const DISTANCIA_M: f64 = 4.3;
/// The camera's elevation (R-0069 OQ-9).
pub(crate) const ELEVACION: f64 = 1.0;
/// The figure's scale at the orbit's centre, px per metre: a standing body up
/// to 2.27 m fits the figure's region (`reparto`).
pub(crate) const PX_POR_M: f64 = 300.0;

/// Whether the skin's pelvis is painted over the torso (R-0069 AC9): when the
/// camera is behind the figure's frontal plane, azimuth in (90°, 270°).
#[must_use]
pub fn pelvis_encima(azimut: f64) -> bool {
    let grados = envolver(azimut).to_degrees();
    grados > 90.0 && grados < 270.0
}

/// The orbit camera about `centro` (world, m) at `azimut` (rad, 0 the front),
/// [`DISTANCIA_M`] away and [`ELEVACION`]° up, its scale [`PX_POR_M`] at the
/// centre. Prior art: fbf's `Columna::camara_arco`.
#[must_use]
pub fn camara(centro: [f64; 3], azimut: f64) -> Camera {
    let giro = Motor3::rotor(azimut, Pga3::basis(0b0101));
    let inclina = Motor3::rotor(-ELEVACION.to_radians(), Pga3::basis(0b0110));
    let pose = Motor3::translator(centro[0], centro[1], centro[2])
        .compose(&giro)
        .compose(&inclina)
        .compose(&Motor3::translator(0.0, 0.0, DISTANCIA_M));
    Camera::pinhole(pose, PX_POR_M / reparto::ESCALA * DISTANCIA_M)
}
