//! SPEC-0069 §2.10, §2.11a, slice 69-f3 — a bigger figure, the pill off its
//! feet. `colocacion::colocacion` fits the figure's scale to the served
//! body: from its lengths, its frame-0 ankle and a 2.2 m bar always assumed
//! (served or not), so one body has one scale whatever its load, bit for
//! bit. It is the largest scale at which the upright body and the bar fit
//! the figure's region (`reparto::FIGURA_X` × `FIGURA_Y`, 92–988 × 250–960
//! px) from any azimuth, with the floor on the region's bottom; the orbit's
//! centre (the frame-0 served hip) goes to `Colocacion::centro_px`. The help
//! pill moves to the app bar (96–126 pt), out of the scene.
//!
//! The sweep: every 15° of azimuth, at depths 0, ½ and 1, in the three
//! layers' end states, for bodies of 1.55, 1.75 and 1.95 m at 100 kg (648
//! frames). Its drawn points stay in the region, never meet the pill (in app
//! and reel), and fill at least 90 % of the region's limiting dimension. A
//! body length or the frame-0 ankle missing is a typed refusal naming it
//! (R-0069 AC12).

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;
mod figura_sola;
#[allow(dead_code)]
mod servido;

use std::f64::consts::TAU;
use std::panic::resume_unwind;
use std::sync::OnceLock;
use std::thread;

use estudio::ajuste::ErrorFigura;
use estudio::colocacion::{colocacion, Colocacion};
use estudio::reparto::{px, y_px, BARRA, FIGURA_X, FIGURA_Y};
use estudio::tablero::{piezas, Pieza};
use estudio::tempo::azimut_en;
use estudio::{textos, Accion, Capa, Estado, Modo, Rango, Respuesta};
use motoreel::{Prim2, Pt2, Seg};
use serde_json::Value;

use comun::{a_json, sentadilla, sentadilla_a};
use figura_sola::figura;
use servido::{completa, hacer, rechazada, servir};

/// The instant every frame is drawn at: well past every change's window.
const T: f64 = 10.0;

/// The load every sweep is served at, kg.
const CARGA_KG: f64 = 100.0;

/// The heights swept, m: short, standard, tall.
const ALTURAS: [f64; 3] = [1.55, 1.75, 1.95];

/// The standard body's height, m (`comun::ALTURA_M`).
const ESTANDAR_M: f64 = 1.75;

/// The depths swept: standing, half-way, the bottom.
const PROFUNDIDADES: [f64; 3] = [0.0, 0.5, 1.0];

/// The three layers.
const CAPAS: [Capa; 3] = [Capa::Piel, Capa::Musculo, Capa::RayosX];

/// The two modes.
const MODOS: [Modo; 2] = [Modo::App, Modo::Reel];

/// The sweep's azimuth step, degrees, and its azimuths over a full turn.
const PASO_GRADOS: u32 = 15;
const VUELTA: u32 = 360 / PASO_GRADOS;

/// The squat's initial view, degrees (`camara::vista_inicial`).
const VISTA_INICIAL_GRADOS: f64 = 125.0;

/// How far the pill keeps the figure, px: the x-ray glow and the strokes
/// reach past a drawn point.
const HOLGURA_PX: f64 = 8.0;

/// The fill the limiting dimension must reach.
const LLENADO: f64 = 0.90;

/// How far above the region's bottom the standing body's lowest point may
/// sit, px: 2 % of the region's height. The scale's bound takes the worst
/// depth and tilt at once and gives the served frames 0.05 m of room, so the
/// near sole lands 10–13 px over the bottom (SPEC-0069 §2.10).
const PISO_TOL_PX: f64 = 14.0;

/// The fixed scale before 69-f3, px per metre.
const ESCALA_FIJA: f64 = 300.0;

/// Every length §2.6's fit reads.
const LARGOS: [&str; 7] = [
    "thigh",
    "shank",
    "trunk",
    "upper_arm",
    "forearm",
    "ankle_height",
    "wrist_to_grip",
];

// -------------------------------------------------------------- helpers --

/// The squat with `kg` on the bar for a body `altura` m tall, as served and
/// parsed.
fn respuesta_a(altura: f64, kg: f64) -> Respuesta {
    let (d, r) = sentadilla_a(altura, kg);
    Respuesta::de_json(&a_json(&d), &a_json(&r)).expect("the core's squat parses")
}

