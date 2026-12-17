//! SPEC-0069 §2.4, slice 69-c — the state and its pure transition (R-0069
//! AC1, AC2): the opening state and its one request; every action's
//! transition; every refused value as a typed error carrying it, never
//! clamped, with nothing else changed; and the requests for data: the body
//! and the load ask for a range under a fresh ficha, the answer to the
//! request in flight fills the place, a stale one is dropped, a failure is
//! shown and keeps the drawn answer. Also `limites` and the camera's initial
//! view.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;
mod servido;

use std::collections::HashSet;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

use estudio::camara::{envolver, vista_inicial};
use estudio::colocacion::colocacion;
use estudio::limites::carga_maxima;
use estudio::tempo::{profundidad_en, CUADROS, REPETICION_S};
use estudio::{
    aplicar, Accion, Cambio, Capa, Cuerpo, Efecto, ErrorAccion, Estado, Ficha, Modo, Motivo,
};
use servido::{abrir, completa, detenida, hacer, rechazada, servir};

/// NaN and both infinities: every `f64` input is tried with each.
const NO_FINITOS: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

/// The squat's initial view, 125°, in radians (R-0069 AC8).
const VISTA_SENTADILLA: f64 = 125.0 * PI / 180.0;

fn cerca(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// The value an error carries, as text.
fn valor(error: &ErrorAccion) -> String {
    match error {
        ErrorAccion::Profundidad(x)
        | ErrorAccion::Tiempo(x)
        | ErrorAccion::Carga(x)
        | ErrorAccion::Giro(x)
        | ErrorAccion::Instante(x) => x.to_string(),
        ErrorAccion::EjercicioDesconocido(id) => id.clone(),
        ErrorAccion::Toque(x, y) => format!("({x}, {y})"),
    }
}

/// The same variant carrying the same value, compared bit for bit so a NaN
/// matches the NaN given.
fn mismo_error(a: &ErrorAccion, b: &ErrorAccion) -> bool {
    match (a, b) {
        (ErrorAccion::Profundidad(x), ErrorAccion::Profundidad(y))
        | (ErrorAccion::Tiempo(x), ErrorAccion::Tiempo(y))
        | (ErrorAccion::Carga(x), ErrorAccion::Carga(y))
        | (ErrorAccion::Giro(x), ErrorAccion::Giro(y))
        | (ErrorAccion::Instante(x), ErrorAccion::Instante(y)) => x.to_bits() == y.to_bits(),
        (ErrorAccion::EjercicioDesconocido(x), ErrorAccion::EjercicioDesconocido(y)) => x == y,
        (ErrorAccion::Toque(x0, y0), ErrorAccion::Toque(x1, y1)) => {
            x0.to_bits() == x1.to_bits() && y0.to_bits() == y1.to_bits()
        }
        _ => false,
    }
}

/// `resultado` is the refusal `esperado`, and its message names the value.
fn assert_rechazo<T: std::fmt::Debug>(resultado: Result<T, ErrorAccion>, esperado: &ErrorAccion) {
    match resultado {
        Err(error) => {
            assert!(
                mismo_error(&error, esperado),
                "want {esperado:?}, got {error:?}"
            );
            assert!(
                error.to_string().contains(&valor(esperado)),
                "the message must name `{}`: {error}",
                valor(esperado)
            );
        }
        Ok(aceptado) => panic!("want {esperado:?}, got Ok({aceptado:?})"),
    }
}

/// `accion` at `ahora` is refused with `esperado`. That nothing changes is
/// structural (`aplicar` takes `&Estado`); the next accepted action starting
/// from the same state is tested below.
fn assert_rechaza(estado: &Estado, accion: Accion, ahora: f64, esperado: &ErrorAccion) {
    assert_rechazo(aplicar(estado, accion, ahora), esperado);
}

/// `accion` at `ahora` is accepted, changes nothing and asks for nothing.
fn assert_sin_cambio(estado: &Estado, accion: Accion, ahora: f64) {
    let nombre = format!("{accion:?}");
    let (nuevo, efectos) = aplicar(estado, accion, ahora)
        .unwrap_or_else(|error| panic!("{nombre} must be accepted: {error}"));
    assert_eq!(nuevo, *estado, "{nombre} must change nothing");
    assert!(efectos.is_empty(), "{nombre} asks for nothing: {efectos:?}");
}

/// Every part of the state but the place and the body is equal: what a new
/// request leaves alone. (The whole state differs by its next ficha.)
fn assert_resto_igual(a: &Estado, b: &Estado) {
    assert_eq!(
        a.profundidad.to_bits(),
        b.profundidad.to_bits(),
        "profundidad"
    );
    assert_eq!(a.reproduciendo, b.reproduciendo, "reproduciendo");
    assert_eq!(a.capa, b.capa, "capa");
    assert_eq!(a.cambio, b.cambio, "cambio");
    assert_eq!(a.azimut.to_bits(), b.azimut.to_bits(), "azimut");
    assert_eq!(
        a.giro_pendiente.to_bits(),
        b.giro_pendiente.to_bits(),
        "giro"
    );
    assert_eq!(a.modo, b.modo, "modo");
    assert_eq!(a.tiempo_subida, b.tiempo_subida, "tiempo_subida");
}

/// The one `PedirRango` in `efectos`.
fn pedido_unico(efectos: &[Efecto]) -> (Ficha, String, Cuerpo, f64, u16) {
    match efectos {
        [Efecto::PedirRango {
            ficha,
            ejercicio,
            cuerpo,
            carga_kg,
            cuadros,
        }] => (*ficha, ejercicio.clone(), *cuerpo, *carga_kg, *cuadros),
        otros => panic!("want exactly one PedirRango, got {otros:?}"),
    }
}

/// The squat served, deep, on the x-ray layer, timed, playing and turned:
/// a state where a new request has something to leave alone.
fn preparado() -> Estado {
    let e = servir(&abrir(), completa(100.0), 0.5);
    let e = hacer(&e, Accion::Profundidad(0.4), 1.0);
    let e = hacer(&e, Accion::Capa(Capa::RayosX), 2.0);
    let e = hacer(&e, Accion::MedirTiempo(1.1), 3.0);
    let e = hacer(&e, Accion::Reproducir, 4.0);
    hacer(&e, Accion::Girar(0.2), 5.0)
}

// ---------------------------------------------------------------------------
// Opening (AC1)
// ---------------------------------------------------------------------------

#[test]
fn the_squat_opens_on_the_standard_body_at_the_top_on_the_skin_facing_its_initial_view() {
    let (e, _) = Estado::nuevo("back_squat", 100.0, Modo::App).expect("the squat opens");
    assert_eq!(e.lugar.ejercicio, "back_squat");
    assert_eq!(e.lugar.carga_kg.to_bits(), 100.0_f64.to_bits());
    assert!(e.lugar.vigente.is_none(), "no answer yet");
    assert!(e.lugar.pedido.is_some(), "its request is in flight");
    assert_eq!(e.lugar.fallo, None);
    assert_eq!(e.cuerpo, Cuerpo::Estandar);
    assert_eq!(e.profundidad.to_bits(), 0.0_f64.to_bits(), "at the top");
    assert_eq!(e.reproduciendo, None, "not playing");
    assert_eq!(e.capa, Capa::Piel);
    assert_eq!(e.cambio, None);
    assert!(cerca(e.azimut, VISTA_SENTADILLA), "125°: {} rad", e.azimut);
    assert_eq!(e.giro_pendiente.to_bits(), 0.0_f64.to_bits());
    assert_eq!(e.modo, Modo::App);
    assert_eq!(e.tiempo_subida, None);
}

#[test]
fn opening_asks_for_one_61_frame_range_under_the_ficha_it_waits_for() {
    let (e, efectos) = Estado::nuevo("back_squat", 100.0, Modo::App).expect("the squat opens");
    let (ficha, ejercicio, cuerpo, carga_kg, cuadros) = pedido_unico(&efectos);
    assert_eq!(Some(ficha), e.lugar.pedido);
    assert_eq!(ejercicio, "back_squat");
    assert_eq!(cuerpo, Cuerpo::Estandar);
    assert_eq!(carga_kg.to_bits(), 100.0_f64.to_bits());
    assert_eq!(cuadros, 61);
    assert_eq!(cuadros, CUADROS);
}

#[test]
fn the_reel_opens_in_reel_mode_and_otherwise_alike() {
    let (app, efectos_app) = Estado::nuevo("back_squat", 60.0, Modo::App).expect("app");
    let (reel, efectos_reel) = Estado::nuevo("back_squat", 60.0, Modo::Reel).expect("reel");
    assert_eq!(reel.modo, Modo::Reel);
    let mut como_app = reel.clone();
    como_app.modo = Modo::App;
    assert_eq!(como_app, app);
    assert_eq!(efectos_reel, efectos_app);
}

#[test]
fn an_exercise_without_a_load_limit_or_an_initial_view_does_not_open() {
    for id in ["", "deadlift", "Back_Squat", "back_squat ", "bench_press"] {
        assert_rechazo(
            Estado::nuevo(id, 100.0, Modo::App),
            &ErrorAccion::EjercicioDesconocido(id.to_owned()),
        );
    }
}

#[test]
fn the_opening_load_may_be_zero_or_the_limit() {
    for kg in [0.0_f64, 200.0] {
        let (e, efectos) = Estado::nuevo("back_squat", kg, Modo::App)
            .unwrap_or_else(|error| panic!("{kg} kg opens: {error}"));
        assert_eq!(e.lugar.carga_kg.to_bits(), kg.to_bits());
        assert_eq!(pedido_unico(&efectos).3.to_bits(), kg.to_bits());
    }
}

#[test]
fn an_opening_load_below_zero_above_the_limit_or_not_finite_is_refused_naming_it() {
    let malas = [
        0.0_f64.next_down(),
        -1.0,
        200.0_f64.next_up(),
        1000.0,
        f64::MAX,
    ];
    for kg in malas.into_iter().chain(NO_FINITOS) {
        assert_rechazo(
            Estado::nuevo("back_squat", kg, Modo::App),
            &ErrorAccion::Carga(kg),
        );
    }
}

// ---------------------------------------------------------------------------
// The instant and refusals in general (AC2)
// ---------------------------------------------------------------------------

/// One of every action, each with a value it would accept.
fn todas_las_acciones(e: &Estado) -> Vec<Accion> {
    let ficha = e.lugar.pedido.expect("premise: a request in flight");
    vec![
        Accion::Girar(0.1),
        Accion::VistaInicial,
        Accion::Capa(Capa::Musculo),
        Accion::Reproducir,
        Accion::Pausar,
        Accion::Profundidad(0.5),
        Accion::MedirTiempo(1.0),
        Accion::Cuerpo(Cuerpo::Mio),
        Accion::Carga(120.0),
        Accion::Datos {
            ficha,
            respuesta: Arc::new(completa(100.0)),
        },
        Accion::DatosFallidos {
            ficha,
            motivo: Motivo::SinConexion,
        },
    ]
}

#[test]
fn every_action_at_an_instant_that_is_not_finite_is_refused_naming_it() {
    let e = abrir();
    for accion in todas_las_acciones(&e) {
        for ahora in NO_FINITOS {
            assert_rechaza(&e, accion.clone(), ahora, &ErrorAccion::Instante(ahora));
        }
    }
}

#[test]
fn every_action_at_a_finite_instant_with_a_good_value_is_accepted() {
    let e = abrir();
    for accion in todas_las_acciones(&e) {
        let resultado = aplicar(&e, accion.clone(), 3.0);
        assert!(resultado.is_ok(), "{accion:?}: {resultado:?}");
    }
}

/// "Every `aplicar` with a non-finite `ahora` → `Instante`": the instant is
/// named even when the action's own value is bad too.
#[test]
fn a_bad_instant_is_named_even_when_the_action_s_value_is_bad_too() {
    let e = abrir();
    for (accion, ahora) in [
        (Accion::Profundidad(2.0), f64::NAN),
        (Accion::MedirTiempo(-1.0), f64::INFINITY),
        (Accion::Carga(-1.0), f64::NEG_INFINITY),
        (Accion::Girar(f64::NAN), f64::NAN),
    ] {
        assert_rechaza(&e, accion, ahora, &ErrorAccion::Instante(ahora));
    }
}

#[test]
fn a_refused_action_changes_nothing_and_the_next_accepted_one_starts_from_the_same_state() {
    let e = preparado();
    let antes = e.clone();
    for accion in [
        Accion::Profundidad(1.5),
        Accion::MedirTiempo(0.0),
        Accion::Carga(250.0),
        Accion::Girar(f64::INFINITY),
    ] {
        assert!(aplicar(&e, accion, 6.0).is_err());
    }
    assert_eq!(e, antes);
    let tras_rechazos = aplicar(&e, Accion::Carga(120.0), 6.0).expect("120 kg");
    let directo = aplicar(&antes, Accion::Carga(120.0), 6.0).expect("120 kg");
    assert_eq!(tras_rechazos, directo, "a refusal consumes no ficha");
}

// ---------------------------------------------------------------------------
// Depth, play, pause, time (AC1, AC2)
// ---------------------------------------------------------------------------

#[test]
fn depth_sets_k_anywhere_in_zero_to_one_both_ends_included() {
    let e = abrir();
    for k in [0.0, f64::MIN_POSITIVE, 0.25, 0.5, 1.0_f64.next_down(), 1.0] {
        let (nuevo, efectos) = aplicar(&e, Accion::Profundidad(k), 1.0).expect("in [0, 1]");
        assert_eq!(
            nuevo.profundidad.to_bits(),
            k.to_bits(),
            "k = {k}, never clamped"
        );
        assert!(efectos.is_empty());
        let mut esperado = e.clone();
        esperado.profundidad = k;
        assert_eq!(nuevo, esperado, "only the depth changes");
    }
}

#[test]
fn depth_outside_zero_to_one_or_not_finite_is_refused_naming_it() {
    let e = abrir();
    let malas = [0.0_f64.next_down(), -0.5, 1.0_f64.next_up(), 1.5, 61.0];
    for k in malas.into_iter().chain(NO_FINITOS) {
        assert_rechaza(
            &e,
            Accion::Profundidad(k),
            1.0,
            &ErrorAccion::Profundidad(k),
        );
    }
}

#[test]
fn depth_stops_playback() {
    let e = hacer(&abrir(), Accion::Reproducir, 1.0);
    assert!(e.reproduciendo.is_some(), "premise: playing");
    let e = hacer(&e, Accion::Profundidad(0.7), 1.3);
    assert_eq!(e.reproduciendo, None);
    assert_eq!(e.profundidad.to_bits(), 0.7_f64.to_bits());
}

#[test]
fn play_from_the_top_starts_the_rep_now() {
    let e = abrir();
    let (nuevo, efectos) = aplicar(&e, Accion::Reproducir, 10.0).expect("play");
    assert!(efectos.is_empty());
    assert_eq!(nuevo.reproduciendo, Some(10.0));
    let mut esperado = e.clone();
    esperado.reproduciendo = Some(10.0);
    assert_eq!(nuevo, esperado, "only playback changes");
}

#[test]
fn play_starts_back_in_time_so_the_rep_continues_from_the_current_depth_on_the_way_down() {
    for k in [0.25, 0.5, 1.0] {
        let e = hacer(&abrir(), Accion::Profundidad(k), 1.0);
        let e = hacer(&e, Accion::Reproducir, 10.0);
        let inicio = e.reproduciendo.expect("playing");
        assert!(
            cerca(inicio, 10.0 - k / 2.0 * REPETICION_S),
            "k = {k}: started at {inicio}"
        );
        assert_eq!(e.profundidad.to_bits(), k.to_bits(), "the depth stays");
    }
}

#[test]
fn play_while_playing_changes_nothing() {
    let e = hacer(&abrir(), Accion::Reproducir, 1.0);
    assert_sin_cambio(&e, Accion::Reproducir, 2.0);
}

#[test]
fn pause_freezes_the_depth_reached_and_stops() {
    let e = hacer(&abrir(), Accion::Reproducir, 0.0);
    let (nuevo, efectos) = aplicar(&e, Accion::Pausar, 0.9).expect("pause");
    assert!(efectos.is_empty());
    assert_eq!(nuevo.reproduciendo, None);
    assert!(
        cerca(nuevo.profundidad, profundidad_en(&e, 0.9)),
        "the depth playback had reached: {}",
        nuevo.profundidad
    );
    assert!(cerca(nuevo.profundidad, 0.75), "0.9 s into the descent");
}

#[test]
fn pause_while_stopped_changes_nothing() {
    let e = hacer(&abrir(), Accion::Profundidad(0.3), 1.0);
    assert_sin_cambio(&e, Accion::Pausar, 2.0);
}

#[test]
fn a_finite_positive_lift_time_is_kept() {
    let e = abrir();
    for t in [f64::MIN_POSITIVE, 0.8, 1.25, 1e6] {
        let (nuevo, efectos) = aplicar(&e, Accion::MedirTiempo(t), 1.0).expect("a time");
        assert!(efectos.is_empty());
        let mut esperado = e.clone();
        esperado.tiempo_subida = Some(t);
        assert_eq!(nuevo, esperado);
    }
}

#[test]
fn a_lift_time_that_is_zero_negative_or_not_finite_is_refused_naming_it() {
    let e = abrir();
    for t in [0.0, -0.0, -f64::MIN_POSITIVE, -1.0]
        .into_iter()
        .chain(NO_FINITOS)
    {
        assert_rechaza(&e, Accion::MedirTiempo(t), 1.0, &ErrorAccion::Tiempo(t));
    }
}

// ---------------------------------------------------------------------------
// Layer, turn, initial view (AC1, AC2, AC8)
// ---------------------------------------------------------------------------

#[test]
fn a_new_layer_records_the_change_from_the_old_one_at_its_instant() {
    let e = abrir();
    let (nuevo, efectos) = aplicar(&e, Accion::Capa(Capa::Musculo), 4.0).expect("muscle");
    assert!(efectos.is_empty());
    let mut esperado = e.clone();
    esperado.capa = Capa::Musculo;
    esperado.cambio = Some(Cambio {
        desde: Capa::Piel,
        en: 4.0,
    });
    assert_eq!(nuevo, esperado);

    let otra = hacer(&nuevo, Accion::Capa(Capa::RayosX), 7.0);
    assert_eq!(otra.capa, Capa::RayosX);
    assert_eq!(
        otra.cambio,
        Some(Cambio {
            desde: Capa::Musculo,
            en: 7.0
        })
    );
    let vuelta = hacer(&otra, Accion::Capa(Capa::Piel), 9.0);
    assert_eq!(vuelta.capa, Capa::Piel);
    assert_eq!(
        vuelta.cambio,
        Some(Cambio {
            desde: Capa::RayosX,
            en: 9.0
        })
    );
}

#[test]
fn the_same_layer_changes_nothing_not_even_the_last_change() {
    assert_sin_cambio(&abrir(), Accion::Capa(Capa::Piel), 1.0);
    let e = hacer(&abrir(), Accion::Capa(Capa::Musculo), 1.0);
    assert_sin_cambio(&e, Accion::Capa(Capa::Musculo), 5.0);
}

#[test]
fn a_turn_adds_to_the_azimuth_wrapped_into_one_circle() {
    let e = abrir();
    let (nuevo, efectos) = aplicar(&e, Accion::Girar(0.5), 1.0).expect("a turn");
    assert!(efectos.is_empty());
    assert!(cerca(nuevo.azimut, VISTA_SENTADILLA + 0.5));
    assert_eq!(nuevo.giro_pendiente.to_bits(), 0.0_f64.to_bits());

    let pasado = hacer(&e, Accion::Girar(250.0_f64.to_radians()), 1.0);
    assert!(
        cerca(
            pasado.azimut,
            VISTA_SENTADILLA + 250.0_f64.to_radians() - TAU
        ),
        "past 360° it wraps: {}",
        pasado.azimut
    );
    let atras = hacer(&e, Accion::Girar(-3.0), 1.0);
    assert!(
        cerca(atras.azimut, VISTA_SENTADILLA - 3.0 + TAU),
        "below 0° it wraps: {}",
        atras.azimut
    );
    let vueltas = hacer(&e, Accion::Girar(-5.0 * TAU), 1.0);
    assert!(
        cerca(vueltas.azimut, VISTA_SENTADILLA),
        "full turns: {}",
        vueltas.azimut
    );
    let nada = hacer(&e, Accion::Girar(0.0), 1.0);
    assert_eq!(nada, e, "a zero turn");
}

#[test]
fn a_turn_that_is_not_finite_is_refused_naming_it() {
    let e = abrir();
    for d in NO_FINITOS {
        assert_rechaza(&e, Accion::Girar(d), 1.0, &ErrorAccion::Giro(d));
    }
}

#[test]
fn the_initial_view_restores_the_exercise_s_azimuth() {
    let e = hacer(&abrir(), Accion::Girar(1.0), 1.0);
    let (nuevo, efectos) = aplicar(&e, Accion::VistaInicial, 2.0).expect("initial view");
    assert!(efectos.is_empty());
    assert!(cerca(nuevo.azimut, VISTA_SENTADILLA));
    assert_eq!(nuevo.giro_pendiente.to_bits(), 0.0_f64.to_bits());
}

// ---------------------------------------------------------------------------
// Requests for data: body and load (SPEC-0069 §2.4)
// ---------------------------------------------------------------------------

#[test]
fn changing_the_body_asks_for_a_range_under_a_new_ficha_and_keeps_drawing_the_answer() {
    let e = preparado();
    let (nuevo, efectos) = aplicar(&e, Accion::Cuerpo(Cuerpo::Mio), 6.0).expect("my body");
    let (ficha, ejercicio, cuerpo, carga_kg, cuadros) = pedido_unico(&efectos);
    assert_ne!(Some(ficha), e.lugar.pedido, "a new ficha");
    assert_eq!(nuevo.lugar.pedido, Some(ficha));
    assert_eq!(
        (ejercicio.as_str(), cuerpo, carga_kg.to_bits(), cuadros),
        ("back_squat", Cuerpo::Mio, 100.0_f64.to_bits(), 61)
    );
    assert_eq!(nuevo.cuerpo, Cuerpo::Mio);
    assert_eq!(
        nuevo.lugar.vigente, e.lugar.vigente,
        "the drawn answer stays"
    );
    assert_eq!(nuevo.lugar.carga_kg.to_bits(), e.lugar.carga_kg.to_bits());
    assert_eq!(nuevo.lugar.ejercicio, e.lugar.ejercicio);
    assert_resto_igual(&nuevo, &e);

    let (atras, efectos) = aplicar(&nuevo, Accion::Cuerpo(Cuerpo::Estandar), 7.0).expect("back");
    let (otra, _, cuerpo, _, _) = pedido_unico(&efectos);
    assert_eq!(cuerpo, Cuerpo::Estandar);
    assert_eq!(atras.cuerpo, Cuerpo::Estandar);
    assert_ne!(otra, ficha);
}

#[test]
fn the_same_body_asks_for_nothing() {
    assert_sin_cambio(&abrir(), Accion::Cuerpo(Cuerpo::Estandar), 1.0);
    assert_sin_cambio(&preparado(), Accion::Cuerpo(Cuerpo::Estandar), 6.0);
}

#[test]
fn changing_the_load_asks_for_a_range_under_a_new_ficha_and_keeps_drawing_the_answer() {
    let e = preparado();
    let (nuevo, efectos) = aplicar(&e, Accion::Carga(140.0), 6.0).expect("140 kg");
    let (ficha, ejercicio, cuerpo, carga_kg, cuadros) = pedido_unico(&efectos);
    assert_ne!(Some(ficha), e.lugar.pedido, "a new ficha");
    assert_eq!(nuevo.lugar.pedido, Some(ficha));
    assert_eq!(
        (ejercicio.as_str(), cuerpo, carga_kg.to_bits(), cuadros),
        ("back_squat", Cuerpo::Estandar, 140.0_f64.to_bits(), 61)
    );
    assert_eq!(nuevo.lugar.carga_kg.to_bits(), 140.0_f64.to_bits());
    assert_eq!(
        nuevo.lugar.vigente, e.lugar.vigente,
        "the drawn answer stays"
    );
    assert_eq!(nuevo.lugar.ejercicio, e.lugar.ejercicio);
    assert_eq!(nuevo.cuerpo, e.cuerpo);
    assert_resto_igual(&nuevo, &e);
}

#[test]
fn the_load_may_be_zero_or_the_limit() {
    let e = abrir();
    for kg in [0.0_f64, 200.0] {
        let (nuevo, efectos) = aplicar(&e, Accion::Carga(kg), 1.0).expect("in range");
        assert_eq!(
            nuevo.lugar.carga_kg.to_bits(),
            kg.to_bits(),
            "never clamped"
        );
        assert_eq!(pedido_unico(&efectos).3.to_bits(), kg.to_bits());
    }
}

#[test]
fn the_same_load_asks_for_nothing() {
    assert_sin_cambio(&abrir(), Accion::Carga(100.0), 1.0);
    assert_sin_cambio(&preparado(), Accion::Carga(100.0), 6.0);
}

#[test]
fn a_load_below_zero_above_the_limit_or_not_finite_is_refused_naming_it() {
    let e = preparado();
    let malas = [
        0.0_f64.next_down(),
        -20.0,
        200.0_f64.next_up(),
        1000.0,
        f64::MAX,
    ];
    for kg in malas.into_iter().chain(NO_FINITOS) {
        assert_rechaza(&e, Accion::Carga(kg), 6.0, &ErrorAccion::Carga(kg));
    }
}

#[test]
fn every_request_gets_a_ficha_no_earlier_request_had() {
    let (mut e, efectos) = Estado::nuevo("back_squat", 100.0, Modo::App).expect("opens");
    let mut fichas = vec![pedido_unico(&efectos).0];
    let pasos = [
        Accion::Carga(120.0),
        Accion::Carga(100.0),
        Accion::Cuerpo(Cuerpo::Mio),
        Accion::Carga(120.0),
        Accion::Cuerpo(Cuerpo::Estandar),
        Accion::Carga(100.0),
    ];
    let mut ahora = 0.0;
    for (i, accion) in pasos.into_iter().enumerate() {
        ahora += 1.0;
        let (nuevo, efectos) = aplicar(&e, accion, ahora).expect("accepted");
        fichas.push(pedido_unico(&efectos).0);
        e = nuevo;
        if i == 2 {
            // An answer and a failure on the way do not reuse a ficha either.
            e = servir(&e, completa(120.0), ahora + 0.5);
        }
        if i == 4 {
            let ficha = e.lugar.pedido.expect("in flight");
            e = hacer(
                &e,
                Accion::DatosFallidos {
                    ficha,
                    motivo: Motivo::Ilegible,
                },
                ahora + 0.5,
            );
        }
    }
    let distintas: HashSet<u64> = fichas.iter().map(|f| f.0).collect();
    assert_eq!(distintas.len(), fichas.len(), "repeated: {fichas:?}");
}

// ---------------------------------------------------------------------------
// Answers: `Datos` and `DatosFallidos` (SPEC-0069 §2.4)
// ---------------------------------------------------------------------------

#[test]
fn the_answer_to_the_request_in_flight_fills_the_place() {
    let e = abrir();
    let ficha = e.lugar.pedido.expect("in flight");
    let respuesta = completa(100.0);
    let (nuevo, efectos) = aplicar(
        &e,
        Accion::Datos {
            ficha,
            respuesta: Arc::new(respuesta.clone()),
        },
        1.0,
    )
    .expect("the answer");
    assert!(efectos.is_empty());
    let mut esperado = e.clone();
    // Its place is computed once, here (SPEC-0069 §2.10, 69-f3).
    esperado.lugar.colocada = Some(colocacion(&respuesta.rango));
    esperado.lugar.vigente = Some(Arc::new(respuesta));
    esperado.lugar.pedido = None;
    esperado.lugar.fallo = None;
    assert_eq!(nuevo, esperado);
}

#[test]
fn a_stopped_or_a_rejected_answer_is_drawn_as_served() {
    for respuesta in [detenida(), rechazada()] {
        let e = servir(&abrir(), respuesta.clone(), 1.0);
        assert_eq!(e.lugar.vigente.as_deref(), Some(&respuesta));
        assert_eq!(e.lugar.pedido, None);
    }
}

#[test]
fn a_slow_answer_for_an_earlier_load_arriving_last_is_dropped() {
    let e = abrir();
    let (e, efectos) = aplicar(&e, Accion::Carga(120.0), 1.0).expect("120 kg");
    let ficha_120 = pedido_unico(&efectos).0;
    let (e, efectos) = aplicar(&e, Accion::Carga(140.0), 1.1).expect("140 kg");
    let ficha_140 = pedido_unico(&efectos).0;

    let con_140 = completa(140.0);
    let e = hacer(
        &e,
        Accion::Datos {
            ficha: ficha_140,
            respuesta: Arc::new(con_140.clone()),
        },
        2.0,
    );
    assert_eq!(e.lugar.vigente.as_deref(), Some(&con_140));

    assert_sin_cambio(
        &e,
        Accion::Datos {
            ficha: ficha_120,
            respuesta: Arc::new(completa(120.0)),
        },
        3.0,
    );
}

#[test]
fn a_stale_answer_arriving_while_the_newer_request_is_in_flight_is_dropped() {
    let e = servir(&abrir(), completa(100.0), 0.5);
    let (e, efectos) = aplicar(&e, Accion::Carga(120.0), 1.0).expect("120 kg");
    let ficha_120 = pedido_unico(&efectos).0;
    let e = hacer(&e, Accion::Carga(140.0), 1.1);
    assert_sin_cambio(
        &e,
        Accion::Datos {
            ficha: ficha_120,
            respuesta: Arc::new(completa(120.0)),
        },
        2.0,
    );
}

#[test]
fn an_answer_with_nothing_in_flight_or_a_ficha_never_issued_is_dropped() {
    let e = abrir();
    let ficha = e.lugar.pedido.expect("in flight");
    let servido = servir(&e, completa(100.0), 1.0);
    assert_sin_cambio(
        &servido,
        Accion::Datos {
            ficha,
            respuesta: Arc::new(completa(0.0)),
        },
        2.0,
    );
    assert_sin_cambio(
        &e,
        Accion::Datos {
            ficha: Ficha(ficha.0.wrapping_add(1)),
            respuesta: Arc::new(completa(0.0)),
        },
        2.0,
    );
}

#[test]
fn a_failure_of_the_request_in_flight_shows_its_reason_and_keeps_the_drawn_answer() {
    let motivos = [
        Motivo::SinConexion,
        Motivo::Campo("bar_kg".to_owned()),
        Motivo::Ilegible,
    ];
    let servido = servir(&abrir(), completa(100.0), 0.5);
    let (e, efectos) = aplicar(&servido, Accion::Carga(120.0), 1.0).expect("120 kg");
    let ficha = pedido_unico(&efectos).0;
    for motivo in motivos {
        let (nuevo, efectos) = aplicar(
            &e,
            Accion::DatosFallidos {
                ficha,
                motivo: motivo.clone(),
            },
            2.0,
        )
        .expect("a failure");
        assert!(efectos.is_empty());
        let mut esperado = e.clone();
        esperado.lugar.pedido = None;
        esperado.lugar.fallo = Some(motivo);
        assert_eq!(nuevo, esperado, "vigente kept, the reason shown");
    }
}

#[test]
fn a_failure_before_any_answer_leaves_the_place_empty_with_its_reason() {
    let e = abrir();
    let ficha = e.lugar.pedido.expect("in flight");
    let e = hacer(
        &e,
        Accion::DatosFallidos {
            ficha,
            motivo: Motivo::SinConexion,
        },
        1.0,
    );
    assert!(e.lugar.vigente.is_none());
    assert_eq!(e.lugar.pedido, None);
    assert_eq!(e.lugar.fallo, Some(Motivo::SinConexion));
}

#[test]
fn a_stale_failure_or_one_with_nothing_in_flight_is_dropped() {
    let e = abrir();
    let ficha_inicial = e.lugar.pedido.expect("in flight");
    let e = hacer(&e, Accion::Carga(120.0), 1.0);
    let fallo_viejo = Accion::DatosFallidos {
        ficha: ficha_inicial,
        motivo: Motivo::SinConexion,
    };
    assert_sin_cambio(&e, fallo_viejo.clone(), 2.0);
    let servido = servir(&e, completa(120.0), 3.0);
    assert_sin_cambio(&servido, fallo_viejo, 4.0);
}

#[test]
fn a_new_request_clears_the_failure_and_an_answer_after_a_failure_is_drawn() {
    let e = servir(&abrir(), completa(100.0), 0.5);
    let (e, efectos) = aplicar(&e, Accion::Carga(120.0), 1.0).expect("120 kg");
    let ficha = pedido_unico(&efectos).0;
    let fallido = hacer(
        &e,
        Accion::DatosFallidos {
            ficha,
            motivo: Motivo::Campo("bar_kg".to_owned()),
        },
        2.0,
    );
    assert!(fallido.lugar.fallo.is_some(), "premise: failed");

    for accion in [Accion::Carga(130.0), Accion::Cuerpo(Cuerpo::Mio)] {
        let (nuevo, efectos) = aplicar(&fallido, accion.clone(), 3.0).expect("a new request");
        assert_eq!(nuevo.lugar.fallo, None, "{accion:?} clears the failure");
        assert_eq!(nuevo.lugar.pedido, Some(pedido_unico(&efectos).0));
        assert_eq!(nuevo.lugar.vigente, fallido.lugar.vigente);
    }

    let reintento = hacer(&fallido, Accion::Carga(130.0), 3.0);
    let con_130 = completa(130.0);
    let servido = servir(&reintento, con_130.clone(), 4.0);
    assert_eq!(servido.lugar.vigente.as_deref(), Some(&con_130));
    assert_eq!(servido.lugar.fallo, None);
    assert_eq!(servido.lugar.pedido, None);
}

// ---------------------------------------------------------------------------
// limites and the camera's initial view (AC8, AC16; SPEC-0069 §2.8, §2.10)
// ---------------------------------------------------------------------------

#[test]
fn the_squat_s_load_limit_is_200_kg_and_its_initial_view_125_degrees() {
    assert_eq!(carga_maxima("back_squat"), Some(200.0));
    let vista = vista_inicial("back_squat").expect("the squat has one");
    assert!(cerca(vista, VISTA_SENTADILLA), "{vista} rad");
    assert!((0.0..TAU).contains(&vista));
    assert!(cerca(envolver(vista), vista));
}

#[test]
fn an_unknown_exercise_has_no_load_limit_and_no_initial_view() {
    for id in ["", "deadlift", "Back_Squat", "back_squat ", "bench_press"] {
        assert_eq!(carga_maxima(id), None, "{id:?}");
        assert_eq!(vista_inicial(id), None, "{id:?}");
    }
}
