//! The figure alone in a frame. Since 69-f2a `cuadro` draws the figure and
//! then the board, `tablero::dibujar(&tablero::piezas(estado, t))`, over it
//! (SPEC-0069 §6 69-f2a), so the figure is what precedes the board's
//! primitives. For the 69-d and 69-e tests that check the figure only.

use estudio::tablero::{dibujar, piezas};
use estudio::{cuadro, Estado};
use motoreel::Prim2;

/// The primitives `cuadro` draws for `estado` at `t` before the board's.
pub(crate) fn figura(estado: &Estado, t: f64) -> Vec<Prim2> {
    let mut prims = cuadro(estado, t);
    let tablero = dibujar(&piezas(estado, t));
    assert!(
        prims.ends_with(&tablero),
        "the frame ends with the board's primitives"
    );
    prims.truncate(prims.len() - tablero.len());
    prims
}