/// The standard body's squat at [`CARGA_KG`] with its served range changed
/// by `cambio` before it is parsed: what a server answering otherwise sends.
fn mutado(cambio: impl FnOnce(&mut Value)) -> Rango {
    let (d, r) = sentadilla(CARGA_KG, &[]);
    let mut rango: Value = serde_json::from_str(&a_json(&r)).expect("the core's JSON");
    cambio(&mut rango);
    Respuesta::de_json(&a_json(&d), &rango.to_string())
        .expect("the changed squat still parses")
        .rango
}

/// `respuesta` served to the squat opened in `modo`, in `capa`, at depth
/// `k`, the camera at `grados` (absolute, 0 the front) by one turn from the
/// initial view.
fn estado(respuesta: &Respuesta, modo: Modo, capa: Capa, k: f64, grados: f64) -> Estado {
    let e = Estado::nuevo("back_squat", CARGA_KG, modo)
        .expect("the squat opens")
        .0;
    let e = servir(&e, respuesta.clone(), 0.0);
    let e = hacer(&e, Accion::Capa(capa), 0.0);
    let e = hacer(&e, Accion::Profundidad(k), 0.0);
    let e = hacer(
        &e,
        Accion::Girar((grados - VISTA_INICIAL_GRADOS).to_radians()),
        0.0,
    );
    let d = (azimut_en(&e, T) - grados.to_radians()).rem_euclid(TAU);
    assert!(
        d.min(TAU - d) < 1e-9,
        "premise: the camera at {grados}°, got {}°",
        azimut_en(&e, T).to_degrees()
    );
    e
}

/// Every image point a primitive carries, Bézier handles included: the
/// approach of `tests/cuadro.rs`'s `puntos` (each test crate keeps its own
/// scanners, as `tests/tablero.rs` does).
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

/// The figure `estado` draws at [`T`], every point in canvas px; never
/// empty.
fn figura_px(estado: &Estado, que: &str) -> Vec<(f64, f64)> {
    let prims = figura(estado, T);
    assert!(!prims.is_empty(), "{que}: a figure");
    puntos(&prims).into_iter().map(px).collect()
}

/// Whether `(x, y)` px lies in the figure's region, its edges included.
fn en_region((x, y): (f64, f64)) -> bool {
    (FIGURA_X.0..=FIGURA_X.1).contains(&x) && (FIGURA_Y.0..=FIGURA_Y.1).contains(&y)
}

/// A rectangle in canvas px, y down.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

impl Rect {
    /// The box of `pts`; `None` for no points.
    fn de(pts: &[(f64, f64)]) -> Option<Rect> {
        let (&(x, y), resto) = pts.split_first()?;
        Some(resto.iter().fold(
            Rect {
                x0: x,
                y0: y,
                x1: x,
                y1: y,
            },
            |r, &(x, y)| Rect {
                x0: r.x0.min(x),
                y0: r.y0.min(y),
                x1: r.x1.max(x),
                y1: r.y1.max(y),
            },
        ))
    }

    /// The smallest rectangle holding both.
    fn union(self, o: Rect) -> Rect {
        Rect {
            x0: self.x0.min(o.x0),
            y0: self.y0.min(o.y0),
            x1: self.x1.max(o.x1),
            y1: self.y1.max(o.y1),
        }
    }

    /// Grown by `d` px on each side.
    fn crecido(self, d: f64) -> Rect {
        Rect {
            x0: self.x0 - d,
            y0: self.y0 - d,
            x1: self.x1 + d,
            y1: self.y1 + d,
        }
    }

    /// Whether `(x, y)` lies in it, its edges included.
    fn contiene(self, (x, y): (f64, f64)) -> bool {
        (self.x0..=self.x1).contains(&x) && (self.y0..=self.y1).contains(&y)
    }
}

