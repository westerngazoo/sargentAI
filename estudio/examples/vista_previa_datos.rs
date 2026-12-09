//! SPEC-0069 §2.13a — writes the web preview's `datos.json`: the standard
//! body's back squat at 60, 100 and 140 kg, its description and range
//! computed by `fitai-core` exactly as the API computes them (`validate`,
//! `scale`, `range`) and serialized with the API's own `Serialize`, so the
//! preview needs no deployed backend.
//!
//! ```text
//! cargo run --example vista_previa_datos -- web/vista-previa/datos.json
//! ```
//!
//! The file is `{"60": {"descripcion": {..}, "rango": {..}}, "100": .., "140": ..}`,
//! keyed by the load the page sends in `Carga`.

use std::error::Error;

use fitai_core::biomech::{scale, FrameCount, Metres};
use fitai_core::exercise::{find, validate, Value};
use serde_json::{json, Map};

/// The standard body: 1.75 m, 80 kg (§2.3's contract test).
const ALTURA_M: f64 = 1.75;
const MASA_KG: f64 = 80.0;
/// The loads the page offers.
const CARGAS_KG: [u16; 3] = [60, 100, 140];

fn main() -> Result<(), Box<dyn Error>> {
    let salida = std::env::args()
        .nth(1)
        .ok_or("uso: vista_previa_datos SALIDA.json")?;
    let model = find("back_squat").ok_or("the back squat is not in the library")?;
    let cuadros = FrameCount::new(estudio::tempo::CUADROS).ok_or("a bad frame count")?;
    let mut datos = Map::new();
    for kg in CARGAS_KG {
        let descripcion = model.describe();
        let valores = [("bar_kg".to_owned(), Value::Number(f64::from(kg)))];
        let valido = validate(&descripcion, &valores, &[]).map_err(|e| format!("{e:?}"))?;
        let cuerpo = scale(Metres(ALTURA_M), MASA_KG, &valido.body.lengths());
        let rango = model.range(&cuerpo, &valido.body, &valido.settings, cuadros)?;
        datos.insert(
            kg.to_string(),
            json!({ "descripcion": descripcion, "rango": rango }),
        );
    }
    std::fs::write(&salida, serde_json::to_string(&datos)?)?;
    Ok(())
}
