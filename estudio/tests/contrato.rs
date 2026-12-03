//! SPEC-0069 §2.3, slice 69-b — the contract (R-0069 AC26): what the
//! library serves, serialized with `serde_json` exactly as the API serializes
//! it, parses into `Respuesta` with the same values. A change in the library's
//! JSON that the Estudio cannot read fails here, in this repository.
//!
//! The `core → estudio` maps below are exhaustive `match`es with no wildcard:
//! a new variant in `fitai-core` (a joint, a resisting group, an assumption, a
//! rejection, an end, a source…) breaks this test's build until it is given
//! its mirror here, and then its text and colour rule in the crate.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;

use std::fmt::Debug;

use comun::{a_json, calcular, sentadilla, sentadilla_rechazada, CUADROS};
use estudio::{
    Articulacion, Descripcion, Fin, Fotograma, Fuente, GrupoControl, GrupoResistente, Incognita,
    Medida, MedidaUsada, Parametro, Posicion, Raiz, Rango, Razon, RechazoSentadilla, Respuesta,
    Supuesto, Tipo, Valor,
};
use fitai_core::biomech::{Assumption, Joint, Position, Rejection, ResistingGroup, Root, Unknown};
use fitai_core::exercise::{
    library, Description, End, ExerciseRange, Frame, Group, ParameterKind, Reason, Source,
    UsedMeasure,
};
use serde::de::DeserializeOwned;
use serde::Serialize;

// ---------------------------------------------------------------------------
// Exhaustive maps, core → estudio (no wildcard: a new variant breaks the build)
// ---------------------------------------------------------------------------

fn articulacion(j: Joint) -> Articulacion {
    match j {
        Joint::Hip => Articulacion::Hip,
        Joint::Knee => Articulacion::Knee,
        Joint::Ankle => Articulacion::Ankle,
        Joint::Lumbar => Articulacion::Lumbar,
        Joint::Elbow => Articulacion::Elbow,
        Joint::Shoulder => Articulacion::Shoulder,
    }
}

/// Every [`Joint`]; [`articulacion`]'s `match` is the compile-time guard.
const ARTICULACIONES: [Joint; 6] = [
    Joint::Hip,
    Joint::Knee,
    Joint::Ankle,
    Joint::Lumbar,
    Joint::Elbow,
    Joint::Shoulder,
];

fn grupo(g: ResistingGroup) -> GrupoResistente {
    match g {
        ResistingGroup::HipExtensors => GrupoResistente::HipExtensors,
        ResistingGroup::HipFlexors => GrupoResistente::HipFlexors,
        ResistingGroup::KneeExtensors => GrupoResistente::KneeExtensors,
        ResistingGroup::KneeFlexors => GrupoResistente::KneeFlexors,
        ResistingGroup::PlantarFlexors => GrupoResistente::PlantarFlexors,
        ResistingGroup::Dorsiflexors => GrupoResistente::Dorsiflexors,
        ResistingGroup::SpinalErectors => GrupoResistente::SpinalErectors,
        ResistingGroup::Abdominals => GrupoResistente::Abdominals,
        ResistingGroup::ElbowExtensors => GrupoResistente::ElbowExtensors,
        ResistingGroup::ElbowFlexors => GrupoResistente::ElbowFlexors,
        ResistingGroup::ShoulderExtensors => GrupoResistente::ShoulderExtensors,
        ResistingGroup::ShoulderFlexors => GrupoResistente::ShoulderFlexors,
    }
}

/// Every [`ResistingGroup`]; [`grupo`]'s `match` is the compile-time guard.
const GRUPOS: [ResistingGroup; 12] = [
    ResistingGroup::HipExtensors,
    ResistingGroup::HipFlexors,
    ResistingGroup::KneeExtensors,
    ResistingGroup::KneeFlexors,
    ResistingGroup::PlantarFlexors,
    ResistingGroup::Dorsiflexors,
    ResistingGroup::SpinalErectors,
    ResistingGroup::Abdominals,
    ResistingGroup::ElbowExtensors,
    ResistingGroup::ElbowFlexors,
    ResistingGroup::ShoulderExtensors,
    ResistingGroup::ShoulderFlexors,
];

