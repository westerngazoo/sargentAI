//! SPEC-0069 §2.13a — the Estudio for the web: §2.13's exports through
//! `wasm-bindgen`, each a thin call into [`puente`], where the logic and its
//! tests live. A refused call throws a JavaScript `Error` carrying the
//! typed error's text; the state is unchanged.

pub mod puente;

use wasm_bindgen::prelude::*;

use puente::{ErrorPuente, Sesion};

/// One Estudio on a page.
#[wasm_bindgen]
pub struct Estudio {
    sesion: Sesion,
    /// The effects of opening, until the host reads them.
    iniciales: String,
}

#[wasm_bindgen]
impl Estudio {
    /// Opens `ejercicio` at `carga_kg` for `modo` (`"App"` or `"Reel"`);
    /// read the effects it needs with [`Estudio::efectos`].
    ///
    /// # Errors
    /// An unknown mode, exercise or a load outside its limits.
    #[wasm_bindgen(constructor)]
    pub fn new(ejercicio: &str, carga_kg: f64, modo: &str) -> Result<Estudio, JsError> {
        let modo = puente::modo(modo).map_err(|e| error(&e))?;
        let (sesion, iniciales) =
            Sesion::nueva(ejercicio, carga_kg, modo).map_err(|e| error(&e))?;
        Ok(Self { sesion, iniciales })
    }

    /// The effects of opening as a JSON array; `[]` once read.
    pub fn efectos(&mut self) -> String {
        std::mem::replace(&mut self.iniciales, "[]".to_owned())
    }

    /// Applies the action `json` at `ahora` (seconds); its effects as JSON.
    ///
    /// # Errors
    /// [`puente::accion`]'s and `aplicar`'s refusals.
    pub fn accion(&mut self, json: &str, ahora: f64) -> Result<String, JsError> {
        self.sesion.accion(json, ahora).map_err(|e| error(&e))
    }

    /// The frame at `t` as a `primlist` (§2.13a).
    ///
    /// # Errors
    /// A frame holding a gradient, which the Estudio never draws.
    pub fn cuadro(&self, t: f64) -> Result<Vec<u8>, JsError> {
        self.sesion.cuadro(t).map_err(|e| error(&e))
    }

    /// Whether playback runs.
    #[must_use]
    pub fn reproduciendo(&self) -> bool {
        self.sesion.reproduciendo()
    }

    /// The depth shown at `t`.
    #[must_use]
    pub fn profundidad(&self, t: f64) -> f64 {
        self.sesion.profundidad(t)
    }

    /// The open card's group, by `Elegir`'s name; `undefined` with none.
    #[must_use]
    pub fn tarjeta(&self) -> Option<String> {
        self.sesion.tarjeta()
    }

    /// Whether «Cómo se calcula» is open.
    #[must_use]
    pub fn hoja(&self) -> bool {
        self.sesion.hoja()
    }
}

/// `e` as a JavaScript `Error`.
fn error(e: &ErrorPuente) -> JsError {
    JsError::new(&e.to_string())
}
