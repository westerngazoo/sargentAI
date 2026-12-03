//! SPEC-0069 §2.3, slice 69-b — the trust boundary: the served JSON is read,
//! never trusted. An unknown joint, resisting group, assumption, end or
//! reason is a typed `ErrorRespuesta` naming it, never skipped (a new variant
//! in the library must be given its text and colour rule before it is
//! shown); malformed text is an error. Each case starts from a real squat
//! served by `fitai-core` and changes one thing in it.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;

use comun::{a_json, sentadilla, sentadilla_rechazada};
use estudio::{ErrorRespuesta, Respuesta};
use serde_json::{json, Value};

/// A real squat's description and range, as JSON values to change: the
/// bodyweight squat (complete, with frames) or the rejected one.
fn documentos(rechazada: bool) -> (Value, Value) {
    let (d, r) = if rechazada {
        sentadilla_rechazada()
    } else {
        sentadilla(0.0, &[])
    };
    let a_valor = |texto: String| serde_json::from_str(&texto).expect("the core's JSON");
    (a_valor(a_json(&d)), a_valor(a_json(&r)))
}

fn parsear(descripcion: &Value, rango: &Value) -> Result<Respuesta, ErrorRespuesta> {
    Respuesta::de_json(&descripcion.to_string(), &rango.to_string())
}

/// `rango` is refused as a range, and the error names `nombre`.
fn assert_rango_rechazado(descripcion: &Value, rango: &Value, nombre: &str) {
    match parsear(descripcion, rango) {
        Err(error @ ErrorRespuesta::Rango(_)) => assert!(
            error.to_string().contains(nombre),
            "the error must name `{nombre}`: {error}"
        ),
        other => panic!("want a range error naming `{nombre}`, got {other:?}"),
    }
}

/// `descripcion` is refused as a description, and the error names `nombre`.
fn assert_descripcion_rechazada(descripcion: &Value, rango: &Value, nombre: &str) {
    match parsear(descripcion, rango) {
        Err(error @ ErrorRespuesta::Descripcion(_)) => assert!(
            error.to_string().contains(nombre),
            "the error must name `{nombre}`: {error}"
        ),
        other => panic!("want a description error naming `{nombre}`, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// The controls: the documents the cases change are themselves accepted
// ---------------------------------------------------------------------------

#[test]
fn the_unchanged_complete_and_rejected_squats_parse() {
    for rechazada in [false, true] {
        let (d, r) = documentos(rechazada);
        let respuesta = parsear(&d, &r);
        assert!(respuesta.is_ok(), "rejected: {rechazada}: {respuesta:?}");
    }
}

#[test]
fn an_unknown_field_anywhere_is_ignored() {
    let (mut d, mut r) = documentos(false);
    d["colour"] = json!("red");
    d["parameters"][0]["hint"] = json!("slide");
    r["colour"] = json!("red");
    r["frames"][0]["tempo_s"] = json!(1.2);
    r["frames"][0]["moments"][0]["peak"] = json!(true);
    r["body_lengths"][0]["note"] = json!("tape");
    let respuesta = parsear(&d, &r);
    assert!(respuesta.is_ok(), "{respuesta:?}");
}

// ---------------------------------------------------------------------------
// Unknown variants in a range
// ---------------------------------------------------------------------------

#[test]
fn an_unknown_joint_in_a_moment_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(false);
    r["frames"][0]["moments"][0]["joint"] = json!("wrist");
    assert_rango_rechazado(&d, &r, "wrist");
}

#[test]
fn an_unknown_resisting_group_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(false);
    r["frames"][30]["moments"][1]["resisting"] = json!("neck_extensors");
    assert_rango_rechazado(&d, &r, "neck_extensors");
}

#[test]
fn an_unknown_assumption_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(false);
    r["assumptions"][0] = json!({ "assumption": "zero_gravity" });
    assert_rango_rechazado(&d, &r, "zero_gravity");
}

#[test]
fn an_unknown_assumption_in_a_frame_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(false);
    r["frames"][0]["assumptions"][0] = json!({ "assumption": "zero_gravity" });
    assert_rango_rechazado(&d, &r, "zero_gravity");
}