fn posicion(p: Position) -> Posicion {
    match p {
        Position::Parallel => Posicion::Parallel,
        Position::Upright => Posicion::Upright,
        Position::Partial => Posicion::Partial,
    }
}

/// Every [`Position`]; [`posicion`]'s `match` is the compile-time guard.
const POSICIONES: [Position; 3] = [Position::Parallel, Position::Upright, Position::Partial];

fn raiz(r: Root) -> Raiz {
    match r {
        Root::Shoulder => Raiz::Shoulder,
    }
}

/// Every [`Root`]; [`raiz`]'s `match` is the compile-time guard.
const RAICES: [Root; 1] = [Root::Shoulder];

fn supuesto(a: Assumption) -> Supuesto {
    match a {
        Assumption::SagittalPlane => Supuesto::SagittalPlane,
        Assumption::QuasiStatic => Supuesto::QuasiStatic,
        Assumption::RigidSegments => Supuesto::RigidSegments,
        Assumption::SinglePosture { at } => Supuesto::SinglePosture { at: posicion(at) },
        Assumption::SolvedBaseline => Supuesto::SolvedBaseline,
        Assumption::RigidTrunkLumbar => Supuesto::RigidTrunkLumbar,
        Assumption::TableDerivedMasses => Supuesto::TableDerivedMasses,
        Assumption::TableDerivedLengths => Supuesto::TableDerivedLengths,
        Assumption::KneesTrackFeet => Supuesto::KneesTrackFeet,
        Assumption::BodyFatIgnored => Supuesto::BodyFatIgnored,
        Assumption::StraightBodyUpright => Supuesto::StraightBodyUpright,
        Assumption::JointsAdvanceTogether => Supuesto::JointsAdvanceTogether,
        Assumption::StandardDorsiflexion => Supuesto::StandardDorsiflexion,
        Assumption::FixedRoot { at } => Supuesto::FixedRoot { at: raiz(at) },
        Assumption::BalanceNotModelled => Supuesto::BalanceNotModelled,
        Assumption::OneArm => Supuesto::OneArm,
        Assumption::GripAtHandCom => Supuesto::GripAtHandCom,
        Assumption::InterpolatedMotion => Supuesto::InterpolatedMotion,
        Assumption::GenericCableStation => Supuesto::GenericCableStation,
    }
}

/// Every [`Assumption`], each payload variant with every [`Position`] and
/// [`Root`]; [`supuesto`]'s `match` is the compile-time guard.
fn supuestos() -> Vec<Assumption> {
    let mut todos = vec![
        Assumption::SagittalPlane,
        Assumption::QuasiStatic,
        Assumption::RigidSegments,
        Assumption::SolvedBaseline,
        Assumption::RigidTrunkLumbar,
        Assumption::TableDerivedMasses,
        Assumption::TableDerivedLengths,
        Assumption::KneesTrackFeet,
        Assumption::BodyFatIgnored,
        Assumption::StraightBodyUpright,
        Assumption::JointsAdvanceTogether,
        Assumption::StandardDorsiflexion,
        Assumption::BalanceNotModelled,
        Assumption::OneArm,
        Assumption::GripAtHandCom,
        Assumption::InterpolatedMotion,
        Assumption::GenericCableStation,
    ];
    todos.extend(POSICIONES.map(|at| Assumption::SinglePosture { at }));
    todos.extend(RAICES.map(|at| Assumption::FixedRoot { at }));
    todos
}

fn incognita(u: Unknown) -> Incognita {
    match u {
        Unknown::TrunkAngle => Incognita::TrunkAngle,
        Unknown::ShankAngle => Incognita::ShankAngle,
    }
}

