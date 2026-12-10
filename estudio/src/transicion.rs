//! SPEC-0069 §2.10 — the layer change at an instant (R-0069 AC7): what the
//! figure draws while the skin opens or closes and while the x-ray sweeps,
//! and its end state past the window. Pure: a function of the state and `t`.

use motoreel_humano::Capas;

use crate::estado::{Cambio, Capa, Estado};
use crate::{grupos, reparto, tempo};

/// The x-ray sweep's window, seconds (AC7).
pub const BARRIDO_S: f64 = 0.6;

/// What the figure draws at an instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dibujo {
    /// One look: `capa` picks the finish and whether the ink hulls are
    /// drawn; `capas` what is drawn.
    Uno {
        /// The look's layer.
        capa: Capa,
        /// The figure's layers, the skin's opening included.
        capas: Capas,
    },
    /// The x-ray sweep: a vertical line at `x_px` (canvas px), one look on
    /// each side of it.
    Barrido {
        /// The line, canvas px.
        x_px: f64,
        /// Left of the line: the new layer.
        izquierda: (Capa, Capas),
        /// Right of the line: the old layer.
        derecha: (Capa, Capas),
    },
}

/// What the figure of `e` draws at `t`: the last layer change while its
/// window runs (§2.10), the layer's end state otherwise. `None` where
/// [`grupos::capas_de`] draws nothing: no answer, a rejected range, or a
/// muscle layer without a scale.
#[must_use]
pub fn dibujo(e: &Estado, t: f64) -> Option<Dibujo> {
    let respuesta = e.lugar.vigente.as_deref()?;
    let momentos = &respuesta.rango.frames.get(tempo::cuadro_en(e, t)?)?.moments;
    let capas = |c: Capa| grupos::capas_de(c, &e.lugar.ejercicio, momentos);
    let fin = || {
        Some(Dibujo::Uno {
            capa: e.capa,
            capas: capas(e.capa)?,
        })
    };
    let Some(Cambio { desde, en }) = e.cambio else {
        return fin();
    };
    match (desde, e.capa) {
        (Capa::Piel, Capa::Musculo) => match progreso(t, en, tempo::APERTURA_PIEL_S) {
            Some(s) => Some(Dibujo::Uno {
                capa: Capa::Musculo,
                capas: Capas {
                    piel: Some(s),
                    ..capas(Capa::Musculo)?
                },
            }),
            None => fin(),
        },
        (Capa::Musculo, Capa::Piel) => match progreso(t, en, tempo::APERTURA_PIEL_S) {
            Some(s) => Some(Dibujo::Uno {
                capa: Capa::Piel,
                capas: Capas {
                    piel: Some(1.0 - s),
                    ..capas(Capa::Musculo)?
                },
            }),
            None => fin(),
        },
        // Every other change goes to or from the x-ray: the sweep alone.
        _ => match progreso(t, en, BARRIDO_S) {
            Some(s) => {
                let (x0, x1) = reparto::FIGURA_X;
                Some(Dibujo::Barrido {
                    x_px: x0 + (x1 - x0) * suave(s),
                    izquierda: (e.capa, capas(e.capa)?),
                    derecha: (desde, capas(desde)?),
                })
            }
            None => fin(),
        },
    }
}

/// `t`'s progress in `[0, 1]` through the window of `ventana` s from `en`;
/// `None` at its end and outside it.
fn progreso(t: f64, en: f64, ventana: f64) -> Option<f64> {
    // Against the window's end as `en + ventana`, as `tempo::retenida`:
    // `t − en` can round below `ventana` at that very instant.
    (en..en + ventana)
        .contains(&t)
        .then(|| ((t - en) / ventana).min(1.0))
}

/// `3s² − 2s³`: eased in and out, `½` at `½`.
fn suave(s: f64) -> f64 {
    s * s * (3.0 - 2.0 * s)
}
