//! SPEC-0069 §2.6, slice 69-d — the figure fitted to the served body and
//! posed on the served frames. The fit takes every length from the range's
//! `body_lengths` by §2.6's table (R-0069 AC10); the drawn hip, knee, ankle
//! and shoulder lie on the served points to 1e-9 m and the grip within
//! 0.02 m of the served bar, for the standard body and for thigh, shank and
//! trunk each 20 % short and long, at every served frame (AC11); a length
//! `motoreel-humano` refuses, a missing length and a missing point are typed
//! refusals naming the field, never a bent or a standard figure (AC12).
//!
//! The rig's segments name their joints (`motoreel-humano` `Sagital::
//! articulacion`, `docs/human-figure.md` §4): `thigh_*` the hip, `shin_*` the
//! knee, `foot_*` the ankle, `upper_arm_*` the shoulder. A served point
//! `(forward, up)` is the world's `(z, y)`.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;

use estudio::ajuste::{ajuste, ErrorFigura};
use estudio::pose::posada;
use estudio::{Rango, Respuesta};
use motoreel_humano::{Ajuste, Lado, Sagital};
use serde_json::Value;

use comun::{a_json, sentadilla, sentadilla_a, sentadilla_rechazada};

/// The bar on the squat: a loaded squat serves a `bar` point to grip.
const CARGA_KG: f64 = 100.0;

/// The joints' tolerance (R-0069 AC11, `human-figure.md` §4).
const JUNTA_M: f64 = 1e-9;

/// The grip's tolerance (R-0069 AC11, `human-figure.md` §4).
const AGARRE_M: f64 = 0.02;

/// Every length §2.6's table reads.
const LARGOS: [&str; 7] = [
    "thigh",
    "shank",
    "trunk",
    "upper_arm",
    "forearm",
    "ankle_height",
    "wrist_to_grip",
];

/// Every point a squat frame's pose reads.
/// The points a pose cannot do without. `bar` is not one: no bar is served
/// without a load, and the arms then reach forward.
const PUNTOS: [&str; 4] = ["ankle", "knee", "hip", "shoulder"];

/// The squat at [`CARGA_KG`] for the 1.75 m body with the lifter's
/// `medidas`, as served and parsed.
fn respuesta(medidas: &[(&str, f64)]) -> Respuesta {
    let (d, r) = sentadilla(CARGA_KG, medidas);
    Respuesta::de_json(&a_json(&d), &a_json(&r)).expect("the core's squat parses")
}

/// The standard body's squat with its served range changed by `cambio`
/// before it is parsed: what a server answering otherwise would send.
fn mutada(cambio: impl FnOnce(&mut Value)) -> Respuesta {
    let (d, r) = sentadilla(CARGA_KG, &[]);
    let mut rango: Value = serde_json::from_str(&a_json(&r)).expect("the core's JSON");
    cambio(&mut rango);
    Respuesta::de_json(&a_json(&d), &rango.to_string()).expect("the changed squat still parses")
}

/// `rango`'s `body_lengths` entry for `clave`, mutably.
fn entrada<'a>(rango: &'a mut Value, clave: &str) -> &'a mut Value {
    rango["body_lengths"]
        .as_array_mut()
        .expect("body_lengths is an array")
        .iter_mut()
        .find(|m| m["key"] == clave)
        .unwrap_or_else(|| panic!("premise: `{clave}` is served"))
}

/// The served length `clave`, m.
fn largo(r: &Rango, clave: &str) -> f64 {
    r.body_lengths
        .iter()
        .find(|m| m.key == clave)
        .unwrap_or_else(|| panic!("premise: `{clave}` is served"))
        .value
}

/// The served point `nombre` of frame `i`, `(forward, up)`.
fn punto(r: &Rango, i: usize, nombre: &str) -> (f64, f64) {
    let p = r.frames[i]
        .points
        .iter()
        .find(|p| p.name == nombre)
        .unwrap_or_else(|| panic!("premise: frame {i} serves `{nombre}`"))
        .at;
    (p.x, p.y)
}