/// Every [`Unknown`]; [`incognita`]'s `match` is the compile-time guard.
const INCOGNITAS: [Unknown; 2] = [Unknown::TrunkAngle, Unknown::ShankAngle];

fn rechazo(r: Rejection) -> RechazoSentadilla {
    match r {
        Rejection::DoesNotBalance { unknown } => RechazoSentadilla::DoesNotBalance {
            unknown: incognita(unknown),
        },
        Rejection::AnatomicallyImplausible { joint, angle_deg } => {
            RechazoSentadilla::AnatomicallyImplausible {
                joint: articulacion(joint),
                angle_deg,
            }
        }
        Rejection::DepthNotReachable {
            limiting,
            needed_deg,
            available_deg,
        } => RechazoSentadilla::DepthNotReachable {
            limiting: articulacion(limiting),
            needed_deg,
            available_deg,
        },
    }
}

/// Every [`Rejection`], with every payload enum's variants. Built by hand:
/// `AnatomicallyImplausible` is unreachable through the solve today, and the
/// mirror must read it the day it is. [`rechazo`]'s `match` is the guard.
fn rechazos() -> Vec<Rejection> {
    let mut todos: Vec<Rejection> = INCOGNITAS
        .map(|unknown| Rejection::DoesNotBalance { unknown })
        .to_vec();
    todos.extend(
        ARTICULACIONES.map(|joint| Rejection::AnatomicallyImplausible {
            joint,
            angle_deg: 172.5,
        }),
    );
    todos.extend(ARTICULACIONES.map(|limiting| Rejection::DepthNotReachable {
        limiting,
        needed_deg: 41.25,
        available_deg: 0.0,
    }));
    todos
}

fn razon(r: Reason) -> Razon {
    match r {
        Reason::Squat(rejection) => Razon::Squat(rechazo(rejection)),
        Reason::ConventionPassesHorizontal => Razon::ConventionPassesHorizontal,
    }
}

/// Every [`Reason`]; [`razon`]'s `match` is the compile-time guard.
fn razones() -> Vec<Reason> {
    let mut todas: Vec<Reason> = rechazos().into_iter().map(Reason::Squat).collect();
    todas.push(Reason::ConventionPassesHorizontal);
    todas
}

fn fin(e: End) -> Fin {
    match e {
        End::Complete => Fin::Complete,
        End::Stopped { reached, reason } => Fin::Stopped {
            reached,
            reason: razon(reason),
        },
        End::Rejected { reason } => Fin::Rejected {
            reason: razon(reason),
        },
    }
}

/// Every [`End`], each with every [`Reason`]; [`fin`]'s `match` is the guard.
fn fines() -> Vec<End> {
    let mut todos = vec![End::Complete];
    todos.extend(razones().into_iter().map(|reason| End::Stopped {
        reached: 0.5,
        reason,
    }));
    todos.extend(razones().into_iter().map(|reason| End::Rejected { reason }));
    todos
}

fn fuente(s: Source) -> Fuente {
    match s {
        Source::Measured => Fuente::Measured,
        Source::Table => Fuente::Table,
        Source::Standard => Fuente::Standard,
    }
}

/// Every [`Source`]; [`fuente`]'s `match` is the compile-time guard.
const FUENTES: [Source; 3] = [Source::Measured, Source::Table, Source::Standard];

/// Every [`Group`]; [`grupo_control`]'s `match` is the compile-time guard.
/// No library entry serves `machine` yet, so only this list reaches it.
const GRUPOS_CONTROL: [Group; 3] = [Group::Motion, Group::Machine, Group::Load];

fn grupo_control(g: Group) -> GrupoControl {
    match g {
        Group::Motion => GrupoControl::Motion,
        Group::Machine => GrupoControl::Machine,
        Group::Load => GrupoControl::Load,
    }
}

