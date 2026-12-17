//! SPEC-0069 §2.13a, slice 69-p — `puente`: the web preview's JSON for
//! actions and effects, and the session the wasm exports delegate to,
//! tested without a browser.
//!
//! - Every action's JSON reads to its `Accion`, `Datos` from the served
//!   squat's description and range nested as objects; values are read, never
//!   judged (a depth of 1.5 reads, `aplicar` refuses it).
//! - Malformed JSON, an unknown action and a wrong type are `Json`; a `Datos`
//!   whose answer does not parse is `Respuesta`. Never a panic.
//! - `efectos` writes `PedirRango` exactly.
//! - `Sesion` is `Estado::nuevo` and `aplicar` behind JSON: it opens asking
//!   for a range, draws nothing until answered, draws `codificar(cuadro)`
//!   once answered, drops a stale answer, and a refused action (bad JSON,
//!   bad answer, out-of-range value) leaves its state unchanged.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

// The Estudio's own helpers: one source of the served answer (§2.3).
#[allow(dead_code)]
#[path = "../../tests/comun/mod.rs"]
mod comun;

use std::sync::{Arc, OnceLock};

use estudio::primlist::{codificar, decodificar};
use estudio::{
    aplicar, cuadro, tempo, Accion, Capa, Cuerpo, Efecto, ErrorAccion, ErrorRespuesta, Estado,
    Ficha, Grupo, Modo, Motivo, Respuesta,
};
use estudio_web::puente::{accion, efectos, modo, ErrorPuente, Sesion};
use serde_json::{json, Value};

use comun::{a_json, sentadilla};

/// The instant frames are drawn at: past every layer's animation.
const T: f64 = 10.0;

// -------------------------------------------------------------- helpers --

/// The standard squat at 100 kg as the API serves it: its description and
/// range, each a JSON object, computed once.
fn servida() -> &'static (Value, Value) {
    static SERVIDA: OnceLock<(Value, Value)> = OnceLock::new();
    SERVIDA.get_or_init(|| {
        let (d, r) = sentadilla(100.0, &[]);
        let d = serde_json::from_str(&a_json(&d)).expect("the core's JSON");
        let r = serde_json::from_str(&a_json(&r)).expect("the core's JSON");
        (d, r)
    })
}

/// [`servida`] as `Respuesta::de_json` reads it.
fn respuesta() -> Respuesta {
    let (d, r) = servida();
    Respuesta::de_json(&d.to_string(), &r.to_string()).expect("the core's squat parses")
}

/// A `Datos` action's JSON for `ficha`, with `descripcion` and `rango`
/// nested.
fn datos_con(ficha: u64, descripcion: &Value, rango: &Value) -> String {
    json!({ "Datos": { "ficha": ficha, "descripcion": descripcion, "rango": rango } }).to_string()
}

/// The served squat as a `Datos` action's JSON for `ficha`.
fn datos(ficha: u64) -> String {
    let (d, r) = servida();
    datos_con(ficha, d, r)
}

/// `json` read, which must succeed.
fn leida(json: &str) -> Accion {
    accion(json).unwrap_or_else(|e| panic!("{json} must read: {e:?}"))
}

/// `json` parsed as JSON, which must succeed.
fn valor(json: &str) -> Value {
    serde_json::from_str(json).unwrap_or_else(|e| panic!("{json} is not JSON: {e}"))
}

/// The `PedirRango` JSON value §2.13a fixes.
fn pedir_rango(ficha: u64, cuerpo: &str, carga_kg: f64) -> Value {
    json!({ "PedirRango": {
        "ficha": ficha,
        "ejercicio": "back_squat",
        "cuerpo": cuerpo,
        "carga_kg": carga_kg,
        "cuadros": 61,
    } })
}

/// The squat at 100 kg in app mode, opened; its effects JSON dropped.
fn abierta() -> Sesion {
    Sesion::nueva("back_squat", 100.0, Modo::App)
        .expect("the squat at 100 kg opens")
        .0
}

/// [`abierta`] answered with the served squat.
fn servida_sesion() -> Sesion {
    let mut s = abierta();
    hacer(&mut s, &datos(1), 0.0);
    assert!(s.estado().lugar.vigente.is_some(), "premise: answered");
    s
}

