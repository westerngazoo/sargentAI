//! SPEC-0069 §2.4 — `Accion`, `Efecto` and `aplicar`: the pure transition
//! (R-0069 AC2), with `Estado::nuevo`, the state's one way in. The state's
//! types (`estado.rs`) depend on nothing here. The instant comes in with the action, so a reel script
//! replays exactly; the crate asks for data through effects, never I/O.

use std::sync::Arc;

use motoreel_humano::Grupo;

use crate::colocacion::colocacion;
use crate::estado::{Cambio, Capa, Cuerpo, Estado, Ficha, Lugar, Modo, Motivo};
use crate::respuesta::Respuesta;
use crate::toque::{self, Blanco};
use crate::{camara, limites, tempo};

/// What the lifter, the host or a reel script does.
#[derive(Clone, Debug, PartialEq)]
pub enum Accion {
    /// Turns the camera by this many radians.
    Girar(f64),
    /// Returns to the exercise's initial view.
    VistaInicial,
    /// Changes the layer; a change closes the card.
    Capa(Capa),
    /// Opens a group's card, or closes it with `None` (SPEC-0069 §2.4). A
    /// card opens only in the app's `Musculo`; elsewhere this changes
    /// nothing.
    Elegir(Option<Grupo>),
    /// Opens or closes «Cómo se calcula» (SPEC-0069 §2.4): in any layer, in
    /// the app only; opening it closes the card.
    Hoja(bool),
    /// A tap at canvas px (`toque::blanco`, SPEC-0069 §2.4): it does what
    /// the thing it hits does. Refused when not finite.
    Tocar {
        /// From the canvas's left, px.
        x_px: f64,
        /// From the canvas's top, px.
        y_px: f64,
    },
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
    /// A tap that is not at a finite point.
    #[error("toque no finito: ({0}, {1})")]
    Toque(f64, f64),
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
        Accion::VistaInicial => vista_inicial(&mut nuevo, ahora)?,
        Accion::Capa(capa) => {
            if capa != nuevo.capa {
                nuevo.cambio = Some(Cambio {
                    desde: nuevo.capa,
                    en: ahora,
                });
                nuevo.capa = capa;
                nuevo.tarjeta = None;
                // A turn held by the change this one replaces shows now
                // unless the new change holds too.
                plegar_giro(&mut nuevo, ahora);
            }
        }
        Accion::Elegir(None) => nuevo.tarjeta = None,
        Accion::Elegir(Some(grupo)) => {
            if nuevo.capa == Capa::Musculo && nuevo.modo == Modo::App {
                nuevo.tarjeta = Some(grupo);
                nuevo.hoja = false;
                nuevo.tocado = true;
            }
        }
        Accion::Tocar { x_px, y_px } => {
            if !(x_px.is_finite() && y_px.is_finite()) {
                return Err(ErrorAccion::Toque(x_px, y_px));
            }
            // One level deep: `accion_de` never returns `Tocar`.
            if let Some(a) = accion_de(toque::blanco(estado, ahora, x_px, y_px)) {
                return aplicar(estado, a, ahora);
            }
        }
        Accion::Hoja(false) => nuevo.hoja = false,
        Accion::Hoja(true) => {
            if nuevo.modo == Modo::App {
                nuevo.hoja = true;
                nuevo.tarjeta = None;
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
                nuevo.lugar.colocada = Some(colocacion(&respuesta.rango));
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
        // Wrapped, so enormous finite turns never overflow to infinity.
        e.giro_pendiente = camara::envolver(e.giro_pendiente + delta);
    } else {
        e.azimut = camara::envolver(e.azimut + delta);
    }
    Ok(())
}

/// Returns to the initial view; while the camera holds, the jump waits as
/// the held turn (AC7).
fn vista_inicial(e: &mut Estado, ahora: f64) -> Result<(), ErrorAccion> {
    let vista = camara::vista_inicial(&e.lugar.ejercicio)
        .ok_or_else(|| ErrorAccion::EjercicioDesconocido(e.lugar.ejercicio.clone()))?;
    if tempo::retenida(e, ahora) {
        e.giro_pendiente = camara::envolver(vista - e.azimut);
    } else {
        e.azimut = vista;
        e.giro_pendiente = 0.0;
    }
    Ok(())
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
                colocada: None,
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
            tarjeta: None,
            hoja: false,
            tocado: false,
            ultima_ficha: 0,
        };
        let efecto = estado.pedir();
        Ok((estado, vec![efecto]))
    }

    /// Issues a new request for the place as it now stands: a fresh ficha,
    /// pending, and the previous failure cleared.
    fn pedir(&mut self) -> Efecto {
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
fn carga_valida(ejercicio: &str, kg: f64) -> Result<f64, ErrorAccion> {
    let maxima = limites::carga_maxima(ejercicio)
        .ok_or_else(|| ErrorAccion::EjercicioDesconocido(ejercicio.to_owned()))?;
    if (0.0..=maxima).contains(&kg) {
        Ok(kg)
    } else {
        Err(ErrorAccion::Carga(kg))
    }
}

/// The action a tap's hit has (§2.4); `None` where the tap is taken and
/// nothing changes. Never [`Accion::Tocar`], so a tap applies at most one
/// further action. Which actions change the state is theirs to rule (a card
/// opens only in the app's `Musculo`).
fn accion_de(b: Blanco) -> Option<Accion> {
    match b {
        Blanco::CerrarHoja => Some(Accion::Hoja(false)),
        Blanco::EnHoja | Blanco::EnTarjeta => None,
        Blanco::CerrarTarjeta | Blanco::Nada => Some(Accion::Elegir(None)),
        Blanco::Fila(g) | Blanco::Grupo(g) => Some(Accion::Elegir(Some(g))),
        Blanco::Leyenda => Some(Accion::Hoja(true)),
    }
}
