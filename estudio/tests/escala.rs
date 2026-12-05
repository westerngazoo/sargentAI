//! SPEC-0069 §2.7, §2.8, slice 69-e — the fixed scales and the five colour
//! steps (R-0069 AC16). A moment's step is `|moment| / escala` quantized to
//! [`PASOS`] flat steps, the top one included at the scale; a moment above
//! the scale takes the top step and is marked «fuera de escala», never
//! clipped in silence. The squat's scale is the least multiple of 50 N·m
//! covering every served moment of the bodies the Estudio draws (R-0069
//! AC11's: the standard body, thigh, shank and trunk ±20 %, heights 1.40 m
//! and 2.10 m, and the dorsiflexion ±20 %) at the screen's largest load
//! (`limites::carga_maxima`): a model change that moves the largest moment
//! fails here until a person writes the new number (S-OQ-4).

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

// The scale test computes ranges itself; the squat helpers stay unused here.
#[allow(dead_code)]
mod comun;

use estudio::escala::{escala, fraccion, nivel, Nivel, PASOS};
use estudio::{limites, Respuesta};
use fitai_core::exercise::{find, library, Value};

use comun::{a_json, calcular_a, ALTURA_M};

/// The squat's scale, N·m (owner, 2026-12-03).
const SENTADILLA_NM: f64 = 850.0;

/// The step the scales round up to, N·m (§2.8).
const REDONDEO_NM: f64 = 50.0;

/// The standard dorsiflexion the library uses, degrees (its `body`
/// default, a premise checked against the served value).
const DORSIFLEXION_ESTANDAR: f64 = 38.8;

/// `nivel`'s answer, which must be `paso` and `fuera`.
fn assert_nivel(momento: f64, escala_nm: f64, paso: u8, fuera: bool) {
    assert_eq!(
        nivel(momento, escala_nm),
        Nivel {
            paso,
            fuera_de_escala: fuera
        },
        "{momento} N·m on a {escala_nm} N·m scale"
    );
}

// --------------------------------------------------------------- escala --

#[test]
fn there_are_five_steps() {
    assert_eq!(PASOS, 5);
}

#[test]
fn the_squat_s_scale_is_850_newton_metres() {
    assert_eq!(escala("back_squat"), Some(SENTADILLA_NM));
}

#[test]
fn an_exercise_the_estudio_does_not_draw_has_no_scale() {
    for id in [
        "",
        "front_squat",
        "BACK_SQUAT",
        "back_squat ",
        " back_squat",
        "back-squat",
        "back_squat\0",
    ] {
        assert_eq!(escala(id), None, "{id:?}");
    }
}

#[test]
fn every_exercise_the_screen_offers_a_load_for_has_a_scale_and_no_other() {
    for model in library() {
        let id = model.describe().id;
        assert_eq!(
            limites::carga_maxima(id).is_some(),
            escala(id).is_some(),
            "{id}: a load limit and a scale go together"
        );
    }
}

#[test]
fn the_scale_test_below_covers_every_exercise_the_screen_offers() {
    let ofrecidos: Vec<&str> = library()
        .iter()
        .map(|m| m.describe().id)
        .filter(|id| limites::carga_maxima(id).is_some())
        .collect();
    assert_eq!(
        ofrecidos,
        ["back_squat"],
        "a new exercise on screen needs its bodies in the scale test"
    );
}

// ---------------------------------------------------------------- nivel --

#[test]
fn no_moment_is_the_first_step_in_scale() {
    assert_nivel(0.0, SENTADILLA_NM, 0, false);
    assert_nivel(-0.0, SENTADILLA_NM, 0, false);
}

#[test]
fn each_fifth_of_the_scale_starts_the_next_step() {
    // 170, 340, 510 and 680 N·m on the squat's 850.
    for (borde, paso) in [(170.0, 1), (340.0, 2), (510.0, 3), (680.0, 4)] {
        assert_nivel(borde - 1e-6, SENTADILLA_NM, paso - 1, false);
        assert_nivel(borde, SENTADILLA_NM, paso, false);
        assert_nivel(borde + 1e-6, SENTADILLA_NM, paso, false);
    }
}

#[test]
fn the_scale_itself_is_the_top_step_and_still_in_scale() {
    assert_nivel(SENTADILLA_NM - 1e-6, SENTADILLA_NM, 4, false);
    assert_nivel(SENTADILLA_NM, SENTADILLA_NM, 4, false);
}

#[test]
fn a_moment_above_the_scale_takes_the_top_step_and_is_out_of_scale() {
    for momento in [SENTADILLA_NM + 1e-6, 851.0, 1700.0, 1e12, f64::MAX] {
        assert_nivel(momento, SENTADILLA_NM, 4, true);
    }
}

#[test]
fn a_negative_moment_is_levelled_by_its_size() {
    for momento in [
        0.0, 100.0, 170.0, 339.9, 340.0, 510.0, 680.0, 849.9, 850.0, 851.0, 1e12,
    ] {
        assert_eq!(
            nivel(-momento, SENTADILLA_NM),
            nivel(momento, SENTADILLA_NM),
            "-{momento} N·m against {momento} N·m"
        );
    }
    assert_nivel(-600.0, SENTADILLA_NM, 3, false);
    assert_nivel(-900.0, SENTADILLA_NM, 4, true);
}

