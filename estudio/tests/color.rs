//! SPEC-0069 §2.7, slice 69-e — colour is the joint's moment (R-0069 AC13)
//! and the two-joint rule is per group (AC14). `grupos::fila` maps each
//! served resisting group to at most one figure group to colour, and names
//! the groups that stay uncoloured with their reason: in v1 only the glúteo
//! (hip extensors) and the cuádriceps (knee extensors) are coloured; the
//! isquiotibiales and the pantorrilla cross two joints; the arm and shoulder
//! groups wait for `fisico` (S-OQ-3). `grupos::capas` lights the coloured
//! groups of a served frame at `nivel(moment, escala).paso / 4`, the moment
//! as served (both legs together, AC15), every other group
//! `Fondo::SinDato(0.5)`; `capas_del_cuadro` is the layer a state's
//! frame draws at an instant, and `cuadro` draws with exactly it (the
//! wiring: 69-d's fixed `Capas::MUSCULO` gives way to it).

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;
mod figura_sola;
#[allow(dead_code)]
mod servido;

use estudio::escala::{escala, nivel};
use estudio::grupos::{capas, fila, Fila, Motivo, SIN_DATO};
use estudio::{
    capas_del_cuadro, cuadro, tempo, Accion, Articulacion, Capa, Estado, GrupoResistente, Momento,
    Respuesta,
};
use motoreel_humano::{Capas, Fondo, Grupo};
use serde_json::Value;

use comun::{a_json, sentadilla};
use figura_sola::figura;
use servido::{abrir, completa, detenida, hacer, rechazada, servir, CUADROS_DETENIDA};

/// The instant every frame is drawn at: past every layer's animation.
const T: f64 = 10.0;

/// The three layers.
const CAPAS: [Capa; 3] = [Capa::Piel, Capa::Musculo, Capa::RayosX];

/// The squat's scale, N·m (`escala`, §2.8).
const ESCALA_NM: f64 = 850.0;

/// The deepest of the 61 served frames.
const FONDO_I: usize = 60;

/// Every served resisting group. A new variant breaks [`esperada`]'s match;
/// add it here too.
const TODOS: [GrupoResistente; 12] = [
    GrupoResistente::HipExtensors,
    GrupoResistente::HipFlexors,
    GrupoResistente::KneeExtensors,
    GrupoResistente::KneeFlexors,
    GrupoResistente::PlantarFlexors,
    GrupoResistente::Dorsiflexors,
    GrupoResistente::SpinalErectors,
    GrupoResistente::Abdominals,
    GrupoResistente::ElbowExtensors,
    GrupoResistente::ElbowFlexors,
    GrupoResistente::ShoulderExtensors,
    GrupoResistente::ShoulderFlexors,
];

/// §2.7's table, row by row. Exhaustive, no wildcard: a resisting group
/// the library adds does not compile until its row is written here.
fn esperada(g: GrupoResistente) -> Fila {
    use GrupoResistente as R;
    let ninguna = Fila {
        color: None,
        sin_color: &[],
    };
    match g {
        R::HipExtensors => Fila {
            color: Some(Grupo::Gluteo),
            sin_color: &[(Grupo::Isquiotibiales, Motivo::CruzaDosArticulaciones)],
        },
        R::KneeExtensors => Fila {
            color: Some(Grupo::Cuadriceps),
            sin_color: &[],
        },
        R::PlantarFlexors => Fila {
            color: None,
            sin_color: &[(Grupo::Pantorrilla, Motivo::PendienteFisico)],
        },
        R::ElbowFlexors => Fila {
            color: None,
            sin_color: &[(Grupo::Biceps, Motivo::PendienteFisico)],
        },
        R::ElbowExtensors => Fila {
            color: None,
            sin_color: &[(Grupo::Triceps, Motivo::PendienteFisico)],
        },
        R::ShoulderFlexors => Fila {
            color: None,
            sin_color: &[(Grupo::Deltoides, Motivo::PendienteFisico)],
        },
        R::ShoulderExtensors => Fila {
            color: None,
            sin_color: &[(Grupo::Dorsal, Motivo::PendienteFisico)],
        },
        R::HipFlexors | R::KneeFlexors | R::Dorsiflexors | R::SpinalErectors | R::Abdominals => {
            ninguna
        }
    }
}

