//! SPEC-0069 §2.4 — `Estado`: everything the screen depends on besides the
//! served answer (R-0069 AC1), for one figure (VS joins in 69-i).

use std::sync::Arc;

use crate::accion::{Efecto, ErrorAccion};
use crate::respuesta::Respuesta;
use crate::{camara, limites, tempo};

/// A request's number. The crate issues them; an answer carrying any other
/// than the place's `pedido` is stale and dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ficha(pub u64);

/// The body the figure and its numbers are computed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cuerpo {
    /// The standard body.
    Estandar,
    /// The lifter's measurements, filled in by the host (R-0067 AC1–AC2).
    Mio,
}

/// The figure's layer (R-0069 AC7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capa {
    /// The skin whole.
    Piel,
    /// The skin peeled, the muscles lit by moment.
    Musculo,
    /// The x-ray sweep, the bones.
    RayosX,
}

/// The last layer change, for its animation and the held camera (AC7).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cambio {
    /// The layer it left.
    pub desde: Capa,
    /// When it started, seconds.
    pub en: f64,
}

/// What the frame is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modo {
    /// The app's screen.
    App,
    /// A reel's frame (SPEC-0069 §2.11).
    Reel,
}

/// Why a request failed; shown as AC12 shows a refused length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Motivo {
    /// The host could not reach the server.
    SinConexion,
    /// The server refused a field (its `400` names it).
    Campo(String),
    /// The answer could not be read (`ErrorRespuesta`).
    Ilegible,
}

/// The exercise on screen, its load, and its answers.
#[derive(Clone, Debug, PartialEq)]
pub struct Lugar {
    /// The library id.
    pub ejercicio: String,
    /// The load, kg, within [`limites::carga_maxima`].
    pub carga_kg: f64,
    /// The last answer drawn; kept while a new one is pending.
    pub vigente: Option<Arc<Respuesta>>,
    /// The request in flight, if any.
    pub pedido: Option<Ficha>,
    /// The last request's failure, if it failed.
    pub fallo: Option<Motivo>,
}

/// The whole state of R-0069 AC1. Built only by [`Estado::nuevo`] and
/// changed only by [`crate::aplicar`].
#[derive(Clone, Debug, PartialEq)]
pub struct Estado {
    /// The figure's exercise and answers.
    pub lugar: Lugar,
    /// The body.
    pub cuerpo: Cuerpo,
    /// The depth `k` ∈ [0, 1], while not playing (§2.5).
    pub profundidad: f64,
    /// The instant playback started, while playing.
    pub reproduciendo: Option<f64>,
    /// The layer.
    pub capa: Capa,
    /// The last layer change.
    pub cambio: Option<Cambio>,
    /// The camera's azimuth, radians, in `[0, 2π)`.
    pub azimut: f64,
    /// Turns held while the skin starts to open (AC7).
    pub giro_pendiente: f64,
    /// App or reel.
    pub modo: Modo,
    /// The measured lift time, seconds (R-0069 OQ-7).
    pub tiempo_subida: Option<f64>,
    ultima_ficha: u64,
}

impl Estado {
    /// Opens on `ejercicio` with `carga_kg` on the standard body, at its
    /// initial view, and asks for its range.
    ///
    /// # Errors
    ///
    /// [`ErrorAccion::EjercicioDesconocido`] for an exercise the Estudio does
    /// not draw; [`ErrorAccion::Carga`] for a load outside its limit.
    pub fn nuevo(
        ejercicio: &str,
        carga_kg: f64,
        modo: Modo,
    ) -> Result<(Self, Vec<Efecto>), ErrorAccion> {
        let desconocido = || ErrorAccion::EjercicioDesconocido(ejercicio.to_owned());
        let azimut = camara::vista_inicial(ejercicio).ok_or_else(desconocido)?;
        let carga_kg = carga_valida(ejercicio, carga_kg)?;
        let mut estado = Self {
            lugar: Lugar {
                ejercicio: ejercicio.to_owned(),
                carga_kg,
                vigente: None,
                pedido: None,
                fallo: None,
            },
            cuerpo: Cuerpo::Estandar,
            profundidad: 0.0,
            reproduciendo: None,
            capa: Capa::Piel,
            cambio: None,
            azimut,
            giro_pendiente: 0.0,
            modo,
            tiempo_subida: None,
            ultima_ficha: 0,
        };
        let efecto = estado.pedir();
        Ok((estado, vec![efecto]))
    }

    /// Issues a new request for the place as it now stands: a fresh ficha,
    /// pending, and the previous failure cleared.
    pub(crate) fn pedir(&mut self) -> Efecto {
        self.ultima_ficha += 1;
        let ficha = Ficha(self.ultima_ficha);
        self.lugar.pedido = Some(ficha);
        self.lugar.fallo = None;
        Efecto::PedirRango {
            ficha,
            ejercicio: self.lugar.ejercicio.clone(),
            cuerpo: self.cuerpo,
            carga_kg: self.lugar.carga_kg,
            cuadros: tempo::CUADROS,
        }
    }
}

/// `kg` if it is a load the screen offers for `ejercicio`.
pub(crate) fn carga_valida(ejercicio: &str, kg: f64) -> Result<f64, ErrorAccion> {
    let maxima = limites::carga_maxima(ejercicio)
        .ok_or_else(|| ErrorAccion::EjercicioDesconocido(ejercicio.to_owned()))?;
    if (0.0..=maxima).contains(&kg) {
        Ok(kg)
    } else {
        Err(ErrorAccion::Carga(kg))
    }
}
