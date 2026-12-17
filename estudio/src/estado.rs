//! SPEC-0069 §2.4 — `Estado`: everything the screen depends on besides the
//! served answer (R-0069 AC1), for one figure (VS joins in 69-i).

use std::sync::Arc;

use motoreel_humano::Grupo;

use crate::ajuste::ErrorFigura;
use crate::respuesta::Respuesta;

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

/// The figure's place on the canvas for a body (SPEC-0069 §2.10, 69-f3),
/// computed by [`crate::colocacion::colocacion`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colocacion {
    /// The scale at the orbit's centre, px per metre.
    pub px_por_m: f64,
    /// The floor's height on the canvas, px (y down).
    pub piso_px: f64,
}

/// The exercise on screen, its load, and its answers.
#[derive(Clone, Debug, PartialEq)]
pub struct Lugar {
    /// The library id.
    pub ejercicio: String,
    /// The load, kg, within [`crate::limites::carga_maxima`].
    pub carga_kg: f64,
    /// The last answer drawn; kept while a new one is pending.
    pub vigente: Option<Arc<Respuesta>>,
    /// `vigente`'s place, computed once when it was accepted (it reads the
    /// body alone, so every frame shares it), or why its figure cannot be
    /// placed (AC12).
    pub colocada: Option<Result<Colocacion, ErrorFigura>>,
    /// The request in flight, if any.
    pub pedido: Option<Ficha>,
    /// The last request's failure, if it failed.
    pub fallo: Option<Motivo>,
}

/// The whole state of R-0069 AC1. Built only by [`Estado::nuevo`]; hosts
/// change it through [`crate::aplicar`], which keeps its fields in their
/// domains (the fields are readable, not a second way in).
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
    /// The camera's azimuth, radians, in `[0, 2π)`, without the held turns:
    /// the drawn one is [`crate::tempo::azimut_en`].
    pub azimut: f64,
    /// Turns held while the skin starts to open (AC7), in `[0, 2π)`.
    pub giro_pendiente: f64,
    /// App or reel.
    pub modo: Modo,
    /// The measured lift time, seconds (R-0069 OQ-7).
    pub tiempo_subida: Option<f64>,
    /// The group whose card is open (SPEC-0069 §2.4, §2.11b). [`crate::aplicar`]
    /// keeps it `None` outside the app's `Musculo`; `tarjeta::piezas` checks
    /// again, since the field is readable.
    pub tarjeta: Option<Grupo>,
    /// «Cómo se calcula» is open (§2.4, §2.11c). [`crate::aplicar`] keeps it
    /// `false` in a reel and never open with a card.
    pub hoja: bool,
    /// A card has opened (§2.4): the muscle layer's pill says «el color no es
    /// activación» from then on (§2.11a).
    pub tocado: bool,
    pub(crate) ultima_ficha: u64,
}
