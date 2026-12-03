//! SPEC-0069 §2.4 — `Accion`, `Efecto` and `aplicar`: the pure transition
//! (R-0069 AC2). The instant comes in with the action, so a reel script
//! replays exactly; the crate asks for data through effects, never I/O.

use std::sync::Arc;

use crate::estado::{carga_valida, Cambio, Capa, Cuerpo, Estado, Ficha, Motivo};
use crate::respuesta::Respuesta;
use crate::{camara, tempo};

/// What the lifter, the host or a reel script does.
#[derive(Clone, Debug, PartialEq)]
pub enum Accion {
    /// Turns the camera by this many radians.
    Girar(f64),
    /// Returns to the exercise's initial view.
    VistaInicial,
    /// Changes the layer.
    Capa(Capa),
    /// Plays the repetition from the current depth.
    Reproducir,
    /// Stops at the depth reached.
    Pausar,
    /// Sets the depth `k` ∈ [0, 1] and stops playback.
    Profundidad(f64),
    /// The measured lift time, seconds.
    MedirTiempo(f64),
    /// Changes the body.
    Cuerpo(Cuerpo),
    /// Changes the load, kg.
    Carga(f64),
    /// The host's answer to a request.
    Datos {
        /// The request answered.
        ficha: Ficha,
        /// The served answer, shared with the state that draws it.
        respuesta: Arc<Respuesta>,
    },
    /// The host's failure to answer a request.
    DatosFallidos {
        /// The request that failed.
        ficha: Ficha,
        /// Why.
        motivo: Motivo,
    },
}

/// What the crate asks its host for.
#[derive(Clone, Debug, PartialEq)]
pub enum Efecto {
    /// The range for this exercise, body and load; answered with
    /// [`Accion::Datos`] or [`Accion::DatosFallidos`] carrying `ficha`.
    PedirRango {
        /// The request's number.
        ficha: Ficha,
        /// The library id.
        ejercicio: String,
        /// The body.
        cuerpo: Cuerpo,
        /// The load, kg.
        carga_kg: f64,
        /// The frame count, [`tempo::CUADROS`].
        cuadros: u16,
    },
}

/// A value outside its domain, named; nothing is clamped (AC2).
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum ErrorAccion {
    /// A depth outside [0, 1].
    #[error("profundidad fuera de [0, 1]: {0}")]
    Profundidad(f64),
    /// A time that is not finite and positive.
    #[error("tiempo no positivo o no finito: {0}")]
    Tiempo(f64),
    /// A load outside what the screen offers.
    #[error("carga fuera de límite: {0}")]
    Carga(f64),
    /// A turn that is not finite.
    #[error("giro no finito: {0}")]
    Giro(f64),
    /// An instant that is not finite.
    #[error("instante no finito: {0}")]
    Instante(f64),
    /// An exercise the Estudio does not draw.
    #[error("ejercicio desconocido: {0}")]
    EjercicioDesconocido(String),
}

/// Applies `accion` at `ahora` (seconds) to `estado`.
///
/// Returns the new state and what it asks the host for.
///
/// # Errors
///
/// [`ErrorAccion`] naming the value when it is outside its domain; the state
/// is then unchanged.
pub fn aplicar(
    estado: &Estado,
    accion: Accion,
    ahora: f64,
) -> Result<(Estado, Vec<Efecto>), ErrorAccion> {
    if !ahora.is_finite() {
        return Err(ErrorAccion::Instante(ahora));
    }
    let mut nuevo = estado.clone();
    plegar_giro(&mut nuevo, ahora);
    let mut efectos = Vec::new();
    match accion {
        Accion::Girar(delta) => girar(&mut nuevo, delta, ahora)?,
        Accion::VistaInicial => vista_inicial(&mut nuevo)?,
        Accion::Capa(capa) => {
            if capa != nuevo.capa {
                nuevo.cambio = Some(Cambio {
                    desde: nuevo.capa,
                    en: ahora,
                });
                nuevo.capa = capa;
            }
        }
        Accion::Reproducir => {
            if nuevo.reproduciendo.is_none() {
                nuevo.reproduciendo = Some(tempo::inicio_desde(nuevo.profundidad, ahora));
            }
        }
        Accion::Pausar => {
            if nuevo.reproduciendo.is_some() {
                nuevo.profundidad = tempo::profundidad_en(&nuevo, ahora);
                nuevo.reproduciendo = None;
            }
        }
        Accion::Profundidad(k) => {
            if !(0.0..=1.0).contains(&k) {
                return Err(ErrorAccion::Profundidad(k));
            }
            nuevo.profundidad = k;
            nuevo.reproduciendo = None;
        }
        Accion::MedirTiempo(t) => {
            if !(t.is_finite() && t > 0.0) {
                return Err(ErrorAccion::Tiempo(t));
            }
            nuevo.tiempo_subida = Some(t);
        }
        Accion::Cuerpo(cuerpo) => {
            if cuerpo != nuevo.cuerpo {
                nuevo.cuerpo = cuerpo;
                efectos.push(nuevo.pedir());
            }
        }
        Accion::Carga(kg) => {
            let kg = carga_valida(&nuevo.lugar.ejercicio, kg)?;
            // Exact: a repeated value from the same control is a no-op.
            #[allow(clippy::float_cmp)]
            if kg != nuevo.lugar.carga_kg {
                nuevo.lugar.carga_kg = kg;
                efectos.push(nuevo.pedir());
            }
        }
        Accion::Datos { ficha, respuesta } => {
            if nuevo.lugar.pedido == Some(ficha) {
                nuevo.lugar.vigente = Some(respuesta);
                nuevo.lugar.pedido = None;
                nuevo.lugar.fallo = None;
            }
        }
        Accion::DatosFallidos { ficha, motivo } => {
            if nuevo.lugar.pedido == Some(ficha) {
                nuevo.lugar.pedido = None;
                nuevo.lugar.fallo = Some(motivo);
            }
        }
    }
    Ok((nuevo, efectos))
}

/// Folds the held turns into the azimuth once the camera no longer holds.
fn plegar_giro(e: &mut Estado, ahora: f64) {
    if e.giro_pendiente != 0.0 && !tempo::retenida(e, ahora) {
        e.azimut = camara::envolver(e.azimut + e.giro_pendiente);
        e.giro_pendiente = 0.0;
    }
}

fn girar(e: &mut Estado, delta: f64, ahora: f64) -> Result<(), ErrorAccion> {
    if !delta.is_finite() {
        return Err(ErrorAccion::Giro(delta));
    }
    if tempo::retenida(e, ahora) {
        e.giro_pendiente += delta;
    } else {
        e.azimut = camara::envolver(e.azimut + delta);
    }
    Ok(())
}

fn vista_inicial(e: &mut Estado) -> Result<(), ErrorAccion> {
    e.azimut = camara::vista_inicial(&e.lugar.ejercicio)
        .ok_or_else(|| ErrorAccion::EjercicioDesconocido(e.lugar.ejercicio.clone()))?;
    e.giro_pendiente = 0.0;
    Ok(())
}
