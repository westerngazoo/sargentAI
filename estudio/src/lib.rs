//! SPEC-0069 — the Estudio: the 3D figure screen and its reels, drawn from
//! the exercise library's served range. Pure: no I/O, no physics (R-0069 AC26).

mod accion;
pub mod ajuste;
pub mod camara;
pub mod colocacion;
mod cuadro;
pub mod escala;
mod escena;
mod estado;
pub mod grupos;
pub mod hoja;
pub mod letras;
pub mod limites;
mod montaje;
pub mod pose;
pub mod primlist;
pub mod reparto;
mod respuesta;
pub mod tablero;
pub mod tarjeta;
pub mod tempo;
pub mod textos;
pub mod tokens;
pub mod toque;
pub mod transicion;

pub use accion::{aplicar, Accion, Efecto, ErrorAccion};
pub use cuadro::{capas_del_cuadro, cuadro};
pub use estado::{Cambio, Capa, Colocacion, Cuerpo, Estado, Ficha, Lugar, Modo, Motivo};
/// The figure's muscle groups, as `motoreel-humano` names them: the card's
/// key (`Estado::tarjeta`, `Accion::Elegir`).
pub use motoreel_humano::Grupo;

pub use respuesta::{
    Articulacion, Descripcion, ErrorRespuesta, Fin, Fotograma, Fuente, GrupoControl,
    GrupoResistente, Incognita, Medida, MedidaUsada, Momento, Parametro, Posicion, Punto, Raiz,
    Rango, Razon, RechazoSentadilla, Respuesta, Supuesto, Tipo, Valor, Xy,
};
