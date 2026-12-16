//! SPEC-0069 §3 — `cuadro`: the frame for a state at an instant (R-0069 AC3):
//! the same primitives for the same inputs, no clock, no I/O. The figure,
//! then the board over it (69-f2a), then the open muscle card (69-f2b1) or
//! the «Cómo se calcula» sheet (69-f2b2); the controls join later.

use motoreel::Prim2;
use motoreel_humano::Capas;

use crate::estado::Estado;
use crate::{escena, grupos, hoja, tablero, tarjeta, tempo};

/// The frame for `estado` at `t`, in image units of [`crate::reparto::VISTA`]:
/// the figure, then the board (`tablero`) over it, then the open card
/// (`tarjeta`) or «Cómo se calcula» (`hoja`) over both. A body or pose the figure
/// refuses draws no figure, never the standard body in its place (AC12).
/// Until a later slice draws the refusal's text, the typed
/// [`crate::ajuste::ErrorFigura`] is dropped here on purpose.
#[must_use]
pub fn cuadro(estado: &Estado, t: f64) -> Vec<Prim2> {
    let mut prims = escena::figura(estado, t).unwrap_or_default();
    prims.extend(tablero::dibujar(&tablero::piezas(estado, t)));
    prims.extend(tablero::dibujar(&tarjeta::piezas(estado, t)));
    prims.extend(tablero::dibujar(&hoja::piezas(estado)));
    prims
}

/// The layers the frame for `estado` at `t` draws (`grupos::capas_de` of the
/// served frame `tempo::cuadro_en` gives); `None` when no frame is drawn (no
/// answer, a rejected one, or a muscle layer without a scale).
#[must_use]
pub fn capas_del_cuadro(estado: &Estado, t: f64) -> Option<Capas> {
    let respuesta = estado.lugar.vigente.as_deref()?;
    let cuadro = respuesta.rango.frames.get(tempo::cuadro_en(estado, t)?)?;
    grupos::capas_de(estado.capa, &estado.lugar.ejercicio, &cuadro.moments)
}
