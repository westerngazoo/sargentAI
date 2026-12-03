//! SPEC-0069 §3 — `cuadro`: the frame for a state at an instant (R-0069 AC3):
//! the same primitives for the same inputs, no clock, no I/O. 69-d draws the
//! figure; the board, the controls and the sheet join in 69-f.

use motoreel::Prim2;

use crate::escena;
use crate::estado::Estado;

/// The frame for `estado` at `t`, in image units of [`crate::reparto::VISTA`].
/// A body or pose the figure refuses draws no figure, never the standard body
/// in its place (AC12). Until 69-f draws the refusal's text, the typed
/// [`crate::ajuste::ErrorFigura`] is dropped here on purpose.
#[must_use]
pub fn cuadro(estado: &Estado, t: f64) -> Vec<Prim2> {
    escena::figura(estado, t).unwrap_or_default()
}