/// The pill's background in `ps`: the one `Pieza::Fondo` under the pill's
/// text (its anchor inside the background).
fn pastilla(ps: &[Pieza], que: &str) -> Rect {
    let es_de_la_pastilla =
        |t: &str| [textos::ARRASTRA, textos::PASTILLA, textos::PASTILLA_COLOR].contains(&t);
    let anclas: Vec<(f64, f64)> = ps
        .iter()
        .filter_map(|p| match p {
            Pieza::Texto {
                texto, x_px, y_px, ..
            } if es_de_la_pastilla(texto) => Some((*x_px, *y_px)),
            _ => None,
        })
        .collect();
    let [ancla] = anclas.as_slice() else {
        panic!("{que}: one pill text, not {anclas:?}");
    };
    let fondos: Vec<Rect> = ps
        .iter()
        .filter_map(|p| match p {
            Pieza::Fondo {
                x_px,
                y_px,
                ancho_px,
                alto_px,
                ..
            } => Some(Rect {
                x0: *x_px,
                y0: *y_px,
                x1: x_px + ancho_px,
                y1: y_px + alto_px,
            }),
            _ => None,
        })
        .filter(|r| r.contiene(*ancla))
        .collect();
    match fondos.as_slice() {
        [uno] => *uno,
        otros => panic!("{que}: one background under the pill's text, not {otros:?}"),
    }
}

/// The placement `colocacion` gives `rango`, which must have one.
fn colocado(rango: &Rango, que: &str) -> Colocacion {
    colocacion(rango).unwrap_or_else(|e| panic!("{que}: placed, not refused: {e}"))
}

// ------------------------------------------------------------- the sweep --

/// One case of the sweep, summarized: its frame is drawn once, the tests
/// read this.
#[derive(Debug)]
struct Caso {
    /// Its name, for the assertions.
    que: String,
    /// Its depth.
    k: f64,
    /// The drawn points' box, px.
    caja: Rect,
    /// A drawn point outside the figure's region, px, if any.
    fuera: Option<(f64, f64)>,
    /// The pill in each mode.
    pastillas: [Pastilla; 2],
}

/// The pill of one mode in one case.
#[derive(Clone, Copy, Debug)]
struct Pastilla {
    /// The mode.
    modo: Modo,
    /// The pill's background, px.
    rect: Rect,
    /// A drawn point inside it grown by [`HOLGURA_PX`], if any.
    dentro: Option<(f64, f64)>,
}

/// The case of `respuesta`'s body (`altura` m) in `capa`, at depth `k`, the
/// camera at `grados`. The figure is the app's: the reel draws the same one
/// (`the_pill_never_overlaps_the_figure` checks it); each mode's pill is its
/// own.
fn caso(respuesta: &Respuesta, altura: f64, capa: Capa, k: f64, grados: f64) -> Caso {
    let que = format!("{altura} m, {capa:?}, k {k}, {grados}°");
    let app = estado(respuesta, Modo::App, capa, k, grados);
    let pts = figura_px(&app, &que);
    let contorno = Rect::de(&pts).unwrap_or_else(|| panic!("{que}: drawn points"));
    let fuera = pts.iter().copied().find(|&p| !en_region(p));
    let pastillas = MODOS.map(|modo| {
        let e = match modo {
            Modo::App => app.clone(),
            Modo::Reel => estado(respuesta, modo, capa, k, grados),
        };
        let rect = pastilla(&piezas(&e, T), &format!("{que}, {modo:?}"));
        let zona = rect.crecido(HOLGURA_PX);
        Pastilla {
            modo,
            rect,
            dentro: pts.iter().copied().find(|&p| zona.contiene(p)),
        }
    });
    Caso {
        que,
        k,
        caja: contorno,
        fuera,
        pastillas,
    }
}