fn tipo(k: &ParameterKind) -> Tipo {
    match k {
        ParameterKind::Number {
            unit,
            min,
            max,
            step,
            default,
        } => Tipo::Number {
            unit: (*unit).to_owned(),
            min: *min,
            max: *max,
            step: *step,
            default: *default,
        },
        ParameterKind::Choice { options, default } => Tipo::Choice {
            options: options.iter().map(|o| (*o).to_owned()).collect(),
            default: default.map(str::to_owned),
        },
    }
}

/// The description the Estudio must read from `d`'s JSON. Its numbers are
/// short decimal constants, which `serde_json` reads back exactly.
fn descripcion(d: &Description) -> Descripcion {
    Descripcion {
        id: d.id.to_owned(),
        name_es: d.name_es.to_owned(),
        joints: d.joints.iter().copied().map(articulacion).collect(),
        body: d
            .body
            .iter()
            .map(|m| Medida {
                key: m.key.to_owned(),
                unit: m.unit.to_owned(),
                min: m.min,
                max: m.max,
                step: m.step,
                standard: m.standard,
            })
            .collect(),
        parameters: d
            .parameters
            .iter()
            .map(|p| Parametro {
                key: p.key.to_owned(),
                group: grupo_control(p.group),
                kind: tipo(&p.kind),
            })
            .collect(),
    }
}

// ---------------------------------------------------------------------------
// Comparing a parsed range with the core's
// ---------------------------------------------------------------------------

/// `serde_json` without `float_roundtrip` reads a computed `f64` back to
/// within an ulp, not always bit-exact; a contract on the shape and the
/// values allows that and nothing more.
fn assert_cerca(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-12 * want.abs().max(1.0),
        "{what}: got {got}, want {want}"
    );
}

fn assert_medidas(got: &[MedidaUsada], want: &[UsedMeasure], what: &str) {
    let claves = |m: &[MedidaUsada]| m.iter().map(|u| u.key.clone()).collect::<Vec<_>>();
    let esperadas: Vec<String> = want.iter().map(|u| u.key.to_owned()).collect();
    assert_eq!(claves(got), esperadas, "{what}: keys, in order");
    for (g, w) in got.iter().zip(want) {
        assert_cerca(g.value, w.value, &format!("{what}.{}", w.key));
        assert_eq!(g.source, fuente(w.source), "{what}.{}: source", w.key);
    }
}

fn assert_fotograma(got: &Fotograma, want: &Frame, what: &str) {
    assert_cerca(got.progress, want.progress, &format!("{what}: progress"));
    let nombres = |f: &Fotograma| f.points.iter().map(|p| p.name.clone()).collect::<Vec<_>>();
    let esperados: Vec<String> = want.points.iter().map(|p| p.name.to_owned()).collect();
    assert_eq!(nombres(got), esperados, "{what}: point names, in order");
    for (g, w) in got.points.iter().zip(&want.points) {
        assert_cerca(g.at.x, w.at.x.0, &format!("{what}: {}.x", w.name));
        assert_cerca(g.at.y, w.at.y.0, &format!("{what}: {}.y", w.name));
    }
    assert_eq!(
        got.moments.len(),
        want.moments.len(),
        "{what}: moment count"
    );
    for (g, w) in got.moments.iter().zip(&want.moments) {
        let junta = format!("{what}: {:?}", w.joint);
        assert_eq!(g.joint, articulacion(w.joint), "{junta}");
        assert_eq!(g.resisting, grupo(w.resisting), "{junta}: resisting");
        assert_cerca(g.moment, w.moment.0, &format!("{junta}: N·m"));
        assert_cerca(g.uncertainty, w.uncertainty.0, &format!("{junta}: ±"));
    }
    let supuestos: Vec<Supuesto> = want.assumptions.iter().copied().map(supuesto).collect();
    assert_eq!(got.assumptions, supuestos, "{what}: assumptions");
}