/// The standard body's served thigh, shank and trunk.
fn estandar() -> [(&'static str, f64); 3] {
    let r = respuesta(&[]).rango;
    ["thigh", "shank", "trunk"].map(|k| (k, largo(&r, k)))
}

/// The bodies of R-0069 AC11: the standard one, and each of thigh, shank
/// and trunk measured 20 % short and 20 % long, the rest from the table.
fn cuerpos() -> Vec<(String, Vec<(&'static str, f64)>)> {
    let mut todos = vec![("standard".to_owned(), Vec::new())];
    for (clave, valor) in estandar() {
        for f in [0.8, 1.2] {
            todos.push((format!("{clave} x{f}"), vec![(clave, valor * f)]));
        }
    }
    todos
}

/// The fit of `r`, which must be accepted.
fn ajustado(r: &Rango, que: &str) -> Ajuste {
    ajuste(r).unwrap_or_else(|e| panic!("{que}: the served body must fit: {e}"))
}

/// Frame `i` of `r` posed, which must be accepted.
fn posado(r: &Rango, a: &Ajuste, i: usize, encima: bool, que: &str) -> Sagital {
    posada(r, a, i, encima).unwrap_or_else(|e| panic!("{que}, frame {i}: must pose: {e}"))
}

/// The drawn joint of `seg`, `(z, y)`.
fn junta(s: &Sagital, seg: &str) -> (f64, f64) {
    let w = s
        .articulacion(seg)
        .unwrap_or_else(|| panic!("the rig has `{seg}`"));
    (w[2], w[1])
}

fn lejos(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn assert_cerca(got: f64, want: f64, tol: f64, que: &str) {
    assert!(
        (got - want).abs() <= tol,
        "{que}: want {want}, got {got} (tolerance {tol})"
    );
}

// ---------------------------------------------------------------- AC11 --

#[test]
fn the_drawn_hip_knee_ankle_and_shoulder_lie_on_the_served_points_for_every_body_and_frame() {
    for (que, medidas) in cuerpos() {
        let r = respuesta(&medidas).rango;
        assert!(!r.frames.is_empty(), "{que}: premise: frames are served");
        let a = ajustado(&r, &que);
        for i in 0..r.frames.len() {
            let s = posado(&r, &a, i, false, &que);
            for (seg, nombre) in [
                ("thigh_l", "hip"),
                ("shin_l", "knee"),
                ("foot_l", "ankle"),
                ("upper_arm_l", "shoulder"),
            ] {
                let (got, want) = (junta(&s, seg), punto(&r, i, nombre));
                assert!(
                    lejos(got, want) <= JUNTA_M,
                    "{que}, frame {i}: {seg} at {got:?}, served {nombre} at {want:?}"
                );
            }
        }
    }
}

#[test]
fn both_legs_are_drawn_on_the_same_served_points() {
    for (que, medidas) in cuerpos() {
        let r = respuesta(&medidas).rango;
        let a = ajustado(&r, &que);
        for i in 0..r.frames.len() {
            let s = posado(&r, &a, i, false, &que);
            for seg in ["thigh", "shin", "foot"] {
                let (izquierda, derecha) = (
                    junta(&s, &format!("{seg}_l")),
                    junta(&s, &format!("{seg}_r")),
                );
                assert!(
                    lejos(izquierda, derecha) <= JUNTA_M,
                    "{que}, frame {i}: {seg}_l at {izquierda:?}, {seg}_r at {derecha:?}"
                );
            }
        }
    }
}

#[test]
fn both_hands_grip_the_served_bar_within_two_centimetres() {
    for (que, medidas) in cuerpos() {
        let r = respuesta(&medidas).rango;
        let a = ajustado(&r, &que);
        for i in 0..r.frames.len() {
            let s = posado(&r, &a, i, false, &que);
            let barra = punto(&r, i, "bar");
            for lado in [Lado::Izquierdo, Lado::Derecho] {
                let g = s.agarre(lado);
                let got = (g[2], g[1]);
                assert!(
                    lejos(got, barra) <= AGARRE_M,
                    "{que}, frame {i}: {lado:?} grip at {got:?}, served bar at {barra:?}"
                );
            }
        }
    }
}

#[test]
fn the_pelvis_order_does_not_move_a_joint() {
    let r = respuesta(&[]).rango;
    let a = ajustado(&r, "standard");
    for i in [0, r.frames.len() / 2, r.frames.len() - 1] {
        let (abajo, encima) = (
            posado(&r, &a, i, false, "standard"),
            posado(&r, &a, i, true, "standard"),
        );
        for seg in [
            "thigh_l",
            "shin_l",
            "foot_l",
            "upper_arm_l",
            "thigh_r",
            "upper_arm_r",
        ] {
            assert_eq!(
                abajo.articulacion(seg),
                encima.articulacion(seg),
                "frame {i}: {seg}"
            );
        }
        let (sin, con) = (
            abajo.agarre(Lado::Izquierdo),
            encima.agarre(Lado::Izquierdo),
        );
        assert!(
            sin.iter().zip(con).all(|(u, v)| u.to_bits() == v.to_bits()),
            "frame {i}: the grip"
        );
    }
}

// ---------------------------------------------------------------- AC10 --

#[test]
fn the_fit_takes_every_length_from_the_served_body_lengths() {
    for (que, medidas) in cuerpos() {
        let r = respuesta(&medidas).rango;
        let a = ajustado(&r, &que);
        let servido = |k| largo(&r, k);
        let piernas = a.medidas().expect("stage 3 is fitted");
        assert_cerca(
            piernas.muslo(),
            servido("thigh"),
            1e-12,
            &format!("{que}: muslo"),
        );
        assert_cerca(
            piernas.espinilla(),
            servido("shank"),
            1e-12,
            &format!("{que}: espinilla"),
        );
        assert_cerca(
            piernas.tobillo(),
            servido("ankle_height"),
            1e-12,
            &format!("{que}: tobillo"),
        );
        let tramos = a.tramos().expect("stage 2 is fitted");
        assert_cerca(
            tramos.brazo(),
            servido("upper_arm"),
            1e-12,
            &format!("{que}: brazo"),
        );
        assert_cerca(
            tramos.antebrazo(),
            servido("forearm") + servido("wrist_to_grip"),
            1e-12,
            &format!("{que}: antebrazo"),
        );
        let base = a.base();
        assert_cerca(
            base.alto_hombro(),
            servido("ankle_height") + servido("shank") + servido("thigh") + servido("trunk"),
            1e-12,
            &format!("{que}: alto_hombro"),
        );
        assert_cerca(
            base.hombro_agarre(),
            tramos.brazo() + tramos.antebrazo(),
            1e-12,
            &format!("{que}: hombro_agarre"),
        );
    }
}

#[test]
fn the_fitted_trunk_with_the_shoulder_s_offset_is_the_served_trunk() {
    for (que, medidas) in cuerpos() {
        let r = respuesta(&medidas).rango;
        let a = ajustado(&r, &que);
        let tronco = a.medidas().expect("stage 3 is fitted").tronco();
        let dz =
            a.junta("upper_arm_l").expect("a shoulder")[2] - a.junta("thigh_l").expect("a hip")[2];
        assert!(
            dz > 0.0,
            "{que}: premise: the shoulder rests ahead of the hip"
        );
        assert!(
            tronco < largo(&r, "trunk"),
            "{que}: tronco is the vertical part"
        );
        assert_cerca(tronco.hypot(dz), largo(&r, "trunk"), JUNTA_M, &que);
    }
}

#[test]
fn the_drawn_hip_to_shoulder_distance_is_the_served_trunk_at_every_frame() {
    for (que, medidas) in cuerpos() {
        let r = respuesta(&medidas).rango;
        let a = ajustado(&r, &que);
        for i in 0..r.frames.len() {
            let s = posado(&r, &a, i, false, &que);
            assert_cerca(
                lejos(junta(&s, "thigh_l"), junta(&s, "upper_arm_l")),
                largo(&r, "trunk"),
                JUNTA_M,
                &format!("{que}, frame {i}"),
            );
        }
    }
}

#[test]
fn a_measured_length_changes_the_fit_and_the_others_stay_the_table_s() {
    let (estandar, largo_muslo) = (respuesta(&[]).rango, respuesta(&[("thigh", 0.5)]).rango);
    let (a, b) = (
        ajustado(&estandar, "standard").medidas().expect("stage 3"),
        ajustado(&largo_muslo, "thigh 0.5")
            .medidas()
            .expect("stage 3"),
    );
    assert_cerca(b.muslo(), 0.5, 1e-12, "the measured thigh");
    assert_cerca(b.espinilla(), a.espinilla(), 1e-12, "the table's shank");
    assert_cerca(b.tobillo(), a.tobillo(), 1e-12, "the table's ankle height");
}

#[test]
fn a_rejected_range_still_fits_its_body_but_has_no_frame_to_pose() {
    let (d, r) = sentadilla_rechazada();
    let r = Respuesta::de_json(&a_json(&d), &a_json(&r))
        .expect("the rejected squat parses")
        .rango;
    assert!(r.frames.is_empty(), "premise: no frames");
    let a = ajustado(&r, "rejected");
    assert_eq!(
        posada(&r, &a, 0, false).err(),
        Some(ErrorFigura::Falta {
            clave: "frame".to_owned()
        })
    );
}

// ------------------------------------------------- AC12 (adversarial) --

#[test]
fn a_length_motoreel_refuses_is_a_refusal_naming_fitai_s_key() {
    let e = respuesta(&[]).rango;
    let l = |k| largo(&e, k);
    // Each case is chosen so the §2.6 order (Base, then the arm, then the
    // legs and trunk) reaches the named field first: the base's two sums
    // stay within 0.5x–2x of the figure's own.
    let casos: Vec<(&str, f64, &str)> = vec![
        ("thigh", 0.3 * l("thigh"), "thigh"),
        ("thigh", 3.0 * l("thigh"), "thigh"),
        ("thigh", 0.0, "thigh"),
        ("shank", 0.3 * l("shank"), "shank"),
        ("shank", -0.05, "shank"),
        ("trunk", 0.3 * l("trunk"), "trunk"),
        ("ankle_height", 0.3 * l("ankle_height"), "ankle_height"),
        ("ankle_height", 3.0 * l("ankle_height"), "ankle_height"),
        ("upper_arm", 0.2 * l("upper_arm"), "upper_arm"),
        ("forearm", 0.0, "forearm"),
    ];
    for (clave, valor, campo) in casos {
        let r = mutada(|r| entrada(r, clave)["value"] = valor.into()).rango;
        let error = ajuste(&r).expect_err(&format!("{clave} = {valor} must be refused"));
        assert_eq!(
            error,
            ErrorFigura::Medida {
                campo: campo.to_owned()
            },
            "{clave} = {valor}"
        );
        assert!(
            error.to_string().contains(campo),
            "{clave} = {valor}: «{error}» must name `{campo}`"
        );
    }
}

#[test]
fn a_served_length_that_is_not_positive_is_refused_by_its_own_key() {
    for clave in LARGOS {
        for valor in [0.0, -0.4] {
            let r = mutada(|r| entrada(r, clave)["value"] = valor.into()).rango;
            assert_eq!(
                ajuste(&r),
                Err(ErrorFigura::Medida {
                    campo: clave.to_owned()
                }),
                "{clave} = {valor}"
            );
        }
    }
}

#[test]
fn a_negative_trunk_is_refused_even_when_the_sums_still_fit() {
    // Long legs keep the shoulder's height within the figure's range, and a
    // square root would turn −0.4 into a trunk the figure accepts.
    let r = mutada(|r| {
        for (clave, valor) in [
            ("thigh", 0.8),
            ("shank", 0.85),
            ("ankle_height", 0.1),
            ("trunk", -0.4),
        ] {
            entrada(r, clave)["value"] = valor.into();
        }
    })
    .rango;
    assert_eq!(
        ajuste(&r),
        Err(ErrorFigura::Medida {
            campo: "trunk".to_owned()
        })
    );
}

#[test]
fn the_drawn_joints_lie_on_the_served_points_at_the_height_extremes() {
    for altura in [1.40, 2.10] {
        let (descripcion, servido) = sentadilla_a(altura, CARGA_KG);
        let rango = Respuesta::de_json(&a_json(&descripcion), &a_json(&servido))
            .expect("the core's squat parses")
            .rango;
        let que = format!("{altura} m");
        let fit = ajustado(&rango, &que);
        for cuadro in 0..rango.frames.len() {
            let figura = posado(&rango, &fit, cuadro, false, &que);
            for (seg, nombre) in [
                ("thigh_l", "hip"),
                ("shin_l", "knee"),
                ("foot_l", "ankle"),
                ("upper_arm_l", "shoulder"),
            ] {
                let junta = figura.articulacion(seg).expect("the rig has the segment");
                let (adelante, arriba) = punto(&rango, cuadro, nombre);
                assert!(
                    (junta[2] - adelante).abs() <= JUNTA_M && (junta[1] - arriba).abs() <= JUNTA_M,
                    "{que}, frame {cuadro}: {nombre} drawn at ({}, {}), served ({adelante}, {arriba})",
                    junta[2],
                    junta[1]
                );
            }
        }
    }
}

#[test]
fn a_derived_length_motoreel_refuses_is_a_refusal_naming_motoreel_s_field() {
    let e = respuesta(&[]).rango;
    let l = |k| largo(&e, k);
    // A trunk four times the figure's raises the shoulder past 2x; a forearm
    // of 2 m stretches the shoulder-to-grip past 2x. Neither sum is one of
    // fitAI's keys, so motoreel's field is named.
    for (clave, valor, campo) in [
        ("trunk", 4.0 * l("trunk"), "alto_hombro"),
        ("forearm", 2.0, "hombro_agarre"),
    ] {
        let r = mutada(|r| entrada(r, clave)["value"] = valor.into()).rango;
        let error = ajuste(&r).expect_err(&format!("{clave} = {valor} must be refused"));
        assert_eq!(
            error,
            ErrorFigura::Medida {
                campo: campo.to_owned()
            },
            "{clave} = {valor}"
        );
        assert!(
            error.to_string().contains(campo),
            "«{error}» names `{campo}`"
        );
    }
}

#[test]
fn a_missing_length_is_a_refusal_naming_its_key() {
    for clave in LARGOS {
        let r = mutada(|r| {
            r["body_lengths"]
                .as_array_mut()
                .expect("body_lengths is an array")
                .retain(|m| m["key"] != clave);
        })
        .rango;
        let error = ajuste(&r).expect_err(&format!("without `{clave}` there is no fit"));
        assert_eq!(
            error,
            ErrorFigura::Falta {
                clave: clave.to_owned()
            }
        );
        assert!(
            error.to_string().contains(clave),
            "«{error}» names `{clave}`"
        );
    }
}

#[test]
fn a_frame_missing_a_point_is_a_refusal_naming_the_point() {
    for nombre in PUNTOS {
        let r = mutada(|r| {
            r["frames"][0]["points"]
                .as_array_mut()
                .expect("points is an array")
                .retain(|p| p["name"] != nombre);
        })
        .rango;
        let a = ajustado(&r, "standard");
        let error = posada(&r, &a, 0, false)
            .err()
            .unwrap_or_else(|| panic!("frame 0 without `{nombre}` must be refused"));
        assert_eq!(
            error,
            ErrorFigura::Falta {
                clave: nombre.to_owned()
            }
        );
        assert!(
            error.to_string().contains(nombre),
            "«{error}» names `{nombre}`"
        );
        assert!(
            posada(&r, &a, 1, false).is_ok(),
            "only frame 0 lost `{nombre}`"
        );
    }
}

#[test]
fn a_frame_without_a_bar_poses_with_the_arms_forward() {
    let r = mutada(|r| {
        for f in r["frames"].as_array_mut().expect("frames is an array") {
            f["points"]
                .as_array_mut()
                .expect("points is an array")
                .retain(|p| p["name"] != "bar");
        }
    })
    .rango;
    let a = ajustado(&r, "standard");
    for i in [0, r.frames.len() - 1] {
        let s = posado(&r, &a, i, false, "no bar");
        let hombro = s.articulacion("upper_arm_l").expect("the shoulder");
        let mano = s.agarre(Lado::Izquierdo);
        assert!(
            mano[2] > hombro[2] + 0.3,
            "frame {i}: the hand ({}) reaches forward of the shoulder ({})",
            mano[2],
            hombro[2]
        );
        assert!(
            (mano[1] - hombro[1]).abs() < 0.15,
            "frame {i}: the hand ({}) at the shoulder's height ({})",
            mano[1],
            hombro[1]
        );
    }
}

#[test]
fn a_frame_past_the_served_ones_is_a_refusal_naming_the_frame() {
    let r = respuesta(&[]).rango;
    let a = ajustado(&r, "standard");
    for i in [r.frames.len(), r.frames.len() + 1, usize::MAX] {
        let error = posada(&r, &a, i, false)
            .err()
            .unwrap_or_else(|| panic!("frame {i} of {} must be refused", r.frames.len()));
        assert_eq!(
            error,
            ErrorFigura::Falta {
                clave: "frame".to_owned()
            }
        );
        assert!(
            error.to_string().contains("frame"),
            "«{error}» names `frame`"
        );
    }
    assert!(posada(&r, &a, r.frames.len() - 1, false).is_ok());
}

#[test]
fn a_pose_motoreel_refuses_is_a_pose_refusal() {
    // The knee served on the hip: motoreel-humano refuses two joints within
    // 1 mm (`ErrorPose::Coinciden`); the crate passes it on, never bends.
    let r = mutada(|r| {
        let puntos = r["frames"][0]["points"]
            .as_array_mut()
            .expect("points is an array");
        let cadera = puntos
            .iter()
            .find(|p| p["name"] == "hip")
            .expect("premise: a hip")["at"]
            .clone();
        puntos
            .iter_mut()
            .find(|p| p["name"] == "knee")
            .expect("premise: a knee")["at"] = cadera;
    })
    .rango;
    let a = ajustado(&r, "standard");
    match posada(&r, &a, 0, false) {
        Err(ErrorFigura::Pose(motivo)) => {
            assert!(!motivo.to_string().is_empty(), "the refusal says why");
        }
        Err(otro) => panic!("a pose refusal, got {otro:?}"),
        Ok(_) => panic!("a knee on the hip must be refused"),
    }
}