/// `json` at `ahora` applied to `s`, which must accept it; its effects JSON.
fn hacer(s: &mut Sesion, json: &str, ahora: f64) -> Value {
    let efectos = s
        .accion(json, ahora)
        .unwrap_or_else(|e| panic!("{json} at {ahora} must be accepted: {e:?}"));
    valor(&efectos)
}

/// Asserts that `json` at `ahora` is refused by `s` and changes nothing;
/// the error.
fn rechazada(s: &mut Sesion, json: &str, ahora: f64) -> ErrorPuente {
    let antes = s.estado().clone();
    let cuadro_antes = s.cuadro(T).expect("the frame encodes");
    let Err(error) = s.accion(json, ahora) else {
        panic!("{json} at {ahora} must be refused");
    };
    assert_eq!(s.estado(), &antes, "{json}: the state is unchanged");
    assert_eq!(
        s.cuadro(T).expect("the frame encodes"),
        cuadro_antes,
        "{json}: the frame is unchanged"
    );
    error
}

/// How many primitives `s`'s frame at `t` decodes to.
fn primitivas(s: &Sesion, t: f64) -> usize {
    let bytes = s.cuadro(t).expect("the frame encodes");
    decodificar(&bytes).expect("the frame decodes").len()
}

// -------------------------------------------------------- action → JSON --

