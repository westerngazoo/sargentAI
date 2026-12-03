//! What both 69-b test files start from: an exercise's description and range
//! computed by `fitai-core` exactly as the API computes them
//! (`backend/crates/api/src/exercise_models/request.rs`: `validate`, then
//! `scale`, then `range`), and the two serialized with `serde_json`, the same
//! `Serialize` the API answers with (SPEC-0069 §2.3).

#![allow(clippy::expect_used)]

use fitai_core::biomech::{scale, FrameCount, Metres};
use fitai_core::exercise::{find, validate, Description, ExerciseModel, ExerciseRange, Value};

/// The standard body of SPEC-0069 §2.3's contract test: 1.75 m, 80 kg.
pub(crate) const ALTURA_M: f64 = 1.75;
/// The standard body's mass, kg.
pub(crate) const MASA_KG: f64 = 80.0;
/// The frame count the Estudio asks for (SPEC-0069 §2.5).
pub(crate) const CUADROS: u16 = 61;

/// `model`'s description and range for the standard body, with the body
/// measures `medidas` and the values `valores` (defaults for the rest), at
/// [`CUADROS`] frames.
pub(crate) fn calcular(
    model: &dyn ExerciseModel,
    medidas: &[(&str, f64)],
    valores: &[(&str, Value)],
) -> (Description, ExerciseRange) {
    let descripcion = model.describe();
    let valores: Vec<(String, Value)> = valores
        .iter()
        .map(|(k, v)| ((*k).to_owned(), v.clone()))
        .collect();
    let medidas: Vec<(String, f64)> = medidas.iter().map(|&(k, v)| (k.to_owned(), v)).collect();
    let valido = validate(&descripcion, &valores, &medidas).expect("the request is valid");
    let cuerpo = scale(Metres(ALTURA_M), MASA_KG, &valido.body.lengths());
    let cuadros = FrameCount::new(CUADROS).expect("61 is a valid frame count");
    let rango = model
        .range(&cuerpo, &valido.body, &valido.settings, cuadros)
        .expect("the kernel's cross-check holds");
    (descripcion, rango)
}

/// The back squat with `bar_kg` on the bar and the lifter's `medidas`.
pub(crate) fn sentadilla(bar_kg: f64, medidas: &[(&str, f64)]) -> (Description, ExerciseRange) {
    let model = find("back_squat").expect("the back squat is in the library");
    calcular(model, medidas, &[("bar_kg", Value::Number(bar_kg))])
}

/// A squat no lifter without dorsiflexion can reach: 100 kg, 0°. Rejected
/// with `DepthNotReachable` (the core's own
/// `a_rejected_squat_serves_no_work_and_still_its_lengths` premise).
pub(crate) fn sentadilla_rechazada() -> (Description, ExerciseRange) {
    sentadilla(100.0, &[("dorsiflexion_deg", 0.0)])
}

/// `valor` as the API serializes it.
pub(crate) fn a_json<T: serde::Serialize>(valor: &T) -> String {
    serde_json::to_string(valor).expect("the library's types serialize")
}
