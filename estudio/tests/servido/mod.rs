//! What the 69-c state tests start from: the squat opened as the app opens
//! it, and the three kinds of answer its request can get, each parsed by
//! `Respuesta::de_json` from `fitai-core`'s own output (`comun`): a complete
//! range (61 frames), one stopped part-way (a prefix of its frames) and a
//! rejected one (no frames) (SPEC-0069 §2.5).

use std::sync::Arc;

use estudio::{aplicar, Accion, Estado, Fin, Modo, Respuesta};
use serde_json::{json, Value};

use crate::comun::{a_json, sentadilla, sentadilla_rechazada};

/// The frames the stopped range keeps.
pub(crate) const CUADROS_DETENIDA: usize = 30;

/// The squat at 100 kg in app mode, as `Estado::nuevo` opens it: its request
/// in flight, no answer yet.
pub(crate) fn abrir() -> Estado {
    Estado::nuevo("back_squat", 100.0, Modo::App)
        .expect("the squat at 100 kg opens")
        .0
}

/// `accion` at `ahora` applied to `estado`, which must accept it; its
/// effects dropped.
pub(crate) fn hacer(estado: &Estado, accion: Accion, ahora: f64) -> Estado {
    let nombre = format!("{accion:?}");
    aplicar(estado, accion, ahora)
        .unwrap_or_else(|error| panic!("{nombre} at {ahora} must be accepted: {error}"))
        .0
}

/// `respuesta` delivered under the ficha `estado` waits for.
pub(crate) fn servir(estado: &Estado, respuesta: Respuesta, ahora: f64) -> Estado {
    let ficha = estado
        .lugar
        .pedido
        .expect("premise: a request is in flight");
    hacer(
        estado,
        Accion::Datos {
            ficha,
            respuesta: Arc::new(respuesta),
        },
        ahora,
    )
}

/// The standard body's squat with `bar_kg` on the bar: complete, 61 frames.
pub(crate) fn completa(bar_kg: f64) -> Respuesta {
    let (d, r) = sentadilla(bar_kg, &[]);
    let respuesta = Respuesta::de_json(&a_json(&d), &a_json(&r)).expect("the core's squat parses");
    assert_eq!(respuesta.rango.end, Fin::Complete, "premise: it completes");
    assert_eq!(respuesta.rango.frames.len(), 61, "premise: 61 frames");
    respuesta
}

/// The complete bodyweight squat cut to its first [`CUADROS_DETENIDA`]
/// frames and ended as stopped at half depth: what the library serves when
/// the convention passes horizontal on the way down.
pub(crate) fn detenida() -> Respuesta {
    let (d, r) = sentadilla(0.0, &[]);
    let mut rango: Value = serde_json::from_str(&a_json(&r)).expect("the core's JSON");
    rango["frames"]
        .as_array_mut()
        .expect("frames is an array")
        .truncate(CUADROS_DETENIDA);
    rango["end"] = json!({
        "kind": "stopped",
        "reached": 0.5,
        "reason": { "source": "convention_passes_horizontal" },
    });
    let respuesta =
        Respuesta::de_json(&a_json(&d), &rango.to_string()).expect("the stopped squat parses");
    assert!(
        matches!(respuesta.rango.end, Fin::Stopped { .. }),
        "premise: stopped"
    );
    assert_eq!(respuesta.rango.frames.len(), CUADROS_DETENIDA);
    respuesta
}

/// The squat no lifter without dorsiflexion reaches: rejected, no frames.
pub(crate) fn rechazada() -> Respuesta {
    let (d, r) = sentadilla_rechazada();
    let respuesta =
        Respuesta::de_json(&a_json(&d), &a_json(&r)).expect("the rejected squat parses");
    assert!(
        matches!(respuesta.rango.end, Fin::Rejected { .. }),
        "premise: rejected"
    );
    assert!(respuesta.rango.frames.is_empty(), "premise: no frames");
    respuesta
}