#[test]
fn the_steps_are_fifths_of_whatever_scale_is_given() {
    assert_nivel(19.0, 100.0, 0, false);
    assert_nivel(20.0, 100.0, 1, false);
    assert_nivel(99.0, 100.0, 4, false);
    assert_nivel(100.0, 100.0, 4, false);
    assert_nivel(101.0, 100.0, 4, true);
    // The same moment is a lower step on a larger scale.
    assert_nivel(500.0, 500.0, 4, false);
    assert_nivel(500.0, SENTADILLA_NM, 2, false);
}

#[test]
fn no_moment_ever_reaches_a_step_past_the_last() {
    let mut momento = 0.0;
    while momento < 3.0 * SENTADILLA_NM {
        let n = nivel(momento, SENTADILLA_NM);
        assert!(n.paso < PASOS, "{momento} N·m: step {}", n.paso);
        assert_eq!(n.fuera_de_escala, momento > SENTADILLA_NM, "{momento} N·m");
        momento += 0.5;
    }
}

// ---------------------------------------------------- the scale (§2.8) --

/// The served value of the body measure `clave` in `r`.
fn servida(r: &Respuesta, clave: &str) -> f64 {
    r.rango
        .body
        .iter()
        .chain(&r.rango.body_lengths)
        .find(|m| m.key == clave)
        .unwrap_or_else(|| panic!("premise: `{clave}` is served"))
        .value
}

/// The squat at the screen's largest load for a body `altura` m tall with
/// the lifter's `medidas`, served and parsed as the app parses it.
fn sentadilla(altura: f64, medidas: &[(&str, f64)]) -> (String, Respuesta) {
    let model = find("back_squat").expect("the back squat is in the library");
    let carga = limites::carga_maxima("back_squat").expect("the screen offers the squat");
    let (d, r) = calcular_a(model, altura, medidas, &[("bar_kg", Value::Number(carga))]);
    let respuesta = Respuesta::de_json(&a_json(&d), &a_json(&r)).expect("the core's squat parses");
    (format!("{altura} m, {medidas:?}"), respuesta)
}

/// The bodies the Estudio draws (§2.6, §2.8): the standard one; thigh, shank
/// and trunk each 20 % short and long; 1.40 m and 2.10 m tall; the
/// dorsiflexion 20 % less and more.
fn cuerpos() -> Vec<(String, Respuesta)> {
    let estandar = sentadilla(ALTURA_M, &[]);
    let valores = ["thigh", "shank", "trunk", "dorsiflexion_deg"]
        .map(|clave| (clave, servida(&estandar.1, clave)));
    let mut todos = vec![estandar];
    for (clave, valor) in valores {
        for f in [0.8, 1.2] {
            todos.push(sentadilla(ALTURA_M, &[(clave, valor * f)]));
        }
    }
    for altura in [1.40, 2.10] {
        todos.push(sentadilla(altura, &[]));
    }
    todos
}

#[test]
fn the_standard_dorsiflexion_is_the_one_the_scale_was_fixed_with() {
    assert!(
        (servida(&sentadilla(ALTURA_M, &[]).1, "dorsiflexion_deg") - DORSIFLEXION_ESTANDAR).abs()
            < 1e-12,
        "premise: the library's standard dorsiflexion is {DORSIFLEXION_ESTANDAR}°"
    );
}

#[test]
fn the_squat_s_scale_is_the_least_multiple_of_50_covering_every_body_drawn_at_the_largest_load() {
    let escala_nm = escala("back_squat").expect("the squat has a scale");
    let cuerpos = cuerpos();
    assert_eq!(cuerpos.len(), 11, "premise: eleven bodies");
    let mut mayor = (0.0_f64, String::new());
    for (que, r) in &cuerpos {
        assert_eq!(
            r.rango.frames.len(),
            61,
            "premise: {que} serves every frame, so none escapes the scale"
        );
        for (i, f) in r.rango.frames.iter().enumerate() {
            assert!(
                !f.moments.is_empty(),
                "premise: {que}, frame {i} serves moments"
            );
            for m in &f.moments {
                let nm = m.moment.abs();
                assert!(
                    nm <= escala_nm,
                    "{que}, frame {i}, {:?}: {nm} N·m is above the {escala_nm} N·m scale",
                    m.joint
                );
                if nm > mayor.0 {
                    mayor = (nm, format!("{que}, frame {i}, {:?}", m.joint));
                }
            }
        }
    }
    let menor_multiplo = (mayor.0 / REDONDEO_NM).ceil() * REDONDEO_NM;
    assert!(
        escala_nm.to_bits() == menor_multiplo.to_bits(),
        "the largest moment is {} N·m ({}): the scale must be {menor_multiplo} N·m, \
         not {escala_nm} (a person writes it, S-OQ-4)",
        mayor.0,
        mayor.1
    );
}

// -------------------------------------------------------------- fraccion --

#[test]
fn fraccion_runs_from_the_first_step_to_the_top_one() {
    assert_eq!(fraccion(0).to_bits(), 0.0_f64.to_bits());
    assert_eq!(fraccion(PASOS - 1).to_bits(), 1.0_f64.to_bits());
    assert_eq!(fraccion(2).to_bits(), 0.5_f64.to_bits());
    for paso in 1..PASOS {
        assert!(fraccion(paso) > fraccion(paso - 1), "{paso}");
    }
}

#[test]
fn fraccion_of_a_step_past_the_top_is_the_top() {
    assert_eq!(fraccion(PASOS).to_bits(), 1.0_f64.to_bits());
    assert_eq!(fraccion(u8::MAX).to_bits(), 1.0_f64.to_bits());
}