/// Every case for the body `altura` m tall at [`CARGA_KG`]: one thread per
/// layer and depth, each turning the camera a full turn.
fn medir(altura: f64) -> Vec<Caso> {
    let respuesta = respuesta_a(altura, CARGA_KG);
    let respuesta = &respuesta;
    thread::scope(|s| {
        let hilos: Vec<_> = CAPAS
            .iter()
            .flat_map(|&capa| PROFUNDIDADES.iter().map(move |&k| (capa, k)))
            .map(|(capa, k)| {
                s.spawn(move || {
                    (0..VUELTA)
                        .map(|i| caso(respuesta, altura, capa, k, f64::from(i * PASO_GRADOS)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hilos
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_else(|e| resume_unwind(e)))
            .collect()
    })
}

/// The sweep of the body `altura` m tall (one of [`ALTURAS`]), measured once.
fn barrido(altura: f64) -> &'static [Caso] {
    static BARRIDOS: [OnceLock<Vec<Caso>>; 3] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];
    let i = ALTURAS
        .iter()
        .position(|a| a.to_bits() == altura.to_bits())
        .unwrap_or_else(|| panic!("premise: {altura} m is a swept height"));
    BARRIDOS[i].get_or_init(|| medir(altura))
}

/// Every height's sweep, the heights measured in parallel.
fn barridos() -> [(f64, &'static [Caso]); 3] {
    thread::scope(|s| {
        ALTURAS
            .map(|a| s.spawn(move || (a, barrido(a))))
            .map(|h| h.join().unwrap_or_else(|e| resume_unwind(e)))
    })
}

/// `respuesta`'s figure, `que`, at depths `ks` in every layer, every
/// `paso` degrees: every drawn point in the region. One thread per layer.
fn cabe(respuesta: &Respuesta, que: &str, ks: &[f64], paso: u32) {
    thread::scope(|s| {
        let hilos = CAPAS.map(|capa| {
            s.spawn(move || {
                for &k in ks {
                    for i in 0..360 / paso {
                        let grados = f64::from(i * paso);
                        let que = format!("{que}, {capa:?}, k {k}, {grados}°");
                        let e = estado(respuesta, Modo::App, capa, k, grados);
                        if let Some((x, y)) =
                            figura_px(&e, &que).into_iter().find(|&p| !en_region(p))
                        {
                            panic!("{que}: ({x}, {y}) px is outside {FIGURA_X:?} × {FIGURA_Y:?}");
                        }
                    }
                }
            })
        });
        for h in hilos {
            h.join().unwrap_or_else(|e| resume_unwind(e));
        }
    });
}

// -------------------------------------------------------------- the pill --

#[test]
fn the_pill_never_overlaps_the_figure() {
    // Premise: the reel draws the app's figure, so one render serves both
    // modes' pills.
    let estandar = completa(CARGA_KG);
    for capa in CAPAS {
        for k in [0.0, 1.0] {
            let que = format!("{ESTANDAR_M} m, {capa:?}, k {k}");
            let (app, reel) = (
                estado(&estandar, Modo::App, capa, k, 0.0),
                estado(&estandar, Modo::Reel, capa, k, 0.0),
            );
            assert_eq!(
                figura(&app, T),
                figura(&reel, T),
                "premise, {que}: the reel draws the app's figure"
            );
        }
    }
    let (barra_arriba, barra_abajo) = (y_px(BARRA.desde_pt), y_px(BARRA.hasta_pt));
    for (_, casos) in barridos() {
        for c in casos {
            for Pastilla { modo, rect, dentro } in c.pastillas {
                let que = format!("{}, {modo:?}", c.que);
                assert!(
                    barra_arriba <= rect.y0 && rect.y1 <= barra_abajo,
                    "premise, {que}: the pill {rect:?} lies in the app bar, \
                     {barra_arriba}–{barra_abajo} px"
                );
                assert!(
                    rect.y1 <= FIGURA_Y.0,
                    "premise, {que}: the pill {rect:?} lies above the figure's region"
                );
                if let Some((x, y)) = dentro {
                    panic!(
                        "{que}: the figure's ({x}, {y}) px lies within {HOLGURA_PX} px of the \
                         pill {rect:?}"
                    );
                }
            }
        }
    }
}

// ------------------------------------------------------------ the region --

#[test]
fn the_figure_stays_inside_its_region() {
    for (_, casos) in barridos() {
        for c in casos {
            if let Some((x, y)) = c.fuera {
                panic!(
                    "{}: ({x}, {y}) px is outside {FIGURA_X:?} × {FIGURA_Y:?}",
                    c.que
                );
            }
        }
    }
}

#[test]
fn the_figure_fills_its_region() {
    let (ancho, alto) = (FIGURA_X.1 - FIGURA_X.0, FIGURA_Y.1 - FIGURA_Y.0);
    for (altura, casos) in barridos() {
        let caja = casos
            .iter()
            .map(|c| c.caja)
            .reduce(Rect::union)
            .unwrap_or_else(|| panic!("premise: {altura} m has cases"));
        let (en_x, en_y) = ((caja.x1 - caja.x0) / ancho, (caja.y1 - caja.y0) / alto);
        assert!(
            en_x.max(en_y) >= LLENADO,
            "{altura} m: the figure's box {caja:?} fills {:.1} % of the region's width and \
             {:.1} % of its height; the larger must reach {:.0} %",
            en_x * 100.0,
            en_y * 100.0,
            LLENADO * 100.0
        );
    }
}

#[test]
fn the_tallest_body_tested_still_fits() {
    cabe(&respuesta_a(2.10, CARGA_KG), "2.10 m", &[0.0, 1.0], 45);
}

#[test]
fn every_offered_load_still_fits_the_standard_body_s_one_scale() {
    // The scale ignores the load, so the figure must fit at every load the
    // screen offers: none (no bar served, the arms forward) to the largest
    // (`limites::carga_maxima`).
    let maxima = estudio::limites::carga_maxima("back_squat").expect("the squat has a maximum");
    for kg in [0.0, maxima] {
        cabe(&completa(kg), &format!("{kg} kg"), &[0.0, 1.0], 45);
    }
}

/// Bodies the table does not make, every 30°, standing and at the bottom,
/// in every layer: the squat's premise (no served frame leaves the upright
/// body's bounds) holds off the table's proportions and with a stiff ankle,
/// which leans the trunk most.
#[test]
fn bodies_off_the_table_s_proportions_still_fit() {
    let cuerpos: [(&str, &[(&str, f64)]); 3] = [
        ("a long trunk", &[("trunk", 0.62), ("thigh", 0.38)]),
        ("a long thigh", &[("thigh", 0.52), ("trunk", 0.45)]),
        ("a stiff ankle", &[("dorsiflexion_deg", 30.0)]),
    ];
    for (que, medidas) in cuerpos {
        let (d, r) = sentadilla(CARGA_KG, medidas);
        let respuesta =
            Respuesta::de_json(&a_json(&d), &a_json(&r)).expect("the core's squat parses");
        assert!(
            !respuesta.rango.frames.is_empty(),
            "premise, {que}: the squat serves frames"
        );
        cabe(&respuesta, que, &[0.0, 1.0], 30);
    }
}

/// The bar reaches farthest when it is nearly empty: a short body, where the
/// bar's width sets the scale, still fits at 0.5 kg, every 15°, half-way
/// and at the bottom.
#[test]
fn a_near_empty_bar_still_fits_a_short_body() {
    cabe(&respuesta_a(1.55, 0.5), "1.55 m, 0.5 kg", &[0.5, 1.0], 15);
}

/// The bound's premise on the served data: the bar rides within
/// `ALCANCE_BARRA` = 0.3 of the leg (`thigh` + `shank`) of the first frame's
/// ankle (the upright hip's vertical) in every frame, at every height and
/// load swept. A near-empty bar reaches farthest.
#[test]
fn the_served_bar_stays_within_the_bound_s_reach() {
    for altura in [1.40, 1.55, 1.75, 1.95, 2.10, 2.20] {
        for kg in [0.5, 20.0, CARGA_KG, 200.0] {
            let rango = respuesta_a(altura, kg).rango;
            let x = |i: usize, nombre: &str| {
                rango.frames[i]
                    .points
                    .iter()
                    .find(|p| p.name == nombre)
                    .map(|p| p.at.x)
            };
            let tobillo = x(0, "ankle").expect("premise: a frame-0 ankle");
            let pierna: f64 = rango
                .body_lengths
                .iter()
                .filter(|m| m.key == "thigh" || m.key == "shank")
                .map(|m| m.value)
                .sum();
            for i in 0..rango.frames.len() {
                let barra = x(i, "bar").expect("premise: a loaded squat serves its bar");
                assert!(
                    (barra - tobillo).abs() <= 0.3 * pierna,
                    "{altura} m, {kg} kg, frame {i}: the bar at {barra} m is {} of the leg from the ankle",
                    (barra - tobillo).abs() / pierna
                );
            }
        }
    }
}

/// The place is computed once, when `aplicar` accepts an answer, from that
/// answer's body: `Lugar::colocada` is `colocacion` of `vigente`'s range,
/// and nothing before an answer.
#[test]
fn an_accepted_answer_brings_its_place() {
    let abierto = servido::abrir();
    assert_eq!(abierto.lugar.colocada, None, "no answer, no place");
    let respuesta = respuesta_a(1.55, CARGA_KG);
    let e = servir(&abierto, respuesta.clone(), 0.0);
    assert_eq!(
        e.lugar.colocada,
        Some(colocacion(&respuesta.rango)),
        "the place of the served body"
    );
    // A turn, a depth and a layer keep it.
    let e = hacer(&e, Accion::Girar(1.0), 1.0);
    let e = hacer(&e, Accion::Profundidad(1.0), 1.0);
    let e = hacer(&e, Accion::Capa(Capa::RayosX), 1.0);
    assert_eq!(e.lugar.colocada, Some(colocacion(&respuesta.rango)));
}

/// A stale answer (its ficha not the one awaited) is dropped with its place.
#[test]
fn a_stale_answer_does_not_move_the_place() {
    let e = servir(&servido::abrir(), respuesta_a(1.55, CARGA_KG), 0.0);
    let antes = e.lugar.colocada.clone();
    let (e, _) = estudio::aplicar(
        &e,
        Accion::Datos {
            ficha: estudio::Ficha(9999),
            respuesta: std::sync::Arc::new(respuesta_a(1.95, CARGA_KG)),
        },
        2.0,
    )
    .expect("a stale answer is accepted and dropped");
    assert_eq!(e.lugar.colocada, antes);
}

// ------------------------------------------------------------- the scale --

#[test]
fn one_body_has_one_scale_whatever_the_load() {
    let cargas = [0.0, 20.0, CARGA_KG, 250.0];
    let mut todas = Vec::new();
    for kg in cargas {
        todas.push((
            format!("sentadilla_a({ESTANDAR_M}, {kg})"),
            colocado(&respuesta_a(ESTANDAR_M, kg).rango, &format!("{kg} kg")),
        ));
        todas.push((
            format!("completa({kg})"),
            colocado(&completa(kg).rango, &format!("standard, {kg} kg")),
        ));
    }
    let (primera, base) = &todas[0];
    for (que, c) in &todas {
        assert!(
            c.px_por_m.to_bits() == base.px_por_m.to_bits()
                && c.piso_px.to_bits() == base.piso_px.to_bits(),
            "{que}: {c:?} differs from {primera}'s {base:?}"
        );
    }
}

#[test]
fn later_frames_do_not_move_the_placement() {
    // Only frame 0's ankle places the body: no later frame's points count.
    let base = colocado(&completa(CARGA_KG).rango, "standard");
    let sin_tobillos = mutado(|r| {
        for f in r["frames"]
            .as_array_mut()
            .expect("frames is an array")
            .iter_mut()
            .skip(1)
        {
            f["points"]
                .as_array_mut()
                .expect("points is an array")
                .retain(|p| p["name"] != "ankle");
        }
    });
    let c = colocado(&sin_tobillos, "no ankle after frame 0");
    assert!(
        c.px_por_m.to_bits() == base.px_por_m.to_bits()
            && c.piso_px.to_bits() == base.piso_px.to_bits(),
        "{c:?} differs from {base:?}"
    );
}

#[test]
fn the_figure_is_bigger_than_the_fixed_scale_was() {
    let escalas = ALTURAS.map(|a| {
        let c = colocado(&respuesta_a(a, CARGA_KG).rango, &format!("{a} m"));
        assert!(
            c.px_por_m.is_finite() && c.px_por_m > ESCALA_FIJA,
            "{a} m: {} px/m is not above the fixed {ESCALA_FIJA}",
            c.px_por_m
        );
        (a, c.px_por_m)
    });
    for par in escalas.windows(2) {
        let ((baja, s_baja), (alta, s_alta)) = (par[0], par[1]);
        assert!(
            s_baja >= s_alta,
            "{alta} m gets {s_alta} px/m, more than {baja} m's {s_baja}"
        );
    }
}

#[test]
fn the_orbit_s_centre_goes_to_the_region_s_middle_at_its_height_over_the_floor() {
    assert_eq!(
        f64::midpoint(FIGURA_X.0, FIGURA_X.1).to_bits(),
        540.0_f64.to_bits(),
        "premise: 540 px is the region's middle"
    );
    let c = Colocacion {
        px_por_m: 400.0,
        piso_px: 950.0,
    };
    for (centro, want) in [
        ([0.0, 1.0, 0.2], (540.0_f64, 550.0_f64)),
        ([0.0, 0.0, 0.0], (540.0, 950.0)),
        ([0.3, 0.5, -0.1], (540.0, 750.0)),
    ] {
        let got = c.centro_px(centro);
        assert!(
            got.0.to_bits() == want.0.to_bits() && got.1.to_bits() == want.1.to_bits(),
            "{centro:?}: want {want:?}, got {got:?}"
        );
    }
}

// ------------------------------------------------------------- the floor --

#[test]
fn the_floor_is_on_the_region_s_bottom() {
    let mut cuerpos: Vec<(String, Rango)> = ALTURAS
        .iter()
        .map(|&a| (format!("{a} m"), respuesta_a(a, CARGA_KG).rango))
        .collect();
    cuerpos.push(("standard".to_owned(), completa(CARGA_KG).rango));
    for (que, rango) in &cuerpos {
        let c = colocado(rango, que);
        assert!(
            FIGURA_Y.0 < c.piso_px && c.piso_px <= FIGURA_Y.1,
            "{que}: the floor at {} px is not in the region's {FIGURA_Y:?}",
            c.piso_px
        );
    }

    // The 1.75 m sweep is the standard body's.
    assert_eq!(
        respuesta_a(ESTANDAR_M, CARGA_KG).rango,
        completa(CARGA_KG).rango,
        "premise: the {ESTANDAR_M} m body is the standard one"
    );
    let casos = barrido(ESTANDAR_M);
    let de_pie: Vec<&Caso> = casos
        .iter()
        .filter(|c| c.k.to_bits() == 0.0_f64.to_bits())
        .collect();
    assert_eq!(
        de_pie.len(),
        CAPAS.len() * usize::try_from(VUELTA).expect("a small count"),
        "premise: every layer, a full turn, standing"
    );
    let abajo = de_pie
        .iter()
        .map(|c| c.caja.y1)
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        (FIGURA_Y.1 - abajo).abs() <= PISO_TOL_PX,
        "standing, over a full turn, the lowest drawn point is at {abajo} px, not within \
         {PISO_TOL_PX} px of the region's bottom {} px",
        FIGURA_Y.1
    );
}

// -------------------------------------------------------- refusals (AC12) --

#[test]
fn a_missing_length_is_a_refusal_naming_its_key() {
    for clave in LARGOS {
        let r = mutado(|r| {
            r["body_lengths"]
                .as_array_mut()
                .expect("body_lengths is an array")
                .retain(|m| m["key"] != clave);
        });
        let error = colocacion(&r).expect_err(&format!("without `{clave}` there is no placement"));
        assert_eq!(
            error,
            ErrorFigura::Falta {
                clave: clave.to_owned()
            },
            "without `{clave}`"
        );
        assert!(
            error.to_string().contains(clave),
            "«{error}» names `{clave}`"
        );
    }
}

#[test]
fn a_missing_frame_zero_ankle_is_a_refusal_naming_it() {
    let r = mutado(|r| {
        r["frames"][0]["points"]
            .as_array_mut()
            .expect("points is an array")
            .retain(|p| p["name"] != "ankle");
    });
    let error = colocacion(&r).expect_err("without frame 0's ankle there is no placement");
    assert_eq!(
        error,
        ErrorFigura::Falta {
            clave: "ankle".to_owned()
        }
    );
    assert!(
        error.to_string().contains("ankle"),
        "«{error}» names `ankle`"
    );
}

#[test]
fn a_rejected_range_has_no_frame_zero_ankle_to_stand_on() {
    let r = rechazada().rango;
    assert!(
        !r.body_lengths.is_empty(),
        "premise: a rejected range still serves its lengths"
    );
    assert_eq!(
        colocacion(&r),
        Err(ErrorFigura::Falta {
            clave: "ankle".to_owned()
        })
    );
}
