//! SPEC-0069 — the Estudio: the 3D figure screen and its reels, drawn from
//! the exercise library's served range. Pure: no I/O, no physics (R-0069 AC26).

mod respuesta;

pub use respuesta::{
    Articulacion, Descripcion, ErrorRespuesta, Fin, Fotograma, Fuente, Grupo, GrupoControl,
    Incognita, Medida, MedidaUsada, Momento, Parametro, Posicion, Punto, Raiz, Rango, Razon,
    Rechazo, Respuesta, Supuesto, Tipo, Valor, Xy,
};
