//! SPEC-0069 §2.6, §2.10, §2.11, slice 69-d — `cuadro` draws the fitted,
//! posed figure of the served squat: at the served frame `tempo::cuadro_en`
//! gives, seen from `tempo::azimut_en`, in each layer's end state (`Piel`,
//! `Musculo`, `RayosX`), and nowhere but its region of the canvas
//! (`reparto::FIGURA_X` × `FIGURA_Y`, through `reparto::px`). With no
//! answer, a rejected one, or a body or frame the figure refuses, it draws
//! no figure: never the standard body in its place (R-0069 AC12; the
//! refusal's text joins in 69-f). The same state and instant give the same
//! primitives, and the same bytes through motoreel's SVG and PPM sinks
//! (R-0069 AC3). Since 69-f2a the frame draws the board over the figure:
//! the region and the refusals are checked on the figure alone
//! (`figura_sola`), the board in `tests/tablero.rs`.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;
mod figura_sola;
#[allow(dead_code)]
mod servido;

use std::fs;
use std::path::{Path, PathBuf};

use estudio::reparto::{px, ESCALA, FIGURA_X, FIGURA_Y, LIENZO, VISTA};
use estudio::{cuadro, Accion, Capa, Estado, Respuesta};
use motoreel::{FrameSink, PpmSink, Prim2, Pt2, Seg, SvgSink};
use serde_json::Value;

use comun::{a_json, sentadilla, sentadilla_a};
use figura_sola::figura;
use servido::{abrir, completa, detenida, hacer, rechazada, servir};

/// The instant every frame is drawn at: past every layer's animation.
const T: f64 = 10.0;

/// The canvas in whole pixels, for the sinks.
const RASTER: (u32, u32) = (1080, 1920);

/// The three layers.
const CAPAS: [Capa; 3] = [Capa::Piel, Capa::Musculo, Capa::RayosX];

/// The squat at 100 kg with the standard body's answer, in `capa`, at depth
/// `k` and the camera turned by `giro` rad from the initial view.
fn estado(capa: Capa, k: f64, giro: f64) -> Estado {
    let e = servir(&abrir(), completa(100.0), 0.0);
    let e = hacer(&e, Accion::Capa(capa), 0.0);
    let e = hacer(&e, Accion::Profundidad(k), 0.0);
    hacer(&e, Accion::Girar(giro), 0.0)
}

/// The standard squat's answer with its served range changed by `cambio`.
fn mutada(cambio: impl FnOnce(&mut Value)) -> Respuesta {
    let (d, r) = sentadilla(100.0, &[]);
    let mut rango: Value = serde_json::from_str(&a_json(&r)).expect("the core's JSON");
    cambio(&mut rango);
    Respuesta::de_json(&a_json(&d), &rango.to_string()).expect("the changed squat still parses")
}

/// Sets the served length `clave` to `valor`.
fn largo(rango: &mut Value, clave: &str, valor: f64) {
    rango["body_lengths"]
        .as_array_mut()
        .expect("body_lengths is an array")
        .iter_mut()
        .find(|m| m["key"] == clave)
        .unwrap_or_else(|| panic!("premise: `{clave}` is served"))["value"] = valor.into();
}

/// Every image point a primitive carries, Bézier handles included.
fn puntos(prims: &[Prim2]) -> Vec<Pt2> {
    let mut todos = Vec::new();
    for p in prims {
        match p {
            Prim2::Point { at, .. } | Prim2::Text { at, .. } => todos.push(*at),
            Prim2::Segment { a, b, .. } => todos.extend([*a, *b]),
            Prim2::Polyline { points, .. } => todos.extend(points.iter().copied()),
            Prim2::Edges { segments, .. } => {
                todos.extend(segments.iter().flat_map(|(a, b)| [*a, *b]));
            }
            Prim2::Path { subpaths, .. } => {
                for s in subpaths {
                    todos.push(s.start);
                    for seg in &s.segs {
                        match seg {
                            Seg::Line(q) => todos.push(*q),
                            Seg::Cubic(a, b, c) => todos.extend([*a, *b, *c]),
                        }
                    }
                }
            }
        }
    }
    todos
}

/// A fresh directory under the system's temp dir for `nombre`.
fn carpeta(nombre: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("estudio-69d-{}-{nombre}", std::process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("a stale test directory is removed");
    }
    dir
}

/// `prims` written as frame 0 by `sink` into `dir`, read back.
fn escrito(mut sink: impl FrameSink, dir: &Path, archivo: &str, prims: &[Prim2]) -> Vec<u8> {
    sink.frame(0, prims).expect("the frame is written");
    let bytes = fs::read(dir.join(archivo)).expect("the frame is read back");
    fs::remove_dir_all(dir).expect("the test directory is removed");
    bytes
}

// -------------------------------------------------------------- reparto --

