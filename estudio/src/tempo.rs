//! SPEC-0069 §2.5, §2.4 — playback timing and the frame it shows (only
//! served frames, R-0069 AC18), and the window the camera holds in while the
//! skin opens or closes (AC7, §2.10). Pure functions of the state and an instant.

use crate::camara;
use crate::estado::{Cambio, Capa, Estado};

/// The frames the Estudio asks for.
pub const CUADROS: u16 = 61;

/// One repetition, seconds: 1.2 s down, 1.2 s up.
pub const REPETICION_S: f64 = 2.4;

/// The skin's opening (and closing), seconds; the camera holds for part of
/// it ([`RETENCION_S`]).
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

/// The camera's azimuth at `t`: the held turns apply once the window passes.
#[must_use]
pub fn azimut_en(e: &Estado, t: f64) -> f64 {
    if retenida(e, t) {
        e.azimut
    } else {
        camara::envolver(e.azimut + e.giro_pendiente)
    }
}

/// How long the camera holds while the skin opens or closes, seconds: until
/// every part's facets are lifting (motoreel-humano §7). The facets start
/// over the first [`ESCALONADO`] of their opening, after the ink's first
/// [`motoreel_humano::TINTA_SE_VA`]: all have started at
/// `u = 0.14 + 0.4 · 0.86 = 0.484` of [`APERTURA_PIEL_S`], so the hold is
/// half of it.
pub const RETENCION_S: f64 = 0.25;

/// motoreel-humano's `pelado()` stagger (`capas.rs`, private there): the
/// share of the facets' opening over which they start, head to feet.
const ESCALONADO: f64 = 0.4;

// The hold covers every part's first facet: checked when the crate builds.
const _: () = assert!(
    RETENCION_S / APERTURA_PIEL_S
        >= motoreel_humano::TINTA_SE_VA + ESCALONADO * (1.0 - motoreel_humano::TINTA_SE_VA)
);

/// Whether the camera holds at `t` (§2.10): opening the skin, the window's
/// first [`RETENCION_S`]; closing it, its last, where the facets land. A
/// sweep never holds.
pub(crate) fn retenida(e: &Estado, t: f64) -> bool {
    let Some(Cambio { desde, en }) = e.cambio else {
        return false;
    };
    // Bounds as `en + window`, the instants a caller names.
    match (desde, e.capa) {
        (Capa::Piel, Capa::Musculo) => (en..en + RETENCION_S).contains(&t),
        (Capa::Musculo, Capa::Piel) => {
            (en + (APERTURA_PIEL_S - RETENCION_S)..en + APERTURA_PIEL_S).contains(&t)
        }
        _ => false,
    }
}