/// Every setting the core used, read back as a number or an option, and no
/// other.
fn assert_ajustes(got: &Rango, d: &Description, want: &ExerciseRange) {
    assert_eq!(got.settings.len(), d.parameters.len(), "{}: settings", d.id);
    for p in &d.parameters {
        let leido = got.settings.get(p.key);
        match &p.kind {
            ParameterKind::Number { .. } => {
                let n = want.settings.number(p.key).expect("a validated number");
                match leido {
                    Some(Valor::Numero(x)) => assert_cerca(*x, n, p.key),
                    other => panic!("{}.{}: want a number, got {other:?}", d.id, p.key),
                }
            }
            ParameterKind::Choice { .. } => {
                let c = want.settings.choice(p.key).expect("a validated option");
                assert_eq!(leido, Some(&Valor::Opcion(c.to_owned())), "{}", p.key);
            }
        }
    }
}

/// Everything but `end`, whose numbers each caller checks with its own
/// tolerance (a rejection's `needed_deg` is computed).
fn assert_rango(got: &Rango, d: &Description, want: &ExerciseRange) {
    let id = d.id;
    assert_eq!(got.frames.len(), want.frames.len(), "{id}: frame count");
    for (i, (g, w)) in got.frames.iter().zip(&want.frames).enumerate() {
        assert_fotograma(g, w, &format!("{id} frame {i}"));
    }
    assert_ajustes(got, d, want);
    assert_medidas(&got.body, &want.body, &format!("{id} body"));
    assert_medidas(
        &got.body_lengths,
        &want.body_lengths,
        &format!("{id} body_lengths"),
    );
    match (got.work_j, want.work_j) {
        (Some(g), Some(w)) => assert_cerca(g, w, &format!("{id}: work_j")),
        (g, w) => assert_eq!(g.is_some(), w.is_some(), "{id}: work_j {g:?} vs {w:?}"),
    }
    let supuestos_esperados: Vec<Supuesto> =
        want.assumptions.iter().copied().map(supuesto).collect();
    assert_eq!(got.assumptions, supuestos_esperados, "{id}: assumptions");
}

/// `d` and `r` serialized as the API does, then parsed by the one constructor.
fn parsear(d: &Description, r: &ExerciseRange) -> Respuesta {
    Respuesta::de_json(&a_json(d), &a_json(r))
        .unwrap_or_else(|e| panic!("{}: the served JSON must parse: {e}", d.id))
}

// ---------------------------------------------------------------------------
// The library, entry by entry
// ---------------------------------------------------------------------------

#[test]
fn every_library_entry_served_for_the_standard_body_parses_with_the_cores_values() {
    assert!(!library().is_empty(), "premise: the library has entries");
    for model in library() {
        let (d, r) = calcular(*model, &[], &[]);
        assert_eq!(r.end, End::Complete, "premise: {} completes", d.id);
        assert_eq!(
            r.frames.len(),
            usize::from(CUADROS),
            "premise: {} serves all {CUADROS} frames on the standard body",
            d.id
        );
        let respuesta = parsear(&d, &r);
        assert_eq!(
            respuesta.descripcion,
            descripcion(&d),
            "{}: description",
            d.id
        );
        assert_eq!(respuesta.rango.end, Fin::Complete, "{}: end", d.id);
        assert_rango(&respuesta.rango, &d, &r);
    }
}

#[test]
fn a_loaded_squat_parses_with_the_cores_work() {
    let (d, r) = sentadilla(100.0, &[]);
    let want = r
        .work_j
        .expect("premise: a 100 kg bar does work on the rise");
    let respuesta = parsear(&d, &r);
    let got = respuesta.rango.work_j.expect("work_j is served and parsed");
    assert_cerca(got, want, "work_j");
    assert_eq!(respuesta.rango.end, fin(r.end), "end");
    assert_rango(&respuesta.rango, &d, &r);
}