#[test]
fn the_canvas_is_the_reel_s_and_the_view_is_it_in_image_units() {
    assert_eq!(LIENZO, (1080.0, 1920.0));
    assert_eq!((f64::from(RASTER.0), f64::from(RASTER.1)), LIENZO);
    assert!(
        ESCALA.to_bits() == 600f64.to_bits(),
        "600 px per image unit"
    );
    assert_eq!(VISTA, (LIENZO.0 / ESCALA, LIENZO.1 / ESCALA));
    assert_eq!(FIGURA_X, (92.0, 988.0));
    assert_eq!(FIGURA_Y, (250.0, 940.0));
}

#[test]
fn px_maps_the_image_window_onto_the_canvas_y_down() {
    for (p, want) in [
        (Pt2 { x: 0.0, y: 0.0 }, (540.0, 960.0)),
        (Pt2 { x: -0.9, y: 1.6 }, (0.0, 0.0)),
        (Pt2 { x: 0.9, y: -1.6 }, (1080.0, 1920.0)),
        (Pt2 { x: 0.5, y: 0.25 }, (840.0, 810.0)),
    ] {
        let got = px(p);
        assert!(
            (got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9,
            "{p:?}: want {want:?}, got {got:?}"
        );
    }
}

// --------------------------------------------------------------- layers --

#[test]
fn each_layer_draws_a_figure_and_no_two_layers_draw_the_same() {
    let cuadros: Vec<Vec<Prim2>> = CAPAS
        .iter()
        .map(|&c| cuadro(&estado(c, 0.0, 0.0), T))
        .collect();
    for (c, prims) in CAPAS.iter().zip(&cuadros) {
        assert!(!prims.is_empty(), "{c:?} draws the figure");
    }
    assert_ne!(cuadros[0], cuadros[1], "Piel and Musculo");
    assert_ne!(cuadros[0], cuadros[2], "Piel and RayosX");
    assert_ne!(cuadros[1], cuadros[2], "Musculo and RayosX");
}

#[test]
fn the_figure_follows_the_served_frame_and_the_camera() {
    let arriba = cuadro(&estado(Capa::Piel, 0.0, 0.0), T);
    let abajo = cuadro(&estado(Capa::Piel, 1.0, 0.0), T);
    let girada = cuadro(&estado(Capa::Piel, 0.0, 1.0), T);
    assert_ne!(arriba, abajo, "the deepest frame is not the standing one");
    assert_ne!(arriba, girada, "a turned camera sees the figure otherwise");
}

#[test]
fn every_drawn_point_lies_in_the_figure_s_region() {
    let mut casos = Vec::new();
    for c in CAPAS {
        for k in [0.0, 0.5, 1.0] {
            casos.push((c, k, 0.0));
        }
    }
    // A full turn, every 45°, standing and at the bottom.
    for paso in 1..8 {
        for k in [0.0, 1.0] {
            casos.push((Capa::Piel, k, f64::from(paso) * std::f64::consts::FRAC_PI_4));
        }
    }
    for (c, k, giro) in casos {
        let prims = figura(&estado(c, k, giro), T);
        assert!(!prims.is_empty(), "{c:?}, k {k}, turned {giro}: a figure");
        for p in puntos(&prims) {
            let (x, y) = px(p);
            assert!(
                (FIGURA_X.0..=FIGURA_X.1).contains(&x) && (FIGURA_Y.0..=FIGURA_Y.1).contains(&y),
                "{c:?}, k {k}, turned {giro}: ({x}, {y}) px is outside {FIGURA_X:?} × {FIGURA_Y:?}"
            );
        }
    }
}

// ------------------------------------------------- no figure (AC12) --

#[test]
fn without_an_answer_nothing_is_drawn() {
    let e = abrir();
    assert!(e.lugar.vigente.is_none(), "premise: no answer yet");
    assert!(cuadro(&e, T).is_empty());
}

#[test]
fn a_rejected_answer_draws_no_figure() {
    let e = servir(&abrir(), rechazada(), 0.0);
    for c in CAPAS {
        assert!(
            cuadro(&hacer(&e, Accion::Capa(c), 0.0), T).is_empty(),
            "{c:?}"
        );
    }
}

#[test]
fn a_refused_length_draws_no_figure_not_the_standard_body() {
    let r = sentadilla(100.0, &[]).1;
    let muslo = r
        .body_lengths
        .iter()
        .find(|m| m.key == "thigh")
        .expect("premise: a thigh")
        .value;
    for (clave, valor) in [("thigh", 0.3 * muslo), ("thigh", 0.0), ("trunk", 4.0)] {
        let e = servir(&abrir(), mutada(|r| largo(r, clave, valor)), 0.0);
        for c in CAPAS {
            assert!(
                figura(&hacer(&e, Accion::Capa(c), 0.0), T).is_empty(),
                "{clave} = {valor}, {c:?}: no figure"
            );
        }
    }
}

#[test]
fn a_missing_length_or_point_draws_no_figure() {
    let sin_tobillo = mutada(|r| {
        r["body_lengths"]
            .as_array_mut()
            .expect("body_lengths is an array")
            .retain(|m| m["key"] != "ankle_height");
    });
    let sin_cadera_al_fondo = mutada(|r| {
        let ultimo = r["frames"].as_array().expect("frames").len() - 1;
        r["frames"][ultimo]["points"]
            .as_array_mut()
            .expect("points is an array")
            .retain(|p| p["name"] != "hip");
    });
    for (que, respuesta, k) in [
        ("no ankle height", sin_tobillo, 0.0),
        ("no hip at the bottom", sin_cadera_al_fondo, 1.0),
    ] {
        let e = servir(&abrir(), respuesta, 0.0);
        let e = hacer(&e, Accion::Profundidad(k), 0.0);
        assert!(figura(&e, T).is_empty(), "{que}: no figure");
    }
}

#[test]
fn the_hip_missing_only_at_the_bottom_still_draws_the_standing_frame() {
    // The rejected use above is per frame, not per answer.
    let e = servir(
        &abrir(),
        mutada(|r| {
            let ultimo = r["frames"].as_array().expect("frames").len() - 1;
            r["frames"][ultimo]["points"]
                .as_array_mut()
                .expect("points is an array")
                .retain(|p| p["name"] != "hip");
        }),
        0.0,
    );
    assert!(!cuadro(&e, T).is_empty());
}

// ---------------------------------------------------------------- AC3 --

#[test]
fn equal_states_at_equal_instants_draw_equal_primitives() {
    for c in CAPAS {
        let (a, b) = (estado(c, 0.5, 0.3), estado(c, 0.5, 0.3));
        assert_eq!(a, b, "premise: two equal states, built apart");
        for t in [0.0, 0.25, 1.0, T] {
            assert_eq!(cuadro(&a, t), cuadro(&b, t), "{c:?} at {t}");
            assert_eq!(cuadro(&a, t), cuadro(&a, t), "{c:?} at {t}, twice");
        }
    }
    let jugando = hacer(&estado(Capa::Musculo, 0.0, 0.0), Accion::Reproducir, 0.0);
    for t in [0.3, 1.2, 2.0] {
        assert_eq!(
            cuadro(&jugando, t),
            cuadro(&jugando.clone(), t),
            "playing, {t}"
        );
    }
}

#[test]
fn equal_states_write_equal_svg_bytes() {
    for c in CAPAS {
        let prims = || cuadro(&estado(c, 1.0, 0.0), T);
        let escribir = |nombre: &str| {
            let dir = carpeta(&format!("svg-{c:?}-{nombre}"));
            let sink = SvgSink::with_view(&dir, RASTER, VISTA).expect("an SVG sink");
            escrito(sink, &dir, "frame_00000.svg", &prims())
        };
        let (a, b) = (escribir("a"), escribir("b"));
        assert!(!a.is_empty(), "{c:?}: an SVG");
        assert!(a == b, "{c:?}: two writes of equal states differ");
    }
}

#[test]
fn equal_states_write_equal_ppm_bytes() {
    // One frame, twice: a 1080 × 1920 raster is slow in a debug build.
    let prims = || cuadro(&estado(Capa::Musculo, 0.5, 0.0), T);
    let escribir = |nombre: &str| {
        let dir = carpeta(&format!("ppm-{nombre}"));
        let sink = PpmSink::with_view(&dir, RASTER, VISTA).expect("a PPM sink");
        escrito(sink, &dir, "frame_00000.ppm", &prims())
    };
    let (a, b) = (escribir("a"), escribir("b"));
    let cabecera = b"P6\n1080 1920\n255\n";
    assert!(a.starts_with(cabecera), "a 1080 × 1920 PPM");
    assert_eq!(a.len(), cabecera.len() + 1080 * 1920 * 3);
    assert!(a == b, "two writes of equal states differ");
}

#[test]
fn a_bodyweight_squat_serves_no_bar_and_still_draws_its_figure() {
    for (que, respuesta) in [("complete", completa(0.0)), ("stopped", detenida())] {
        for k in [0.0, 1.0] {
            let e = servir(&abrir(), respuesta.clone(), 0.0);
            let e = hacer(&e, Accion::Profundidad(k), 0.0);
            assert!(!cuadro(&e, T).is_empty(), "{que} at k = {k}: a figure");
        }
    }
}

#[test]
fn the_tallest_body_tested_still_fits_the_figure_s_region() {
    let (descripcion, rango) = sentadilla_a(2.10, 100.0);
    let alta = Respuesta::de_json(&a_json(&descripcion), &a_json(&rango))
        .expect("the core's squat parses");
    for k in [0.0, 1.0] {
        let e = servir(&abrir(), alta.clone(), 0.0);
        let e = hacer(&e, Accion::Profundidad(k), 0.0);
        let prims = figura(&e, T);
        assert!(!prims.is_empty(), "2.10 m, k {k}: a figure");
        for p in puntos(&prims) {
            let (x, y) = px(p);
            assert!(
                (FIGURA_X.0..=FIGURA_X.1).contains(&x) && (FIGURA_Y.0..=FIGURA_Y.1).contains(&y),
                "2.10 m, k {k}: ({x}, {y}) px is outside the region"
            );
        }
    }
}