/// Every group the table colours, over every row.
fn coloreados() -> Vec<Grupo> {
    TODOS.iter().filter_map(|&g| fila(g).color).collect()
}

/// Every uncoloured group the table names, with its reason, over every row.
fn sin_color() -> Vec<(Grupo, Motivo)> {
    TODOS
        .iter()
        .flat_map(|&g| fila(g).sin_color.iter().copied())
        .collect()
}

/// The muscle layer with nothing lit and no data on the rest.
fn sin_luz() -> Capas {
    Capas {
        fondo: Fondo::SinDato(SIN_DATO),
        ..Capas::MUSCULO
    }
}

/// A served moment.
fn momento(joint: Articulacion, resisting: GrupoResistente, moment: f64) -> Momento {
    Momento {
        joint,
        resisting,
        moment,
        uncertainty: 0.0,
    }
}

/// The served moment of `joint` in `moments`.
fn de(moments: &[Momento], joint: Articulacion) -> Momento {
    *moments
        .iter()
        .find(|m| m.joint == joint)
        .unwrap_or_else(|| panic!("premise: the frame serves the {joint:?}"))
}

/// The level a moment lights its group to: its step over four.
fn luz(m: Momento) -> f64 {
    f64::from(nivel(m.moment, ESCALA_NM).paso) / 4.0
}

/// The squat with `respuesta` drawn, in `capa`, at depth `k`.
fn estado_con(respuesta: Respuesta, capa: Capa, k: f64) -> Estado {
    let e = servir(&abrir(), respuesta, 0.0);
    let e = hacer(&e, Accion::Capa(capa), 0.0);
    hacer(&e, Accion::Profundidad(k), 0.0)
}

/// The squat at `bar_kg` with the standard body's answer, in `capa`, at
/// depth `k`.
fn estado(bar_kg: f64, capa: Capa, k: f64) -> Estado {
    let e = hacer(&abrir(), Accion::Carga(bar_kg), 0.0);
    let e = servir(&e, completa(bar_kg), 0.0);
    let e = hacer(&e, Accion::Capa(capa), 0.0);
    hacer(&e, Accion::Profundidad(k), 0.0)
}

/// The layers `estado` draws at `t`, which must draw one.
fn dibujadas(estado: &Estado, t: f64) -> Capas {
    capas_del_cuadro(estado, t)
        .unwrap_or_else(|| panic!("{:?} at {t}: a frame is drawn", estado.capa))
}

// ------------------------------------------------- the table (AC13, AC14) --

#[test]
fn every_resisting_group_has_its_row_of_the_table() {
    for g in TODOS {
        assert_eq!(fila(g), esperada(g), "{g:?}");
    }
}