#[test]
fn a_rejected_squat_parses_as_depth_not_reachable_with_no_frames_and_its_lengths() {
    let (d, r) = sentadilla_rechazada();
    let respuesta = parsear(&d, &r);
    let rango = &respuesta.rango;
    let Fin::Rejected {
        reason:
            Razon::Squat(RechazoSentadilla::DepthNotReachable {
                limiting,
                needed_deg,
                available_deg,
            }),
    } = &rango.end
    else {
        panic!(
            "want a rejected squat, depth not reachable; got {:?}",
            rango.end
        );
    };
    let End::Rejected {
        reason: Reason::Squat(want),
    } = r.end
    else {
        panic!("premise: the core rejects it, got {:?}", r.end);
    };
    let Rejection::DepthNotReachable {
        limiting: limitante,
        needed_deg: necesaria,
        available_deg: disponible,
    } = want
    else {
        panic!("premise: depth not reachable, got {want:?}");
    };
    assert_eq!(*limiting, articulacion(limitante));
    assert_cerca(*needed_deg, necesaria, "needed_deg");
    assert_cerca(*available_deg, disponible, "available_deg");
    assert!(rango.frames.is_empty(), "a rejected range has no frames");
    assert!(
        !rango.body_lengths.is_empty(),
        "its body's lengths are still served"
    );
    assert_eq!(rango.work_j, None, "no frames, no rise, no work");
    assert_rango(rango, &d, &r);
}

#[test]
fn a_measured_length_parses_as_measured_and_the_rest_as_table() {
    let (d, r) = sentadilla(0.0, &[("thigh", 0.45)]);
    let rango = parsear(&d, &r).rango;
    let muslo = rango
        .body_lengths
        .iter()
        .find(|m| m.key == "thigh")
        .expect("thigh is among the body's lengths");
    assert_eq!(muslo.source, Fuente::Measured);
    assert_cerca(muslo.value, 0.45, "thigh");
    let canilla = rango
        .body_lengths
        .iter()
        .find(|m| m.key == "shank")
        .expect("shank is among the body's lengths");
    assert_eq!(canilla.source, Fuente::Table);
    assert_rango(&rango, &d, &r);
}

// ---------------------------------------------------------------------------
// Every variant of every served enum
// ---------------------------------------------------------------------------

/// Each of `todos`, serialized by the core, parses into `espejo` of it.
fn assert_espejo<C, E>(todos: &[C], espejo: impl Fn(&C) -> E)
where
    C: Serialize + Debug,
    E: DeserializeOwned + PartialEq + Debug,
{
    for variante in todos {
        let json = a_json(variante);
        let got: E = serde_json::from_str(&json)
            .unwrap_or_else(|e| panic!("{variante:?} as {json} must parse: {e}"));
        assert_eq!(got, espejo(variante), "{variante:?} as {json}");
    }
}

#[test]
fn every_core_joint_parses_to_its_mirror() {
    assert_espejo(&ARTICULACIONES, |j| articulacion(*j));
}

#[test]
fn every_core_resisting_group_parses_to_its_mirror() {
    assert_espejo(&GRUPOS, |g| grupo(*g));
}

#[test]
fn every_core_assumption_with_each_position_and_root_parses_to_its_mirror() {
    assert_espejo(&supuestos(), |a| supuesto(*a));
}

#[test]
fn every_core_rejection_including_the_unreachable_ones_parses_to_its_mirror() {
    assert_espejo(&rechazos(), |r| rechazo(*r));
}

#[test]
fn every_core_reason_parses_to_its_mirror() {
    assert_espejo(&razones(), |r| razon(*r));
}

#[test]
fn every_core_end_with_each_reason_parses_to_its_mirror() {
    assert_espejo(&fines(), |e| fin(*e));
}

#[test]
fn every_core_source_parses_to_its_mirror() {
    assert_espejo(&FUENTES, |s| fuente(*s));
}

#[test]
fn every_core_control_group_parses_to_its_mirror() {
    assert_espejo(&GRUPOS_CONTROL, |g| grupo_control(*g));
}