#[test]
fn girar_reads_its_radians() {
    assert_eq!(leida(r#"{"Girar": 0.25}"#), Accion::Girar(0.25));
    assert_eq!(leida(r#"{"Girar": -3}"#), Accion::Girar(-3.0));
}

#[test]
fn capa_reads_each_layer() {
    for (nombre, capa) in [
        ("Piel", Capa::Piel),
        ("Musculo", Capa::Musculo),
        ("RayosX", Capa::RayosX),
    ] {
        assert_eq!(
            leida(&format!(r#"{{"Capa": "{nombre}"}}"#)),
            Accion::Capa(capa)
        );
    }
}

#[test]
fn the_unit_actions_read_from_bare_strings() {
    assert_eq!(leida(r#""Reproducir""#), Accion::Reproducir);
    assert_eq!(leida(r#""Pausar""#), Accion::Pausar);
    assert_eq!(leida(r#""VistaInicial""#), Accion::VistaInicial);
}

#[test]
fn profundidad_reads_its_value_unjudged() {
    assert_eq!(leida(r#"{"Profundidad": 0.5}"#), Accion::Profundidad(0.5));
    assert_eq!(leida(r#"{"Profundidad": 1}"#), Accion::Profundidad(1.0));
    // The bridge reads; `aplicar` judges (and refuses it).
    assert_eq!(leida(r#"{"Profundidad": 1.5}"#), Accion::Profundidad(1.5));
}

#[test]
fn carga_reads_its_kilograms() {
    assert_eq!(leida(r#"{"Carga": 100}"#), Accion::Carga(100.0));
    assert_eq!(leida(r#"{"Carga": 62.5}"#), Accion::Carga(62.5));
}

#[test]
fn medir_tiempo_reads_its_seconds() {
    assert_eq!(leida(r#"{"MedirTiempo": 1.8}"#), Accion::MedirTiempo(1.8));
}

#[test]
fn cuerpo_reads_each_body() {
    assert_eq!(
        leida(r#"{"Cuerpo": "Estandar"}"#),
        Accion::Cuerpo(Cuerpo::Estandar)
    );
    assert_eq!(leida(r#"{"Cuerpo": "Mio"}"#), Accion::Cuerpo(Cuerpo::Mio));
}

#[test]
fn datos_reads_the_served_squat_nested_as_objects() {
    assert_eq!(
        leida(&datos(3)),
        Accion::Datos {
            ficha: Ficha(3),
            respuesta: Arc::new(respuesta()),
        }
    );
}

#[test]
fn datos_fallidos_reads_each_motivo() {
    for (motivo, esperado) in [
        (json!("SinConexion"), Motivo::SinConexion),
        (json!("Ilegible"), Motivo::Ilegible),
        (
            json!({ "Campo": "bar_kg" }),
            Motivo::Campo("bar_kg".to_owned()),
        ),
    ] {
        let j = json!({ "DatosFallidos": { "ficha": 7, "motivo": motivo } }).to_string();
        assert_eq!(
            leida(&j),
            Accion::DatosFallidos {
                ficha: Ficha(7),
                motivo: esperado,
            }
        );
    }
}

// ------------------------------------------------------ refused actions --

#[test]
fn elegir_reads_each_group_by_its_name_and_null_as_none() {
    for g in Grupo::TODOS {
        let j = json!({ "Elegir": format!("{g:?}") }).to_string();
        assert_eq!(leida(&j), Accion::Elegir(Some(g)), "{j}");
    }
    assert_eq!(leida(r#"{"Elegir": null}"#), Accion::Elegir(None));
}

#[test]
fn elegir_an_unknown_group_is_a_json_error() {
    for j in [
        r#"{"Elegir": "Nalga"}"#,
        r#"{"Elegir": "gluteo"}"#,
        r#"{"Elegir": 3}"#,
        r#"{"Elegir": ["Gluteo"]}"#,
        r#""Elegir""#,
    ] {
        assert!(
            matches!(accion(j), Err(ErrorPuente::Json(_))),
            "{j}: {:?}",
            accion(j)
        );
    }
}

#[test]
fn a_session_opens_and_closes_a_card_through_elegir() {
    let mut s = servida_sesion();
    hacer(&mut s, r#"{"Capa": "Musculo"}"#, 0.0);
    let cerrada = primitivas(&s, T);
    assert_eq!(hacer(&mut s, r#"{"Elegir": "Gluteo"}"#, 0.0), json!([]));
    assert_eq!(s.estado().tarjeta, Some(Grupo::Gluteo));
    let abierta = primitivas(&s, T);
    assert!(abierta > cerrada, "the card is drawn");
    hacer(&mut s, r#"{"Elegir": null}"#, 0.0);
    assert_eq!(s.estado().tarjeta, None);
    // The pill has changed since (69-g2a): the card is gone, not the frame
    // as it was.
    assert!(primitivas(&s, T) < abierta);
}

#[test]
fn a_session_opens_and_closes_the_sheet_through_hoja() {
    let mut s = servida_sesion();
    let cerrada = primitivas(&s, T);
    assert_eq!(hacer(&mut s, r#"{"Hoja": true}"#, 0.0), json!([]));
    assert!(s.estado().hoja);
    assert!(primitivas(&s, T) > cerrada, "the sheet is drawn");
    hacer(&mut s, r#"{"Hoja": false}"#, 0.0);
    assert!(!s.estado().hoja);
    assert_eq!(primitivas(&s, T), cerrada);
}

#[test]
fn tocar_reads_its_point() {
    assert_eq!(
        leida(r#"{"Tocar": {"x_px": 540.5, "y_px": 1200}}"#),
        Accion::Tocar {
            x_px: 540.5,
            y_px: 1200.0
        }
    );
}

#[test]
fn tocar_without_a_finite_point_is_a_json_error() {
    for j in [
        r#"{"Tocar": {"x_px": 540}}"#,
        r#"{"Tocar": {"x_px": "540", "y_px": 10}}"#,
        r#"{"Tocar": {"x_px": null, "y_px": 10}}"#,
        r#"{"Tocar": {"x_px": 1e400, "y_px": 10}}"#,
        r#""Tocar""#,
    ] {
        assert!(
            matches!(accion(j), Err(ErrorPuente::Json(_))),
            "{j}: {:?}",
            accion(j)
        );
    }
}

#[test]
fn a_session_taps_a_row_open() {
    let mut s = servida_sesion();
    hacer(&mut s, r#"{"Capa": "Musculo"}"#, 0.0);
    // The hip's row: 466–504 pt.
    let y = estudio::reparto::y_px(485.0);
    let tap = format!(r#"{{"Tocar": {{"x_px": 540, "y_px": {y}}}}}"#);
    assert_eq!(hacer(&mut s, &tap, 0.0), json!([]));
    assert_eq!(s.estado().tarjeta, Some(Grupo::Gluteo));
    // The page reads it back by the name `Elegir` takes.
    let nombre = s.tarjeta().expect("a card");
    assert_eq!(
        leida(&format!(r#"{{"Elegir": "{nombre}"}}"#)),
        Accion::Elegir(Some(Grupo::Gluteo))
    );
    assert!(!s.hoja());
}

#[test]
fn every_card_reads_back_by_its_elegir_name() {
    let mut s = servida_sesion();
    hacer(&mut s, r#"{"Capa": "Musculo"}"#, 0.0);
    assert_eq!(s.tarjeta(), None);
    for g in Grupo::TODOS {
        let nombre = format!("{g:?}");
        hacer(&mut s, &format!(r#"{{"Elegir": "{nombre}"}}"#), 0.0);
        assert_eq!(s.tarjeta().as_deref(), Some(nombre.as_str()));
    }
    hacer(&mut s, r#"{"Hoja": true}"#, 0.0);
    assert!(s.hoja());
    assert_eq!(s.tarjeta(), None, "the sheet closes the card");
}

#[test]
fn hoja_reads_its_bool() {
    assert_eq!(leida(r#"{"Hoja": true}"#), Accion::Hoja(true));
    assert_eq!(leida(r#"{"Hoja": false}"#), Accion::Hoja(false));
}

#[test]
fn hoja_without_a_bool_is_a_json_error() {
    for j in [
        r#"{"Hoja": "si"}"#,
        r#"{"Hoja": 1}"#,
        r#"{"Hoja": null}"#,
        r#""Hoja""#,
    ] {
        assert!(
            matches!(accion(j), Err(ErrorPuente::Json(_))),
            "{j}: {:?}",
            accion(j)
        );
    }
}

#[test]
fn malformed_json_is_a_json_error() {
    for j in ["", "{", r#"{"Girar": }"#, "Girar", r#"{"Girar": 1"#, "nada"] {
        assert!(
            matches!(accion(j), Err(ErrorPuente::Json(_))),
            "{j:?}: {:?}",
            accion(j)
        );
    }
}

#[test]
fn an_unknown_action_is_a_json_error() {
    for j in [
        r#""Saltar""#,
        r#"{"Saltar": 1}"#,
        r#"{"Tocar": {"x": 0, "y": 0}}"#,
        r#"{"PedirRango": {"ficha": 1}}"#,
        "{}",
        "[]",
        "null",
        "1",
    ] {
        assert!(
            matches!(accion(j), Err(ErrorPuente::Json(_))),
            "{j}: {:?}",
            accion(j)
        );
    }
}

#[test]
fn a_wrong_type_is_a_json_error() {
    for j in [
        r#"{"Girar": "mucho"}"#,
        r#"{"Girar": null}"#,
        r#""Girar""#,
        r#"{"Capa": "Hueso"}"#,
        r#"{"Capa": 1}"#,
        r#"{"Cuerpo": "Suyo"}"#,
        r#"{"Carga": [100]}"#,
        r#"{"Girar": 1, "Pausar": null}"#,
        r#"{"DatosFallidos": {"ficha": 1, "motivo": "Perdido"}}"#,
        r#"{"DatosFallidos": {"ficha": 1, "motivo": {"Campo": 3}}}"#,
        r#"{"DatosFallidos": {"ficha": -1, "motivo": "SinConexion"}}"#,
        r#"{"DatosFallidos": {"ficha": "1", "motivo": "SinConexion"}}"#,
        r#"{"DatosFallidos": {"motivo": "SinConexion"}}"#,
        r#"{"Datos": {"ficha": 1}}"#,
    ] {
        assert!(
            matches!(accion(j), Err(ErrorPuente::Json(_))),
            "{j}: {:?}",
            accion(j)
        );
    }
}

#[test]
fn datos_with_a_ficha_that_is_not_a_u64_is_a_json_error() {
    let (d, r) = servida();
    for ficha in [json!(-1), json!(1.5), json!("1"), json!(null)] {
        let j = json!({ "Datos": { "ficha": ficha, "descripcion": d, "rango": r } }).to_string();
        assert!(
            matches!(accion(&j), Err(ErrorPuente::Json(_))),
            "ficha {ficha}"
        );
    }
}

#[test]
fn datos_whose_range_does_not_parse_is_a_respuesta_error() {
    let (d, r) = servida();
    let mut sin_frames = r.clone();
    sin_frames
        .as_object_mut()
        .expect("the range is an object")
        .remove("frames");
    for rango in [sin_frames, json!({ "frames": "ninguno" }), json!(42)] {
        assert!(
            matches!(
                accion(&datos_con(1, d, &rango)),
                Err(ErrorPuente::Respuesta(ErrorRespuesta::Rango(_)))
            ),
            "{rango}"
        );
    }
}

#[test]
fn datos_whose_description_does_not_parse_is_a_respuesta_error() {
    let (d, r) = servida();
    let mut sin_id = d.clone();
    sin_id
        .as_object_mut()
        .expect("the description is an object")
        .remove("id");
    assert!(matches!(
        accion(&datos_con(1, &sin_id, r)),
        Err(ErrorPuente::Respuesta(ErrorRespuesta::Descripcion(_)))
    ));
}

#[test]
fn datos_with_its_answer_as_strings_not_objects_is_refused() {
    // §2.13a nests the served objects; a string holding one is not them.
    let (d, r) = servida();
    let j = datos_con(1, &json!(d.to_string()), &json!(r.to_string()));
    assert!(
        matches!(
            accion(&j),
            Err(ErrorPuente::Json(_) | ErrorPuente::Respuesta(_))
        ),
        "{:?}",
        accion(&j).map(|_| ())
    );
}

// --------------------------------------------------------------- effects --

#[test]
fn no_effects_write_an_empty_array() {
    assert_eq!(valor(&efectos(&[])), json!([]));
}

#[test]
fn pedir_rango_is_written_exactly() {
    let e = Efecto::PedirRango {
        ficha: Ficha(1),
        ejercicio: "back_squat".to_owned(),
        cuerpo: Cuerpo::Estandar,
        carga_kg: 100.0,
        cuadros: 61,
    };
    let escrito = valor(&efectos(&[e]));
    assert_eq!(escrito, json!([pedir_rango(1, "Estandar", 100.0)]));
    let campos = &escrito[0]["PedirRango"];
    assert!(campos["carga_kg"].is_f64(), "the load is a float: {campos}");
    assert!(
        campos["ficha"].is_u64(),
        "the ficha is an integer: {campos}"
    );
    assert!(
        campos["cuadros"].is_u64(),
        "the frames are an integer: {campos}"
    );
    assert_eq!(campos.as_object().map(serde_json::Map::len), Some(5));
}

#[test]
fn effects_are_written_in_order_with_every_body_and_fractional_loads() {
    let pedir = |ficha, cuerpo, carga_kg| Efecto::PedirRango {
        ficha: Ficha(ficha),
        ejercicio: "back_squat".to_owned(),
        cuerpo,
        carga_kg,
        cuadros: 61,
    };
    let escrito = efectos(&[
        pedir(2, Cuerpo::Mio, 62.5),
        pedir(1 << 40, Cuerpo::Estandar, 0.0),
    ]);
    assert_eq!(
        valor(&escrito),
        json!([
            pedir_rango(2, "Mio", 62.5),
            pedir_rango(1 << 40, "Estandar", 0.0),
        ])
    );
}

// --------------------------------------------------------------- Sesion --

#[test]
fn a_new_session_asks_for_the_squat_s_range() {
    let Ok((s, efectos_json)) = Sesion::nueva("back_squat", 100.0, Modo::App) else {
        panic!("the squat at 100 kg opens");
    };
    assert_eq!(
        valor(&efectos_json),
        json!([pedir_rango(1, "Estandar", 100.0)])
    );
    let (estado, efs) = Estado::nuevo("back_squat", 100.0, Modo::App).expect("opens");
    assert_eq!(s.estado(), &estado, "the session is Estado::nuevo's state");
    assert_eq!(valor(&efectos_json), valor(&efectos(&efs)));
}

#[test]
fn a_new_session_on_an_unknown_exercise_or_load_is_refused_naming_it() {
    let Err(e) = Sesion::nueva("press_militar", 100.0, Modo::App) else {
        panic!("an exercise the Estudio does not draw does not open");
    };
    assert!(
        matches!(&e, ErrorPuente::Accion(ErrorAccion::EjercicioDesconocido(id)) if id == "press_militar"),
        "{e:?}"
    );
    for kg in [-1.0_f64, 200.5] {
        let Err(e) = Sesion::nueva("back_squat", kg, Modo::App) else {
            panic!("{kg} kg does not open");
        };
        assert!(
            matches!(e, ErrorPuente::Accion(ErrorAccion::Carga(c)) if c.to_bits() == kg.to_bits()),
            "{kg}: {e:?}"
        );
    }
}

#[test]
fn with_no_answer_the_frame_is_an_empty_list() {
    let s = abierta();
    let bytes = s.cuadro(T).expect("the frame encodes");
    assert_eq!(bytes, codificar(&[]).expect("an empty list encodes"));
    assert_eq!(decodificar(&bytes), Ok(vec![]));
}

#[test]
fn answering_the_request_draws_the_frame() {
    let mut s = abierta();
    assert_eq!(hacer(&mut s, &datos(1), 0.0), json!([]));
    assert_eq!(s.estado().lugar.vigente.as_deref(), Some(&respuesta()));
    assert_eq!(s.estado().lugar.pedido, None);
    assert!(primitivas(&s, T) > 0, "the answered squat draws");
}

#[test]
fn the_frame_is_codificar_of_cuadro() {
    let mut s = servida_sesion();
    for j in [
        r#"{"Capa": "Musculo"}"#,
        r#"{"Profundidad": 1}"#,
        r#"{"Girar": 0.4}"#,
    ] {
        hacer(&mut s, j, 0.0);
        let esperado = codificar(&cuadro(s.estado(), T)).expect("the Estudio draws no gradient");
        assert_eq!(s.cuadro(T).expect("encodes"), esperado, "after {j}");
    }
}

#[test]
fn an_out_of_range_depth_is_refused_naming_it_and_changes_nothing() {
    let mut s = servida_sesion();
    for k in [1.5_f64, -0.1] {
        let j = json!({ "Profundidad": k }).to_string();
        let e = rechazada(&mut s, &j, 0.0);
        assert!(
            matches!(e, ErrorPuente::Accion(ErrorAccion::Profundidad(v)) if v.to_bits() == k.to_bits()),
            "{k}: {e:?}"
        );
    }
}

#[test]
fn an_out_of_range_load_is_refused_and_asks_for_nothing() {
    let mut s = servida_sesion();
    let e = rechazada(&mut s, r#"{"Carga": 250}"#, 0.0);
    assert!(
        matches!(e, ErrorPuente::Accion(ErrorAccion::Carga(v)) if v.to_bits() == 250.0_f64.to_bits()),
        "{e:?}"
    );
}

#[test]
fn an_instant_that_is_not_finite_is_refused_and_changes_nothing() {
    let mut s = servida_sesion();
    for ahora in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let e = rechazada(&mut s, r#""Reproducir""#, ahora);
        assert!(
            matches!(e, ErrorPuente::Accion(ErrorAccion::Instante(_))),
            "{ahora}: {e:?}"
        );
    }
}

#[test]
fn unreadable_json_in_a_session_is_refused_and_changes_nothing() {
    let mut s = servida_sesion();
    for j in ["{", r#""Saltar""#, r#"{"Capa": "Hueso"}"#] {
        let e = rechazada(&mut s, j, 0.0);
        assert!(matches!(e, ErrorPuente::Json(_)), "{j}: {e:?}");
    }
}

#[test]
fn an_unparseable_answer_is_refused_and_keeps_the_request_in_flight() {
    let mut s = abierta();
    let (d, _) = servida();
    let e = rechazada(&mut s, &datos_con(1, d, &json!({})), 0.0);
    assert!(matches!(e, ErrorPuente::Respuesta(_)), "{e:?}");
    assert_eq!(s.estado().lugar.pedido, Some(Ficha(1)));
    assert_eq!(hacer(&mut s, &datos(1), 0.0), json!([]));
    assert!(
        s.estado().lugar.vigente.is_some(),
        "the good answer still lands"
    );
}

#[test]
fn reproducir_plays_and_pausar_stops() {
    let mut s = servida_sesion();
    assert!(!s.reproduciendo());
    assert_eq!(hacer(&mut s, r#""Reproducir""#, 1.0), json!([]));
    assert!(s.reproduciendo());
    let t = 1.0 + 0.25 * tempo::REPETICION_S;
    assert_eq!(
        s.profundidad(t).to_bits(),
        tempo::profundidad_en(s.estado(), t).to_bits()
    );
    assert!(
        (s.profundidad(t) - 0.5).abs() < 1e-12,
        "{}",
        s.profundidad(t)
    );
    hacer(&mut s, r#""Pausar""#, t);
    assert!(!s.reproduciendo());
    assert_eq!(
        s.profundidad(t + 5.0).to_bits(),
        s.estado().profundidad.to_bits()
    );
}

#[test]
fn profundidad_at_rest_is_the_state_s_depth() {
    let mut s = servida_sesion();
    hacer(&mut s, r#"{"Profundidad": 0.75}"#, 0.0);
    for t in [0.0, 3.3, T] {
        assert_eq!(s.profundidad(t).to_bits(), 0.75_f64.to_bits());
    }
}

#[test]
fn a_new_load_asks_for_its_range_under_a_new_ficha() {
    let mut s = servida_sesion();
    assert_eq!(
        hacer(&mut s, r#"{"Carga": 140}"#, 0.0),
        json!([pedir_rango(2, "Estandar", 140.0)])
    );
    assert_eq!(
        hacer(&mut s, r#"{"Cuerpo": "Mio"}"#, 0.0),
        json!([pedir_rango(3, "Mio", 140.0)])
    );
}

#[test]
fn a_stale_answer_is_dropped() {
    let mut s = abierta();
    hacer(&mut s, r#"{"Carga": 140}"#, 0.0);
    assert_eq!(s.estado().lugar.pedido, Some(Ficha(2)));
    let antes = s.estado().clone();
    assert_eq!(
        hacer(&mut s, &datos(1), 0.0),
        json!([]),
        "accepted, ignored"
    );
    assert_eq!(s.estado(), &antes, "ficha 1 is stale: nothing changes");
    assert!(s.estado().lugar.vigente.is_none());
    assert_eq!(primitivas(&s, T), 0);
    hacer(&mut s, &datos(2), 0.0);
    assert!(s.estado().lugar.vigente.is_some(), "ficha 2 lands");
}

#[test]
fn a_failed_request_is_recorded_with_its_motivo() {
    let mut s = abierta();
    let j = json!({ "DatosFallidos": { "ficha": 1, "motivo": { "Campo": "bar_kg" } } });
    assert_eq!(hacer(&mut s, &j.to_string(), 0.0), json!([]));
    assert_eq!(
        s.estado().lugar.fallo,
        Some(Motivo::Campo("bar_kg".to_owned()))
    );
    assert_eq!(s.estado().lugar.pedido, None);
}

#[test]
fn every_action_in_a_session_is_aplicar_behind_json() {
    let mut s = servida_sesion();
    let acciones = [
        r#"{"Girar": 0.3}"#,
        r#"{"Capa": "Musculo"}"#,
        r#"{"Capa": "RayosX"}"#,
        r#""Reproducir""#,
        r#""Pausar""#,
        r#""VistaInicial""#,
        r#"{"Profundidad": 0.4}"#,
        r#"{"MedirTiempo": 1.8}"#,
        r#"{"Carga": 60}"#,
        r#"{"Cuerpo": "Mio"}"#,
        r#"{"Cuerpo": "Estandar"}"#,
        r#"{"DatosFallidos": {"ficha": 4, "motivo": "SinConexion"}}"#,
    ];
    for (i, j) in acciones.iter().enumerate() {
        let ahora = 2.0 + f64::from(u32::try_from(i).expect("few actions"));
        let (esperado, efs) = aplicar(s.estado(), leida(j), ahora).expect("aplicar accepts it");
        let escrito = hacer(&mut s, j, ahora);
        assert_eq!(s.estado(), &esperado, "{j}: aplicar's state");
        assert_eq!(escrito, valor(&efectos(&efs)), "{j}: aplicar's effects");
    }
}

// ------------------------------------------------------------------ modo --

#[test]
fn modo_reads_app_and_reel() {
    assert!(matches!(modo("App"), Ok(Modo::App)));
    assert!(matches!(modo("Reel"), Ok(Modo::Reel)));
}

#[test]
fn an_unknown_modo_is_refused_naming_it() {
    for nombre in ["", "app", "Video", "App "] {
        assert!(
            matches!(modo(nombre), Err(ErrorPuente::Modo(ref m)) if m == nombre),
            "{nombre:?}: {:?}",
            modo(nombre)
        );
    }
}
