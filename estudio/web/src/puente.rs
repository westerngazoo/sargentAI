//! SPEC-0069 §2.13a — the bridge: actions read from JSON, effects written to
//! JSON, and [`Sesion`], the state the wasm exports delegate to. Pure: it
//! tests without a browser.

use std::sync::Arc;

use estudio::primlist::{self, ErrorPrimlist};
use estudio::{
    aplicar, cuadro, tempo, Accion, Capa, Cuerpo, Efecto, ErrorAccion, ErrorRespuesta, Estado,
    Ficha, Grupo, Modo, Motivo, Respuesta,
};
use serde::Deserialize;
use serde_json::{json, Value};

/// Why the bridge refused a call. The state it was called on is unchanged.
#[derive(Debug, thiserror::Error)]
pub enum ErrorPuente {
    /// The action is not JSON, or not one §2.13a names.
    #[error("acción ilegible: {0}")]
    Json(#[from] serde_json::Error),
    /// A mode other than `"App"` or `"Reel"`.
    #[error("modo desconocido: {0}")]
    Modo(String),
    /// A `Datos` action whose served answer does not parse.
    #[error(transparent)]
    Respuesta(#[from] ErrorRespuesta),
    /// The action read but `aplicar` refused it.
    #[error(transparent)]
    Accion(#[from] ErrorAccion),
    /// The frame could not be encoded.
    #[error(transparent)]
    Primlist(#[from] ErrorPrimlist),
}

/// The action `json` names, read but not judged: a depth of 1.5 reads, and
/// [`aplicar`] refuses it.
///
/// # Errors
/// [`ErrorPuente::Json`] for text that is not JSON, an unknown action, a
/// wrong type or a missing field; [`ErrorPuente::Respuesta`] for a `Datos`
/// whose `descripcion` or `rango` does not parse as the library's.
pub fn accion(json: &str) -> Result<Accion, ErrorPuente> {
    let leida: AccionJson = serde_json::from_str(json)?;
    Ok(match leida {
        AccionJson::Girar(r) => Accion::Girar(r),
        AccionJson::VistaInicial => Accion::VistaInicial,
        AccionJson::Capa(c) => Accion::Capa(c.into()),
        AccionJson::Elegir(g) => Accion::Elegir(g.map(Into::into)),
        AccionJson::Hoja(abierta) => Accion::Hoja(abierta),
        AccionJson::Tocar { x_px, y_px } => Accion::Tocar { x_px, y_px },
        AccionJson::Reproducir => Accion::Reproducir,
        AccionJson::Pausar => Accion::Pausar,
        AccionJson::Profundidad(k) => Accion::Profundidad(k),
        AccionJson::MedirTiempo(s) => Accion::MedirTiempo(s),
        AccionJson::Cuerpo(c) => Accion::Cuerpo(c.into()),
        AccionJson::Carga(kg) => Accion::Carga(kg),
        AccionJson::Datos {
            ficha,
            descripcion,
            rango,
        } => Accion::Datos {
            ficha: Ficha(ficha),
            respuesta: Arc::new(Respuesta::de_json(
                &descripcion.to_string(),
                &rango.to_string(),
            )?),
        },
        AccionJson::DatosFallidos { ficha, motivo } => Accion::DatosFallidos {
            ficha: Ficha(ficha),
            motivo: motivo.into(),
        },
    })
}

/// The mode `nombre` names: `"App"` or `"Reel"`.
///
/// # Errors
/// [`ErrorPuente::Modo`] naming any other.
pub fn modo(nombre: &str) -> Result<Modo, ErrorPuente> {
    match nombre {
        "App" => Ok(Modo::App),
        "Reel" => Ok(Modo::Reel),
        otro => Err(ErrorPuente::Modo(otro.to_owned())),
    }
}

/// `efectos` as a JSON array, in order: each `{"PedirRango": {"ficha",
/// "ejercicio", "cuerpo", "carga_kg", "cuadros"}}`, the load a float.
#[must_use]
pub fn efectos(efectos: &[Efecto]) -> String {
    let escritos: Vec<Value> = efectos
        .iter()
        .map(|e| match e {
            Efecto::PedirRango {
                ficha,
                ejercicio,
                cuerpo,
                carga_kg,
                cuadros,
            } => json!({ "PedirRango": {
                "ficha": ficha.0,
                "ejercicio": ejercicio,
                "cuerpo": match cuerpo {
                    Cuerpo::Estandar => "Estandar",
                    Cuerpo::Mio => "Mio",
                },
                "carga_kg": carga_kg,
                "cuadros": cuadros,
            } }),
        })
        .collect();
    Value::Array(escritos).to_string()
}

/// One figure's state behind JSON: [`Estado::nuevo`] and [`aplicar`].
#[derive(Debug)]
pub struct Sesion {
    estado: Estado,
}

impl Sesion {
    /// The Estudio opened on `ejercicio` at `carga_kg`, and its first
    /// effects as JSON (the range it needs).
    ///
    /// # Errors
    /// [`ErrorPuente::Accion`] naming an exercise the Estudio does not draw
    /// or a load outside its limits.
    pub fn nueva(
        ejercicio: &str,
        carga_kg: f64,
        modo: Modo,
    ) -> Result<(Self, String), ErrorPuente> {
        let (estado, efs) = Estado::nuevo(ejercicio, carga_kg, modo)?;
        Ok((Self { estado }, efectos(&efs)))
    }

    /// Applies the action `json` at `ahora` (seconds); its effects as JSON.
    ///
    /// # Errors
    /// [`accion`]'s, or [`ErrorPuente::Accion`] when [`aplicar`] refuses it.
    /// On any error the state is unchanged.
    pub fn accion(&mut self, json: &str, ahora: f64) -> Result<String, ErrorPuente> {
        let (estado, efs) = aplicar(&self.estado, accion(json)?, ahora)?;
        self.estado = estado;
        Ok(efectos(&efs))
    }

    /// The frame at `t` as a [`primlist`]; an empty list until a range is
    /// answered.
    ///
    /// # Errors
    /// [`ErrorPuente::Primlist`] if the frame held a gradient, which the
    /// Estudio never draws.
    pub fn cuadro(&self, t: f64) -> Result<Vec<u8>, ErrorPuente> {
        Ok(primlist::codificar(&cuadro(&self.estado, t))?)
    }

    /// Whether playback runs: the host keeps drawing while it does.
    #[must_use]
    pub fn reproduciendo(&self) -> bool {
        self.estado.reproduciendo.is_some()
    }

    /// The depth shown at `t` ([`tempo::profundidad_en`]), for the slider.
    #[must_use]
    pub fn profundidad(&self, t: f64) -> f64 {
        tempo::profundidad_en(&self.estado, t)
    }

    /// The open card's group by the name `Elegir` takes (`"Gluteo"`), for
    /// the page's picker after a tap; `None` with no card.
    #[must_use]
    pub fn tarjeta(&self) -> Option<String> {
        self.estado.tarjeta.map(|g| format!("{g:?}"))
    }

    /// Whether «Cómo se calcula» is open, for the page's button after a tap.
    #[must_use]
    pub fn hoja(&self) -> bool {
        self.estado.hoja
    }

    /// The state, read-only.
    #[must_use]
    pub fn estado(&self) -> &Estado {
        &self.estado
    }
}

// ------------------------------------------------ the JSON's own shapes --
// The crate's types carry no serde: the wire shape is this module's.

#[derive(Deserialize)]
enum AccionJson {
    Girar(f64),
    VistaInicial,
    Capa(CapaJson),
    Elegir(Option<GrupoJson>),
    Hoja(bool),
    /// serde also reads the positional `[x, y]` form of this struct
    /// variant. That is harmless: both are typed `f64`, and `aplicar`
    /// refuses a non-finite point.
    Tocar {
        x_px: f64,
        y_px: f64,
    },
    Reproducir,
    Pausar,
    Profundidad(f64),
    MedirTiempo(f64),
    Cuerpo(CuerpoJson),
    Carga(f64),
    Datos {
        ficha: u64,
        descripcion: Value,
        rango: Value,
    },
    DatosFallidos {
        ficha: u64,
        motivo: MotivoJson,
    },
}

#[derive(Deserialize)]
enum CapaJson {
    Piel,
    Musculo,
    RayosX,
}

impl From<CapaJson> for Capa {
    fn from(c: CapaJson) -> Self {
        match c {
            CapaJson::Piel => Capa::Piel,
            CapaJson::Musculo => Capa::Musculo,
            CapaJson::RayosX => Capa::RayosX,
        }
    }
}

/// A group by `motoreel-humano`'s variant name; `null` closes the card.
#[derive(Deserialize)]
enum GrupoJson {
    Deltoides,
    Pectoral,
    Dorsal,
    Trapecio,
    Biceps,
    Triceps,
    Antebrazo,
    Abdomen,
    Gluteo,
    Cuadriceps,
    Isquiotibiales,
    Pantorrilla,
}

impl From<GrupoJson> for Grupo {
    fn from(g: GrupoJson) -> Self {
        match g {
            GrupoJson::Deltoides => Grupo::Deltoides,
            GrupoJson::Pectoral => Grupo::Pectoral,
            GrupoJson::Dorsal => Grupo::Dorsal,
            GrupoJson::Trapecio => Grupo::Trapecio,
            GrupoJson::Biceps => Grupo::Biceps,
            GrupoJson::Triceps => Grupo::Triceps,
            GrupoJson::Antebrazo => Grupo::Antebrazo,
            GrupoJson::Abdomen => Grupo::Abdomen,
            GrupoJson::Gluteo => Grupo::Gluteo,
            GrupoJson::Cuadriceps => Grupo::Cuadriceps,
            GrupoJson::Isquiotibiales => Grupo::Isquiotibiales,
            GrupoJson::Pantorrilla => Grupo::Pantorrilla,
        }
    }
}

#[derive(Deserialize)]
enum CuerpoJson {
    Estandar,
    Mio,
}

impl From<CuerpoJson> for Cuerpo {
    fn from(c: CuerpoJson) -> Self {
        match c {
            CuerpoJson::Estandar => Cuerpo::Estandar,
            CuerpoJson::Mio => Cuerpo::Mio,
        }
    }
}

#[derive(Deserialize)]
enum MotivoJson {
    SinConexion,
    Ilegible,
    Campo(String),
}

impl From<MotivoJson> for Motivo {
    fn from(m: MotivoJson) -> Self {
        match m {
            MotivoJson::SinConexion => Motivo::SinConexion,
            MotivoJson::Ilegible => Motivo::Ilegible,
            MotivoJson::Campo(c) => Motivo::Campo(c),
        }
    }
}