#[test]
fn the_list_of_resisting_groups_has_no_repeats() {
    for (i, a) in TODOS.iter().enumerate() {
        for b in &TODOS[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

#[test]
fn only_the_gluteo_and_the_cuadriceps_are_coloured() {
    assert_eq!(coloreados(), [Grupo::Gluteo, Grupo::Cuadriceps]);
}

#[test]
fn the_hip_extensors_colour_the_gluteo_and_the_knee_extensors_the_cuadriceps() {
    assert_eq!(
        fila(GrupoResistente::HipExtensors).color,
        Some(Grupo::Gluteo)
    );
    assert_eq!(
        fila(GrupoResistente::KneeExtensors).color,
        Some(Grupo::Cuadriceps)
    );
}

#[test]
fn the_isquiotibiales_stay_uncoloured_because_they_cross_two_joints() {
    let dos: Vec<Grupo> = sin_color()
        .into_iter()
        .filter(|(_, m)| *m == Motivo::CruzaDosArticulaciones)
        .map(|(g, _)| g)
        .collect();
    assert_eq!(dos, [Grupo::Isquiotibiales]);
    // The isquiotibiales are named on the hip's row, which the glúteo
    // colours; the ankle's row colours nothing.
    assert!(fila(GrupoResistente::HipExtensors)
        .sin_color
        .contains(&(Grupo::Isquiotibiales, Motivo::CruzaDosArticulaciones)));
    assert_eq!(fila(GrupoResistente::PlantarFlexors).color, None);
}

#[test]
fn the_pantorrilla_and_the_arm_and_shoulder_groups_stay_uncoloured_until_fisico_approves_them() {
    let pendientes: Vec<Grupo> = sin_color()
        .into_iter()
        .filter(|(_, m)| *m == Motivo::PendienteFisico)
        .map(|(g, _)| g)
        .collect();
    assert_eq!(
        pendientes,
        [
            Grupo::Pantorrilla,
            Grupo::Triceps,
            Grupo::Biceps,
            Grupo::Dorsal,
            Grupo::Deltoides
        ]
    );
    for g in [
        GrupoResistente::PlantarFlexors,
        GrupoResistente::ElbowExtensors,
        GrupoResistente::ElbowFlexors,
        GrupoResistente::ShoulderExtensors,
        GrupoResistente::ShoulderFlexors,
    ] {
        assert_eq!(fila(g).color, None, "{g:?}");
    }
}

#[test]
fn no_group_is_both_coloured_and_uncoloured_anywhere() {
    let coloreados = coloreados();
    for (g, motivo) in sin_color() {
        assert!(
            !coloreados.contains(&g),
            "{g:?} is coloured on one row and uncoloured ({motivo:?}) on another"
        );
    }
    for g in TODOS {
        let f = fila(g);
        if let Some(c) = f.color {
            assert!(
                f.sin_color.iter().all(|(u, _)| *u != c),
                "{g:?}: {c:?} both coloured and uncoloured"
            );
        }
    }
}

#[test]
fn no_more_groups_are_coloured_than_a_frame_can_light() {
    // `Capas::con` fills three slots and drops the rest without a word.
    assert!(coloreados().len() <= 3, "{:?}", coloreados());
}

#[test]
fn no_data_is_drawn_at_half_opacity() {
    assert!(SIN_DATO.to_bits() == 0.5_f64.to_bits(), "SIN_DATO is 0.5");
}

// ---------------------------------------------------------------- capas --

#[test]
fn a_served_bottom_frame_lights_the_gluteo_at_the_hip_s_step_and_the_cuadriceps_at_the_knee_s() {
    let r = completa(200.0);
    let moments = &r.rango.frames[FONDO_I].moments;
    let joints: Vec<Articulacion> = moments.iter().map(|m| m.joint).collect();
    assert_eq!(
        joints,
        [
            Articulacion::Hip,
            Articulacion::Knee,
            Articulacion::Ankle,
            Articulacion::Lumbar
        ],
        "premise: the squat serves hip, knee, ankle, lumbar"
    );
    let cadera = de(moments, Articulacion::Hip);
    let rodilla = de(moments, Articulacion::Knee);
    assert_eq!(cadera.resisting, GrupoResistente::HipExtensors, "premise");
    assert_eq!(rodilla.resisting, GrupoResistente::KneeExtensors, "premise");
    assert_eq!(
        capas(moments, ESCALA_NM),
        Capas {
            piel: None,
            musculo: 1.0,
            enciende: [
                Some((Grupo::Gluteo, luz(cadera))),
                Some((Grupo::Cuadriceps, luz(rodilla))),
                None
            ],
            hueso: Capas::MUSCULO.hueso,
            fondo: Fondo::SinDato(0.5),
        }
    );
}

#[test]
fn the_standing_frame_whose_knee_its_flexors_hold_lights_the_cuadriceps_at_step_zero() {
    let r = completa(200.0);
    let moments = &r.rango.frames[0].moments;
    let cadera = de(moments, Articulacion::Hip);
    assert_eq!(cadera.resisting, GrupoResistente::HipExtensors, "premise");
    assert_eq!(
        de(moments, Articulacion::Knee).resisting,
        GrupoResistente::KneeFlexors,
        "premise: standing under 200 kg, the knee's flexors hold it"
    );
    // The knee is computed: its extensors are asked nothing, step 0, not
    // «sin dato».
    assert_eq!(
        capas(moments, ESCALA_NM).enciende,
        [
            Some((Grupo::Gluteo, luz(cadera))),
            Some((Grupo::Cuadriceps, 0.0)),
            None
        ]
    );
}

#[test]
fn no_served_frame_lights_anything_but_the_gluteo_and_the_cuadriceps_in_steps() {
    let pasos: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
    for kg in [0.0, 200.0] {
        for (i, f) in completa(kg).rango.frames.iter().enumerate() {
            let c = capas(&f.moments, ESCALA_NM);
            assert_eq!(
                c,
                Capas {
                    enciende: c.enciende,
                    ..sin_luz()
                },
                "{kg} kg, frame {i}"
            );
            let lit: Vec<Grupo> = c.enciende.iter().flatten().map(|(g, _)| *g).collect();
            for (n, g) in lit.iter().enumerate() {
                assert!(!lit[..n].contains(g), "{kg} kg, frame {i}: {g:?} lit twice");
            }
            for (g, k) in c.enciende.iter().flatten() {
                assert!(
                    matches!(g, Grupo::Gluteo | Grupo::Cuadriceps),
                    "{kg} kg, frame {i}: {g:?} lit"
                );
                assert!(
                    pasos.iter().any(|p| p.to_bits() == k.to_bits()),
                    "{kg} kg, frame {i}: {g:?} at {k}, not one of the five steps"
                );
            }
        }
    }
}

#[test]
fn a_joint_its_flexors_hold_lights_its_extensors_group_at_step_zero() {
    let moments = [
        momento(Articulacion::Hip, GrupoResistente::HipFlexors, -300.0),
        momento(Articulacion::Knee, GrupoResistente::KneeFlexors, -400.0),
    ];
    assert_eq!(
        capas(&moments, ESCALA_NM).enciende,
        [
            Some((Grupo::Gluteo, 0.0)),
            Some((Grupo::Cuadriceps, 0.0)),
            None
        ]
    );
}

#[test]
fn a_frame_whose_moments_all_go_to_uncoloured_joints_lights_nothing() {
    let moments = [
        momento(Articulacion::Ankle, GrupoResistente::PlantarFlexors, 600.0),
        momento(Articulacion::Lumbar, GrupoResistente::SpinalErectors, 800.0),
        momento(Articulacion::Elbow, GrupoResistente::ElbowFlexors, -90.0),
        momento(
            Articulacion::Shoulder,
            GrupoResistente::ShoulderExtensors,
            120.0,
        ),
    ];
    assert_eq!(capas(&moments, ESCALA_NM), sin_luz());
}

#[test]
fn no_moments_light_nothing() {
    assert_eq!(capas(&[], ESCALA_NM), sin_luz());
}

#[test]
fn the_levels_follow_the_load() {
    let vacia = completa(0.0);
    let cargada = completa(200.0);
    let ligera = capas(&vacia.rango.frames[FONDO_I].moments, ESCALA_NM);
    let pesada = capas(&cargada.rango.frames[FONDO_I].moments, ESCALA_NM);
    assert_ne!(ligera, pesada, "0 kg and 200 kg at the bottom");
    let gluteo = |c: &Capas| {
        c.enciende
            .iter()
            .flatten()
            .find(|(g, _)| *g == Grupo::Gluteo)
            .map(|(_, k)| *k)
            .expect("premise: the glúteo is lit at the bottom")
    };
    assert!(
        gluteo(&ligera) < gluteo(&pesada),
        "the glúteo: {} at 0 kg, {} at 200 kg",
        gluteo(&ligera),
        gluteo(&pesada)
    );
}

#[test]
fn a_moment_far_above_the_scale_lights_its_group_fully_never_beyond() {
    // What a server answering past the screen's load would send.
    let moments = [
        momento(Articulacion::Hip, GrupoResistente::HipExtensors, 1e9),
        momento(Articulacion::Knee, GrupoResistente::KneeExtensors, -1e9),
    ];
    assert_eq!(
        capas(&moments, ESCALA_NM).enciende,
        [
            Some((Grupo::Gluteo, 1.0)),
            Some((Grupo::Cuadriceps, 1.0)),
            None
        ]
    );
}

#[test]
fn a_larger_scale_lights_the_same_groups_lower() {
    let r = completa(200.0);
    let moments = &r.rango.frames[FONDO_I].moments;
    assert_eq!(
        capas(moments, 1e6).enciende,
        [
            Some((Grupo::Gluteo, 0.0)),
            Some((Grupo::Cuadriceps, 0.0)),
            None
        ],
        "a group with data at the first step is still lit, not without data"
    );
}

// ------------------------------------------------------ capas_del_cuadro --

#[test]
fn the_skin_and_the_x_ray_draw_their_fixed_layers() {
    for k in [0.0, 1.0] {
        assert_eq!(dibujadas(&estado(200.0, Capa::Piel, k), T), Capas::PIEL);
        assert_eq!(dibujadas(&estado(200.0, Capa::RayosX, k), T), Capas::RAYOS);
    }
}

#[test]
fn the_muscle_layer_is_the_drawn_frame_s_colours_on_the_exercise_s_scale() {
    assert_eq!(escala("back_squat"), Some(ESCALA_NM), "premise");
    for (k, i) in [(0.0, 0), (0.5, 30), (1.0, FONDO_I)] {
        let e = estado(200.0, Capa::Musculo, k);
        assert_eq!(tempo::cuadro_en(&e, T), Some(i), "premise: k {k}");
        let r = e.lugar.vigente.as_deref().expect("premise: an answer");
        assert_eq!(
            dibujadas(&e, T),
            capas(&r.rango.frames[i].moments, ESCALA_NM),
            "k {k}, frame {i}"
        );
    }
}

#[test]
fn the_muscle_layer_follows_playback() {
    let e = estado(200.0, Capa::Musculo, 0.0);
    let e = hacer(&e, Accion::Reproducir, 0.0);
    let r = e.lugar.vigente.clone().expect("premise: an answer");
    let mut vistas = Vec::new();
    for (t, i) in [(0.0, 0), (0.6, 30), (1.2, FONDO_I), (1.8, 30)] {
        assert_eq!(tempo::cuadro_en(&e, t), Some(i), "premise: at {t} s");
        let c = dibujadas(&e, t);
        assert_eq!(c, capas(&r.rango.frames[i].moments, ESCALA_NM), "at {t} s");
        vistas.push(c);
    }
    assert_ne!(vistas[0], vistas[2], "standing and the bottom");
}

#[test]
fn a_stopped_range_colours_its_last_served_frame_at_the_bottom() {
    let e = estado_con(detenida(), Capa::Musculo, 1.0);
    let ultimo = CUADROS_DETENIDA - 1;
    assert_eq!(tempo::cuadro_en(&e, T), Some(ultimo), "premise");
    let r = e.lugar.vigente.as_deref().expect("premise: an answer");
    assert_eq!(
        dibujadas(&e, T),
        capas(&r.rango.frames[ultimo].moments, ESCALA_NM)
    );
}

#[test]
fn the_drawn_answer_keeps_its_colours_while_a_new_load_is_asked_for() {
    let e = estado(100.0, Capa::Musculo, 1.0);
    let antes = dibujadas(&e, T);
    let e = hacer(&e, Accion::Carga(200.0), 0.0);
    assert!(e.lugar.pedido.is_some(), "premise: 200 kg is asked for");
    assert_eq!(dibujadas(&e, T), antes);
}

#[test]
fn without_an_answer_no_layer_is_drawn() {
    for capa in CAPAS {
        let e = hacer(&abrir(), Accion::Capa(capa), 0.0);
        assert!(e.lugar.vigente.is_none(), "premise: no answer yet");
        assert_eq!(capas_del_cuadro(&e, T), None, "{capa:?}");
    }
}

#[test]
fn a_rejected_answer_draws_no_layer() {
    for capa in CAPAS {
        for k in [0.0, 1.0] {
            let e = estado_con(rechazada(), capa, k);
            assert_eq!(capas_del_cuadro(&e, T), None, "{capa:?}, k {k}");
        }
    }
}

#[test]
fn an_exercise_without_a_scale_draws_no_muscle_layer() {
    // Only a state built by hand reaches it: `Estado::nuevo` refuses an
    // exercise the Estudio does not draw. Never coloured on a guessed scale.
    let mut e = estado(200.0, Capa::Musculo, 1.0);
    e.lugar.ejercicio = "front_squat".to_owned();
    assert_eq!(escala(&e.lugar.ejercicio), None, "premise: no scale");
    assert_eq!(capas_del_cuadro(&e, T), None);
}

// ------------------------------------------------- the frame (wiring) --

/// The standard body's squat at 200 kg with every served moment times `f`:
/// the same served points, other numbers.
fn con_momentos_por(f: f64) -> Respuesta {
    let (d, r) = sentadilla(200.0, &[]);
    let mut rango: Value = serde_json::from_str(&a_json(&r)).expect("the core's JSON");
    for cuadro in rango["frames"].as_array_mut().expect("frames is an array") {
        for m in cuadro["moments"]
            .as_array_mut()
            .expect("moments is an array")
        {
            let v = m["moment"].as_f64().expect("a moment is a number");
            m["moment"] = (v * f).into();
        }
    }
    Respuesta::de_json(&a_json(&d), &rango.to_string()).expect("the changed squat still parses")
}

#[test]
fn the_muscle_frame_at_200_kg_and_at_0_kg_at_the_same_depth_differ_in_their_own_colours() {
    let pesada = estado(200.0, Capa::Musculo, 1.0);
    let ligera = estado(0.0, Capa::Musculo, 1.0);
    assert_ne!(dibujadas(&pesada, T), dibujadas(&ligera, T));
    let (a, b) = (cuadro(&pesada, T), cuadro(&ligera, T));
    assert!(!a.is_empty(), "200 kg draws its figure");
    assert!(!b.is_empty(), "0 kg draws its figure");
    assert_ne!(a, b);
}

#[test]
fn only_the_muscle_frame_changes_when_only_the_moments_change() {
    let servida = con_momentos_por(1.0);
    let mitad = con_momentos_por(0.5);
    for (que, k) in [("standing", 0.0), ("the bottom", 1.0)] {
        let piel = (
            figura(&estado_con(servida.clone(), Capa::Piel, k), T),
            figura(&estado_con(mitad.clone(), Capa::Piel, k), T),
        );
        assert!(!piel.0.is_empty(), "premise: {que}: the skin draws");
        assert_eq!(piel.0, piel.1, "{que}: the skin carries no moment");
    }
    let (llena, media) = (
        estado_con(servida, Capa::Musculo, 1.0),
        estado_con(mitad, Capa::Musculo, 1.0),
    );
    assert_ne!(
        dibujadas(&llena, T),
        dibujadas(&media, T),
        "premise: halving the moments lowers a step"
    );
    let (a, b) = (cuadro(&llena, T), cuadro(&media, T));
    assert!(!a.is_empty() && !b.is_empty(), "both draw the figure");
    assert_ne!(a, b, "the muscle frame is coloured by the served moments");
}

#[test]
fn an_exercise_without_a_scale_draws_no_muscle_figure() {
    let mut e = estado(200.0, Capa::Musculo, 1.0);
    e.lugar.ejercicio = "front_squat".to_owned();
    assert!(
        cuadro(&e, T).is_empty(),
        "never the figure uncoloured in its place"
    );
}