#[test]
fn an_unknown_posture_in_an_assumption_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(false);
    r["assumptions"][0] = json!({ "assumption": "single_posture", "at": "lying_down" });
    assert_rango_rechazado(&d, &r, "lying_down");
}

#[test]
fn an_unknown_root_in_an_assumption_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(false);
    r["assumptions"][0] = json!({ "assumption": "fixed_root", "at": "pelvis" });
    assert_rango_rechazado(&d, &r, "pelvis");
}

#[test]
fn an_unknown_end_kind_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(false);
    r["end"] = json!({ "kind": "exploded" });
    assert_rango_rechazado(&d, &r, "exploded");
}

#[test]
fn an_unknown_reason_source_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(true);
    r["end"]["reason"]["source"] = json!("bench_press");
    assert_rango_rechazado(&d, &r, "bench_press");
}

#[test]
fn an_unknown_rejection_reason_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(true);
    r["end"]["reason"]["reason"] = json!("too_tired");
    assert_rango_rechazado(&d, &r, "too_tired");
}

#[test]
fn an_unknown_joint_in_a_rejection_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(true);
    r["end"]["reason"]["limiting"] = json!("wrist");
    assert_rango_rechazado(&d, &r, "wrist");
}

#[test]
fn an_unknown_unknown_in_a_balance_rejection_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(true);
    r["end"]["reason"] = json!({
        "source": "squat",
        "reason": "does_not_balance",
        "unknown": "hip_angle",
    });
    assert_rango_rechazado(&d, &r, "hip_angle");
}

#[test]
fn an_unknown_source_of_a_body_length_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(false);
    r["body_lengths"][0]["source"] = json!("guessed");
    assert_rango_rechazado(&d, &r, "guessed");
}

#[test]
fn an_unknown_source_of_a_used_measure_is_a_range_error_naming_it() {
    let (d, mut r) = documentos(false);
    r["body"][0]["source"] = json!("guessed");
    assert_rango_rechazado(&d, &r, "guessed");
}

// ---------------------------------------------------------------------------
// Unknown variants in a description
// ---------------------------------------------------------------------------

#[test]
fn an_unknown_joint_in_a_description_is_a_description_error_naming_it() {
    let (mut d, r) = documentos(false);
    d["joints"][0] = json!("wrist");
    assert_descripcion_rechazada(&d, &r, "wrist");
}

#[test]
fn an_unknown_control_group_in_a_description_is_a_description_error_naming_it() {
    let (mut d, r) = documentos(false);
    d["parameters"][0]["group"] = json!("cardio");
    assert_descripcion_rechazada(&d, &r, "cardio");
}

#[test]
fn an_unknown_parameter_kind_in_a_description_is_a_description_error_naming_it() {
    let (mut d, r) = documentos(false);
    d["parameters"][0]["kind"]["kind"] = json!("slider");
    assert_descripcion_rechazada(&d, &r, "slider");
}

// ---------------------------------------------------------------------------
// Malformed documents
// ---------------------------------------------------------------------------

#[test]
fn a_description_that_is_not_json_is_a_description_error() {
    let (_, r) = documentos(false);
    let respuesta = Respuesta::de_json("no es json", &r.to_string());
    assert!(
        matches!(respuesta, Err(ErrorRespuesta::Descripcion(_))),
        "{respuesta:?}"
    );
}

#[test]
fn a_range_that_is_not_json_is_a_range_error() {
    let (d, _) = documentos(false);
    let respuesta = Respuesta::de_json(&d.to_string(), "{");
    assert!(
        matches!(respuesta, Err(ErrorRespuesta::Rango(_))),
        "{respuesta:?}"
    );
}

#[test]
fn a_range_missing_its_frames_is_a_range_error_naming_them() {
    let (d, mut r) = documentos(false);
    r.as_object_mut()
        .expect("a range is an object")
        .remove("frames")
        .expect("premise: the core serves `frames`");
    assert_rango_rechazado(&d, &r, "frames");
}

#[test]
fn a_setting_that_is_neither_a_number_nor_an_option_is_a_range_error() {
    let (d, mut r) = documentos(false);
    r["settings"]["bar_kg"] = json!(true);
    let respuesta = parsear(&d, &r);
    assert!(
        matches!(respuesta, Err(ErrorRespuesta::Rango(_))),
        "{respuesta:?}"
    );
}
