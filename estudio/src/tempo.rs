//! SPEC-0069 §2.5, §2.4 — playback timing and the frame it shows (only
//! served frames, R-0069 AC18), and the window the camera holds in while the
//! skin starts to open (AC7). Pure functions of the state and an instant.

use crate::camara;
use crate::estado::{Cambio, Capa, Estado};

/// The frames the Estudio asks for.
pub const CUADROS: u16 = 61;

/// One repetition, seconds: 1.2 s down, 1.2 s up.
pub const REPETICION_S: f64 = 2.4;

/// The skin's opening, seconds. The camera holds through all of it until
/// 69-g1 sets `Peel`'s stagger (motoreel-humano §7).
pub const APERTURA_PIEL_S: f64 = 0.5;

/// The depth `k` at `t`: the state's, or playback's (down while the phase
/// is in its first half, `k = 1` at the bottom, then up).
#[must_use]
pub fn profundidad_en(e: &Estado, t: f64) -> f64 {
    match e.reproduciendo {
        None => e.profundidad,
        Some(inicio) => {
            let fase = ((t - inicio) / REPETICION_S).rem_euclid(1.0);
            if fase < 0.5 {
                2.0 * fase
            } else {
                2.0 - 2.0 * fase
            }
        }
    }
}

/// The instant playback must start at so that it continues from depth `k`
/// on the way down.
pub(crate) fn inicio_desde(k: f64, ahora: f64) -> f64 {
    ahora - k / 2.0 * REPETICION_S
}

/// The served frame for depth `k` when `servidos` were served: one of the
/// [`CUADROS`] requested, held at the last one served (a stopped range);
/// `None` when none were (a rejected range, or no answer yet), and for a `k`
/// that is not finite.
#[must_use]
pub fn indice(k: f64, servidos: usize) -> Option<usize> {
    let ultimo = servidos.checked_sub(1)?;
    if !k.is_finite() {
        return None;
    }
    let pedido = (k.clamp(0.0, 1.0) * f64::from(CUADROS - 1)).round();
    // `pedido` is a whole number in [0, 60]: the cast is exact.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Some((pedido as usize).min(ultimo))
}

/// The served frame drawn at `t`, if any.
#[must_use]
pub fn cuadro_en(e: &Estado, t: f64) -> Option<usize> {
    let servidos = e.lugar.vigente.as_ref().map_or(0, |r| r.rango.frames.len());
    indice(profundidad_en(e, t), servidos)
}

/// Whether the camera holds at `t`: the skin is starting to open.
pub(crate) fn retenida(e: &Estado, t: f64) -> bool {
    matches!(e.cambio, Some(Cambio { desde: Capa::Piel, en }) if e.capa != Capa::Piel && t < en + APERTURA_PIEL_S)
}

/// The camera's azimuth at `t`: the held turns apply once the window passes.
#[must_use]
pub fn azimut_en(e: &Estado, t: f64) -> f64 {
    if retenida(e, t) {
        e.azimut
    } else {
        camara::envolver(e.azimut + e.giro_pendiente)
    }
}
