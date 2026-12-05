//! SPEC-0069 §2.7, §2.9, §2.11, slice 69-f2a — the board, as data first
//! (`tablero::piezas`: texts and step bars in canvas px, y down) and then
//! drawn (`tablero::dibujar`: texts through `letras::texto`, bars as filled
//! rects); `cuadro` draws it over the figure.
//!
//! - The header by layer, and the «no es activación» pill that stays in
//!   `Musculo` (R-0069 AC13).
//! - The hip and knee rows say both legs and show the served moment at the
//!   drawn frame (`tempo::cuadro_en`), as served: never doubled, halved or
//!   signed (AC15).
//! - Each row's bar is its moment's step on the exercise's scale; a moment
//!   above it keeps its real number and is marked «fuera de escala» (AC16).
//! - Every other served moment is named, uncoloured, on one compact line in
//!   the app only, in `reparto::SIN_COLOR` (§2.7; owner, 2026-12-04).
//! - The legend is the scale and the provenance label (AC17).
//! - The work line only in the app and only when `work_j` is served (AC19).
//! - No clinical word anywhere (AC20).
//! - Every piece in its README band, at its size, in a solid token, within
//!   the canvas, U+202F before every unit; nothing of the board at or below
//!   1460 px in reel mode, where it equals the app's (AC21, AC22).
//! - Equal state and instant give equal pieces and primitives; no answer
//!   drawn, no board (AC3, AC18).

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;
#[allow(dead_code)]
mod servido;

use std::sync::OnceLock;

use estudio::escala::{nivel, PASOS};
use estudio::letras::{ancho, con_unidad, miles, texto, Cara};
use estudio::reparto::{
    self, px, y_px, Franja, ENCABEZADO_PT, ESCALA, ESCALA_Y_PROCEDENCIA, ETIQUETA_PT, FILA_CADERA,
    FILA_RODILLA, LECTURA_PT, LIENZO, LIENZO_APP, LIMITE_REEL_PX, SIN_COLOR, SOLO_APP, TABLERO_PT,
};
use estudio::tablero::{dibujar, piezas, Pieza};
use estudio::textos::{self, corto, fila, todos};
use estudio::{cuadro, tempo, tokens, Accion, Articulacion, Capa, Estado, Modo, Respuesta};
use motoreel::{Align, Fill, Paint, Prim2, Pt2, Rgb, Seg};
use serde_json::{json, Value};

use comun::{a_json, sentadilla};
use servido::{hacer, rechazada, servir, CUADROS_DETENIDA};

/// The instant every board is drawn at: past every layer's animation.
const T: f64 = 10.0;

/// The squat's scale, N·m (`escala::escala`, §2.8).
const ESCALA_NM: f64 = 850.0;

/// The narrow no-break space (U+202F).
const FINO: char = '\u{202F}';

/// Rounding in a computed px.
const TOL: f64 = 1e-9;

/// The three layers.
const CAPAS: [Capa; 3] = [Capa::Piel, Capa::Musculo, Capa::RayosX];

/// The two modes.
const MODOS: [Modo; 2] = [Modo::App, Modo::Reel];

/// The loads every sweep is served at, kg: none, the README's, the
/// screen's largest.
const CARGAS: [f64; 3] = [0.0, 100.0, 200.0];

/// The depths every sweep is drawn at: standing, half-way, the bottom.
const PROFUNDIDADES: [f64; 3] = [0.0, 0.5, 1.0];

/// The compact line's own words (SPEC-0069 §2.7, the owner's example).
const SIN_COLOR_TXT: &str = "sin color";

/// What the screen must say while there is colour (AC13).
const NO_ES_ACTIVACION: &str = "no es activación";

/// AC20's words, case- and accent-folded (R-0045 AC14): safety, injury,
/// prevention, diagnosis, treatment, rehabilitation, therapy, pain,
/// prescription.
const CLINICAS: [&str; 13] = [
    "es seguro",
    "seguro",
    "lesion",
    "lesiones",
    "previene",
    "prevenir",
    "diagnostic",
    "tratamiento",
    "rehabilitacion",
    "terapia",
    "terapeut",
    "dolor",
    "prescri",
];

/// The units a number on the board may carry.
const UNIDADES: [&str; 4] = ["N·m", "J", "W", "kg"];

// --------------------------------------------------------------- states --

/// The complete standard-body squat at `kg`, computed once per load.
fn completa(kg: f64) -> Respuesta {
    static RESPUESTAS: OnceLock<Vec<Respuesta>> = OnceLock::new();
    let todas = RESPUESTAS.get_or_init(|| CARGAS.iter().map(|&kg| servido::completa(kg)).collect());
    CARGAS
        .iter()
        .position(|&c| c.to_bits() == kg.to_bits())
        .map_or_else(|| servido::completa(kg), |i| todas[i].clone())
}

/// The squat at `kg` in `modo`, its request in flight, no answer yet.
fn abierto(modo: Modo, kg: f64) -> Estado {
    Estado::nuevo("back_squat", kg, modo)
        .expect("the squat opens")
        .0
}

/// `respuesta` served to the squat opened at `kg` in `modo`, in `capa`, at
/// depth `k`.
fn con(respuesta: &Respuesta, modo: Modo, kg: f64, capa: Capa, k: f64) -> Estado {
    let e = servir(&abierto(modo, kg), respuesta.clone(), 0.0);
    let e = hacer(&e, Accion::Capa(capa), 0.0);
    hacer(&e, Accion::Profundidad(k), 0.0)
}

/// The complete squat at `kg`, in `modo` and `capa`, at depth `k`.
fn estado(modo: Modo, kg: f64, capa: Capa, k: f64) -> Estado {
    con(&completa(kg), modo, kg, capa, k)
}

/// The standard squat at 100 kg as served: its description and range JSON,
/// computed once.
fn servida_100() -> &'static (String, Value) {
    static SERVIDA: OnceLock<(String, Value)> = OnceLock::new();
    SERVIDA.get_or_init(|| {
        let (d, r) = sentadilla(100.0, &[]);
        let rango = serde_json::from_str(&a_json(&r)).expect("the core's JSON");
        (a_json(&d), rango)
    })
}

/// The standard squat at 100 kg with its served range changed by `cambio`.
fn mutada(cambio: impl FnOnce(&mut Value)) -> Respuesta {
    let (d, rango) = servida_100();
    let mut rango = rango.clone();
    cambio(&mut rango);
    Respuesta::de_json(d, &rango.to_string()).expect("the changed squat still parses")
}

/// The stopped range (`servido::detenida`), computed once.
fn detenida() -> Respuesta {
    static DETENIDA: OnceLock<Respuesta> = OnceLock::new();
    DETENIDA.get_or_init(servido::detenida).clone()
}

/// Every frame's moment at `joint` set to `nm`, resisted by `resisting`.
fn fijar_momento(rango: &mut Value, joint: &str, resisting: &str, nm: f64) {
    for cuadro in rango["frames"].as_array_mut().expect("frames is an array") {
        let m = cuadro["moments"]
            .as_array_mut()
            .expect("moments is an array")
            .iter_mut()
            .find(|m| m["joint"] == joint)
            .unwrap_or_else(|| panic!("premise: `{joint}` is served"));
        m["moment"] = nm.into();
        m["resisting"] = resisting.into();
    }
}

/// The squat at 100 kg with every frame's `joint` moment at `nm`.
fn con_momento(joint: &str, resisting: &str, nm: f64) -> Respuesta {
    mutada(|r| fijar_momento(r, joint, resisting, nm))
}

/// The moment at `art` of the frame drawn at `t`, N·m as served.
fn momento(e: &Estado, t: f64, art: Articulacion) -> f64 {
    let r = e.lugar.vigente.as_deref().expect("premise: an answer");
    let i = tempo::cuadro_en(e, t).expect("premise: a drawn frame");
    r.rango.frames[i]
        .moments
        .iter()
        .find(|m| m.joint == art)
        .unwrap_or_else(|| panic!("premise: {art:?} is served"))
        .moment
}

/// Every state the sweeps check, named: both modes, the three layers, the
/// three loads and depths; an over-scale answer; a stopped range. Built
/// once.
fn barrido() -> &'static [(String, Estado)] {
    static BARRIDO: OnceLock<Vec<(String, Estado)>> = OnceLock::new();
    BARRIDO.get_or_init(|| {
        let fuera = mutada(|r| {
            fijar_momento(r, "hip", "hip_extensors", 900.0);
            fijar_momento(r, "knee", "knee_flexors", -1000.0);
        });
        let mut todos = Vec::new();
        for modo in MODOS {
            for capa in CAPAS {
                for kg in CARGAS {
                    for k in PROFUNDIDADES {
                        todos.push((
                            format!("{modo:?} {capa:?} {kg} kg k={k}"),
                            estado(modo, kg, capa, k),
                        ));
                    }
                }
                todos.push((
                    format!("{modo:?} {capa:?} over scale"),
                    con(&fuera, modo, 100.0, capa, 1.0),
                ));
                todos.push((
                    format!("{modo:?} {capa:?} stopped"),
                    con(&detenida(), modo, 0.0, capa, 1.0),
                ));
            }
        }
        todos
    })
}

// --------------------------------------------------------------- pieces --

/// A text piece, borrowed.
#[derive(Clone, Copy, Debug)]
struct Txt<'a> {
    texto: &'a str,
    cara: Cara,
    pt: f64,
    x: f64,
    y: f64,
    alinea: Align,
    color: Rgb,
}

/// A bar piece.
#[derive(Clone, Copy, Debug)]
struct Bar {
    y: f64,
    paso: u8,
    fuera: bool,
}

fn textos_de(ps: &[Pieza]) -> Vec<Txt<'_>> {
    ps.iter()
        .filter_map(|p| match p {
            Pieza::Texto {
                texto,
                cara,
                pt,
                x_px,
                y_px: y,
                alinea,
                color,
            } => Some(Txt {
                texto,
                cara: *cara,
                pt: *pt,
                x: *x_px,
                y: *y,
                alinea: *alinea,
                color: *color,
            }),
            Pieza::Barra { .. } => None,
        })
        .collect()
}

fn barras_de(ps: &[Pieza]) -> Vec<Bar> {
    ps.iter()
        .filter_map(|p| match p {
            Pieza::Barra {
                y_px: y,
                paso,
                fuera_de_escala,
                ..
            } => Some(Bar {
                y: *y,
                paso: *paso,
                fuera: *fuera_de_escala,
            }),
            Pieza::Texto { .. } => None,
        })
        .collect()
}

/// A piece's baseline (a text) or top (a bar), canvas px.
fn y_de(p: &Pieza) -> f64 {
    match p {
        Pieza::Texto { y_px: y, .. } | Pieza::Barra { y_px: y, .. } => *y,
    }
}

/// Whether `y` (canvas px) lies in `f`, its ends included.
fn en_franja(y: f64, f: Franja) -> bool {
    y_px(f.desde_pt) - TOL <= y && y <= y_px(f.hasta_pt) + TOL
}

/// The one text piece containing `aguja`.
fn el_que_dice<'a>(ps: &'a [Pieza], aguja: &str, que: &str) -> Txt<'a> {
    let hallados: Vec<Txt<'a>> = textos_de(ps)
        .into_iter()
        .filter(|t| t.texto.contains(aguja))
        .collect();
    match hallados.as_slice() {
        [uno] => *uno,
        otros => panic!(
            "{que}: {} text pieces contain «{aguja}», not one: {otros:?}",
            otros.len()
        ),
    }
}

/// Whether some text piece contains `aguja`.
fn alguno_dice(ps: &[Pieza], aguja: &str) -> bool {
    textos_de(ps).iter().any(|t| t.texto.contains(aguja))
}

/// `nm` as the board writes it: its size, rounded to a whole number, its
/// digit groups split by U+202F (brand/notation.md).
fn cifra(nm: f64) -> String {
    // The served numbers in these tests are finite and below 10⁶.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    miles(nm.abs().round() as u64)
}

/// Whether `s` shows `valor` rounded, with its unit after U+202F, as a whole
/// number (not the tail of a longer one).
fn dice(s: &str, valor: f64, unidad: &str) -> bool {
    let aguja = con_unidad(&cifra(valor), unidad);
    s.match_indices(&aguja).any(|(i, _)| {
        s[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_ascii_digit() && c != '.' && c != ',')
    })
}

/// Whether a text piece whose baseline lies in `franja` shows `valor`.
fn muestra_en(ps: &[Pieza], franja: Franja, valor: f64, unidad: &str) -> bool {
    textos_de(ps)
        .iter()
        .any(|t| en_franja(t.y, franja) && dice(t.texto, valor, unidad))
}

/// The one bar whose top lies in `franja`.
fn barra_en(ps: &[Pieza], franja: Franja, que: &str) -> Bar {
    let hallados: Vec<Bar> = barras_de(ps)
        .into_iter()
        .filter(|b| en_franja(b.y, franja))
        .collect();
    match hallados.as_slice() {
        [una] => *una,
        otras => panic!("{que}: {} bars in {franja:?}: {otras:?}", otras.len()),
    }
}

/// The text pieces in `franja`.
fn textos_en(ps: &[Pieza], franja: Franja) -> Vec<String> {
    textos_de(ps)
        .iter()
        .filter(|t| en_franja(t.y, franja))
        .map(|t| t.texto.to_owned())
        .collect()
}

// -------------------------------------------------------------- scanners --

/// `s` lower-cased with its accents dropped.
fn plegar(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            otra => otra,
        })
        .collect()
}

/// The clinical word `s` contains, if any (AC20).
fn clinica(s: &str) -> Option<&'static str> {
    let plegado = plegar(s);
    CLINICAS.into_iter().find(|w| plegado.contains(w))
}

/// Each unit in `s` that follows a number without exactly one U+202F.
fn unidades_mal_puestas(s: &str) -> Vec<String> {
    let mut malas = Vec::new();
    for unidad in UNIDADES {
        for (i, _) in s.match_indices(unidad) {
            let despues = s[i + unidad.len()..].chars().next();
            let antes: Vec<char> = s[..i].chars().rev().collect();
            let en_palabra = despues.is_some_and(char::is_alphabetic)
                || antes.first().is_some_and(|c| c.is_alphabetic());
            if en_palabra {
                continue;
            }
            let blancos = antes.iter().take_while(|c| c.is_whitespace()).count();
            let tras_numero = antes.get(blancos).is_some_and(char::is_ascii_digit);
            if tras_numero && !(blancos == 1 && antes[0] == FINO) {
                malas.push(format!("«{unidad}» at byte {i}"));
            }
        }
    }
    malas
}

// ------------------------------------------------------------ primitives --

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
                            Seg::Line(p) => todos.push(*p),
                            Seg::Cubic(a, b, c) => todos.extend([*a, *b, *c]),
                        }
                    }
                }
            }
        }
    }
    todos
}

/// Canvas px `(x, y)` in image units (the inverse of `reparto::px`).
fn unidades(x: f64, y: f64) -> Pt2 {
    Pt2 {
        x: (x - LIENZO.0 / 2.0) / ESCALA,
        y: (LIENZO.1 / 2.0 - y) / ESCALA,
    }
}

/// Whether two primitive lists are the same up to rounding in their points.
fn casi_iguales(a: &[Prim2], b: &[Prim2]) -> bool {
    let (pa, pb) = (puntos(a), puntos(b));
    a.len() == b.len()
        && pa.len() == pb.len()
        && pa
            .iter()
            .zip(&pb)
            .all(|(p, q)| (p.x - q.x).abs() < 1e-12 && (p.y - q.y).abs() < 1e-12)
        && a.iter().zip(b).all(|(p, q)| match (p, q) {
            (Prim2::Path { style: s, .. }, Prim2::Path { style: t, .. }) => s == t,
            _ => false,
        })
}

/// A filled path's flat colour; any other primitive fails.
fn relleno(p: &Prim2) -> Rgb {
    match p {
        Prim2::Path {
            style:
                motoreel::Style {
                    fill:
                        Some(Fill {
                            paint: Paint::Flat(c),
                            ..
                        }),
                    ..
                },
            ..
        } => *c,
        otra => panic!("a swatch is a flat-filled Path, not {otra:?}"),
    }
}

/// The palette token `nombre`.
fn token(nombre: &str) -> Rgb {
    tokens::TODOS
        .iter()
        .find(|(n, _)| *n == nombre)
        .map_or_else(|| panic!("«{nombre}» is a palette token"), |&(_, c)| c)
}

/// The least x of a primitive's points, image units.
fn x_min(p: &Prim2) -> f64 {
    puntos(std::slice::from_ref(p))
        .iter()
        .map(|q| q.x)
        .fold(f64::INFINITY, f64::min)
}

/// A bar's swatches' colours, left to right.
fn muestras(paso: u8, fuera_de_escala: bool) -> Vec<Rgb> {
    let mut prims = dibujar(&[Pieza::Barra {
        x_px: 300.0,
        y_px: 1300.0,
        paso,
        fuera_de_escala,
    }]);
    prims.sort_by(|a, b| x_min(a).total_cmp(&x_min(b)));
    prims.iter().map(relleno).collect()
}

// ================================================================ AC13 ==

#[test]
fn the_header_in_the_muscle_layer_says_colour_is_the_joint_s_moment() {
    for modo in MODOS {
        let ps = piezas(&estado(modo, 100.0, Capa::Musculo, 1.0), T);
        let h = el_que_dice(&ps, textos::ENCABEZADO, &format!("{modo:?}"));
        assert_eq!(h.texto, textos::ENCABEZADO_COLOR, "{modo:?}");
    }
}

#[test]
fn the_header_in_skin_and_x_ray_names_the_moment_and_no_colour() {
    for modo in MODOS {
        for capa in [Capa::Piel, Capa::RayosX] {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let h = el_que_dice(&ps, textos::ENCABEZADO, &format!("{modo:?} {capa:?}"));
            assert_eq!(h.texto, textos::ENCABEZADO, "{modo:?} {capa:?}");
            assert!(
                !alguno_dice(&ps, "COLOR ="),
                "{modo:?} {capa:?}: no colour header without colour"
            );
        }
    }
}

#[test]
fn the_header_is_mono_at_the_board_s_size_on_its_line() {
    for modo in MODOS {
        for capa in CAPAS {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let h = el_que_dice(&ps, textos::ENCABEZADO, &format!("{modo:?} {capa:?}"));
            assert_eq!(h.cara, Cara::Mono, "{modo:?} {capa:?}");
            assert_eq!(h.pt.to_bits(), TABLERO_PT.to_bits(), "{modo:?} {capa:?}");
            assert!(
                (h.y - y_px(ENCABEZADO_PT)).abs() < TOL,
                "{modo:?} {capa:?}: baseline {} px, not {} px",
                h.y,
                y_px(ENCABEZADO_PT)
            );
        }
    }
}

#[test]
fn the_pill_in_skin_and_x_ray_says_touch_a_muscle_not_activation() {
    for modo in MODOS {
        for capa in [Capa::Piel, Capa::RayosX] {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let p = el_que_dice(&ps, textos::PASTILLA, &format!("{modo:?} {capa:?}"));
            assert_eq!(p.texto, textos::PASTILLA);
            assert!(
                !alguno_dice(&ps, textos::PASTILLA_COLOR),
                "{modo:?} {capa:?}: the muscle layer's pill"
            );
        }
    }
}

#[test]
fn the_pill_in_the_muscle_layer_says_the_colour_is_not_activation() {
    for modo in MODOS {
        let ps = piezas(&estado(modo, 100.0, Capa::Musculo, 1.0), T);
        let p = el_que_dice(&ps, textos::PASTILLA_COLOR, &format!("{modo:?}"));
        assert_eq!(p.texto, textos::PASTILLA_COLOR);
        assert!(
            !alguno_dice(&ps, textos::PASTILLA),
            "{modo:?}: the touch pill goes in Musculo"
        );
    }
}

#[test]
fn the_muscle_layer_s_pill_stays_at_every_depth() {
    for modo in MODOS {
        for i in 0..=20 {
            let k = f64::from(i) / 20.0;
            let ps = piezas(&estado(modo, 100.0, Capa::Musculo, k), T);
            assert!(
                alguno_dice(&ps, textos::PASTILLA_COLOR),
                "{modo:?} at k = {k}"
            );
        }
    }
}

#[test]
fn the_muscle_layer_s_pill_stays_at_every_instant_from_the_layer_change_through_playback() {
    for modo in MODOS {
        let e = servir(&abierto(modo, 100.0), completa(100.0), 0.0);
        let e = hacer(&e, Accion::Capa(Capa::Musculo), 0.0);
        let e = hacer(&e, Accion::Reproducir, 0.0);
        for i in 0..=60 {
            let t = f64::from(i) * 0.05;
            let ps = piezas(&e, t);
            assert!(!ps.is_empty(), "premise: {modo:?} at {t} s draws a board");
            assert!(
                alguno_dice(&ps, textos::PASTILLA_COLOR),
                "{modo:?} at {t} s"
            );
        }
    }
}

#[test]
fn every_layer_says_it_is_not_activation() {
    for modo in MODOS {
        for capa in CAPAS {
            for k in PROFUNDIDADES {
                let ps = piezas(&estado(modo, 100.0, capa, k), T);
                assert!(
                    alguno_dice(&ps, NO_ES_ACTIVACION),
                    "{modo:?} {capa:?} k={k}"
                );
            }
        }
    }
}

// ================================================================ AC15 ==

#[test]
fn the_leg_rows_say_both_legs_in_every_layer_on_their_rows() {
    for modo in MODOS {
        for capa in CAPAS {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            for (art, franja) in [
                (Articulacion::Hip, FILA_CADERA),
                (Articulacion::Knee, FILA_RODILLA),
            ] {
                let etiqueta = fila(art, capa);
                let que = format!("{modo:?} {capa:?} {art:?}");
                let t = el_que_dice(&ps, &etiqueta, &que);
                assert!(en_franja(t.y, franja), "{que}: baseline {} px", t.y);
            }
        }
    }
}

#[test]
fn the_muscle_layer_s_rows_name_the_glute_and_the_quadriceps() {
    let ps = piezas(&estado(Modo::App, 100.0, Capa::Musculo, 1.0), T);
    assert!(alguno_dice(&ps, "2 CADERAS · GLÚTEO"));
    assert!(alguno_dice(&ps, "2 RODILLAS · CUÁDRICEPS"));
    let ps = piezas(&estado(Modo::App, 100.0, Capa::Piel, 1.0), T);
    assert!(!alguno_dice(&ps, "GLÚTEO") && !alguno_dice(&ps, "CUÁDRICEPS"));
}

#[test]
fn the_row_numbers_are_the_served_moments_at_the_drawn_frame() {
    for kg in CARGAS {
        for capa in CAPAS {
            for i in 0..=8 {
                let k = f64::from(i) / 8.0;
                let e = estado(Modo::App, kg, capa, k);
                let ps = piezas(&e, T);
                for (art, franja) in [
                    (Articulacion::Hip, FILA_CADERA),
                    (Articulacion::Knee, FILA_RODILLA),
                ] {
                    let nm = momento(&e, T, art);
                    assert!(
                        muestra_en(&ps, franja, nm, "N·m"),
                        "{kg} kg {capa:?} k={k} {art:?}: {} not in {:?}",
                        con_unidad(&cifra(nm), "N·m"),
                        textos_en(&ps, franja)
                    );
                }
            }
        }
    }
}

#[test]
fn the_row_numbers_follow_the_frame_playback_draws() {
    let e = servir(&abierto(Modo::App, 100.0), completa(100.0), 0.0);
    let e = hacer(&e, Accion::Capa(Capa::Musculo), 0.0);
    let e = hacer(&e, Accion::Reproducir, 1.0);
    for i in 0..=48 {
        let t = 1.0 + f64::from(i) * 0.05;
        let ps = piezas(&e, t);
        for (art, franja) in [
            (Articulacion::Hip, FILA_CADERA),
            (Articulacion::Knee, FILA_RODILLA),
        ] {
            let nm = momento(&e, t, art);
            assert!(
                muestra_en(&ps, franja, nm, "N·m"),
                "{t} s {art:?}: {} not in {:?}",
                cifra(nm),
                textos_en(&ps, franja)
            );
        }
    }
}

#[test]
fn the_row_numbers_change_with_depth() {
    let arriba = estado(Modo::App, 100.0, Capa::Musculo, 0.0);
    let fondo = estado(Modo::App, 100.0, Capa::Musculo, 1.0);
    for (art, franja) in [
        (Articulacion::Hip, FILA_CADERA),
        (Articulacion::Knee, FILA_RODILLA),
    ] {
        let (a, f) = (momento(&arriba, T, art), momento(&fondo, T, art));
        assert_ne!(cifra(a), cifra(f), "premise: {art:?} moves with depth");
        assert!(
            !muestra_en(&piezas(&arriba, T), franja, f, "N·m"),
            "{art:?}"
        );
        assert!(!muestra_en(&piezas(&fondo, T), franja, a, "N·m"), "{art:?}");
    }
}

#[test]
fn the_row_numbers_change_with_load() {
    let cargado = |kg: f64| {
        let e = estado(Modo::App, 100.0, Capa::Musculo, 1.0);
        let e = hacer(&e, Accion::Carga(kg), 0.0);
        servir(&e, servido::completa(kg), 0.0)
    };
    let (ligera, pesada) = (cargado(50.0), cargado(150.0));
    for (art, franja) in [
        (Articulacion::Hip, FILA_CADERA),
        (Articulacion::Knee, FILA_RODILLA),
    ] {
        let (l, p) = (momento(&ligera, T, art), momento(&pesada, T, art));
        assert_ne!(cifra(l), cifra(p), "premise: {art:?} moves with load");
        assert!(muestra_en(&piezas(&ligera, T), franja, l, "N·m"), "{art:?}");
        assert!(muestra_en(&piezas(&pesada, T), franja, p, "N·m"), "{art:?}");
        assert!(
            !muestra_en(&piezas(&ligera, T), franja, p, "N·m"),
            "{art:?}"
        );
    }
}

#[test]
fn while_a_new_answer_is_pending_the_rows_show_the_drawn_one() {
    let e = estado(Modo::App, 100.0, Capa::Musculo, 1.0);
    let pendiente = hacer(&e, Accion::Carga(150.0), 0.0);
    assert!(pendiente.lugar.pedido.is_some(), "premise: in flight");
    let ps = piezas(&pendiente, T);
    let nm = momento(&e, T, Articulacion::Hip);
    assert!(muestra_en(&ps, FILA_CADERA, nm, "N·m"));
}

#[test]
fn a_stopped_range_shows_the_numbers_of_its_last_served_frame() {
    let e = con(&detenida(), Modo::App, 0.0, Capa::Musculo, 1.0);
    assert_eq!(
        tempo::cuadro_en(&e, T),
        Some(CUADROS_DETENIDA - 1),
        "premise: held at the last served frame"
    );
    let ps = piezas(&e, T);
    for (art, franja) in [
        (Articulacion::Hip, FILA_CADERA),
        (Articulacion::Knee, FILA_RODILLA),
    ] {
        assert!(
            muestra_en(&ps, franja, momento(&e, T, art), "N·m"),
            "{art:?}: {:?}",
            textos_en(&ps, franja)
        );
    }
}

#[test]
fn a_flexor_held_knee_shows_its_size_without_a_sign() {
    let e = estado(Modo::App, 100.0, Capa::Musculo, 0.0);
    let nm = momento(&e, T, Articulacion::Knee);
    assert!(nm < 0.0, "premise: the flexors hold the standing knee");
    let ps = piezas(&e, T);
    assert!(muestra_en(&ps, FILA_RODILLA, nm, "N·m"));
    for s in textos_en(&ps, FILA_RODILLA) {
        assert!(!s.contains('−') && !s.contains('-'), "{s:?}");
    }
}

#[test]
fn the_rows_show_the_served_number_never_doubled_or_halved() {
    let respuesta = con_momento("hip", "hip_extensors", 400.0);
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    assert!(muestra_en(&ps, FILA_CADERA, 400.0, "N·m"));
    for otro in [200.0, 800.0] {
        assert!(!muestra_en(&ps, FILA_CADERA, otro, "N·m"), "{otro} N·m");
    }
}

#[test]
fn no_text_says_per_side() {
    for (que, e) in barrido() {
        for t in textos_de(&piezas(e, T)) {
            assert!(
                !plegar(t.texto).contains("por lado"),
                "{que}: {:?}",
                t.texto
            );
        }
    }
}

// ================================================================ AC16 ==

#[test]
fn each_row_s_bar_is_its_moment_s_step_on_the_squat_s_scale() {
    for kg in CARGAS {
        for capa in CAPAS {
            for i in 0..=8 {
                let k = f64::from(i) / 8.0;
                let e = estado(Modo::App, kg, capa, k);
                let ps = piezas(&e, T);
                for (art, franja) in [
                    (Articulacion::Hip, FILA_CADERA),
                    (Articulacion::Knee, FILA_RODILLA),
                ] {
                    let que = format!("{kg} kg {capa:?} k={k} {art:?}");
                    let b = barra_en(&ps, franja, &que);
                    let n = nivel(momento(&e, T, art), ESCALA_NM);
                    assert_eq!(b.paso, n.paso, "{que}");
                    assert_eq!(b.fuera, n.fuera_de_escala, "{que}");
                }
            }
        }
    }
}

#[test]
fn the_board_has_one_bar_per_leg_row_and_no_other() {
    for (que, e) in barrido() {
        let ps = piezas(e, T);
        assert_eq!(barras_de(&ps).len(), 2, "{que}");
        barra_en(&ps, FILA_CADERA, que);
        barra_en(&ps, FILA_RODILLA, que);
    }
}

#[test]
fn no_bar_is_marked_out_of_scale_within_the_scale() {
    for kg in CARGAS {
        for k in PROFUNDIDADES {
            let ps = piezas(&estado(Modo::App, kg, Capa::Musculo, k), T);
            assert!(!alguno_dice(&ps, textos::FUERA_DE_ESCALA), "{kg} kg k={k}");
            assert!(barras_de(&ps).iter().all(|b| !b.fuera), "{kg} kg k={k}");
        }
    }
}

#[test]
fn a_hip_moment_above_the_scale_keeps_its_number_takes_the_top_step_and_is_marked() {
    let respuesta = con_momento("hip", "hip_extensors", 900.0);
    for capa in CAPAS {
        let ps = piezas(&con(&respuesta, Modo::App, 100.0, capa, 1.0), T);
        assert!(muestra_en(&ps, FILA_CADERA, 900.0, "N·m"), "{capa:?}");
        assert!(
            !muestra_en(&ps, FILA_CADERA, ESCALA_NM, "N·m"),
            "{capa:?}: clipped to the scale"
        );
        let b = barra_en(&ps, FILA_CADERA, "hip");
        assert_eq!((b.paso, b.fuera), (PASOS - 1, true), "{capa:?}");
        let marca = el_que_dice(&ps, textos::FUERA_DE_ESCALA, &format!("{capa:?}"));
        assert!(en_franja(marca.y, FILA_CADERA), "{capa:?}: {} px", marca.y);
        assert!(!barra_en(&ps, FILA_RODILLA, "knee").fuera, "{capa:?}");
    }
}

#[test]
fn a_knee_moment_above_the_scale_is_marked_on_the_knee_s_row() {
    let respuesta = con_momento("knee", "knee_extensors", 900.0);
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    assert!(muestra_en(&ps, FILA_RODILLA, 900.0, "N·m"));
    let b = barra_en(&ps, FILA_RODILLA, "knee");
    assert_eq!((b.paso, b.fuera), (PASOS - 1, true));
    let marca = el_que_dice(&ps, textos::FUERA_DE_ESCALA, "knee");
    assert!(en_franja(marca.y, FILA_RODILLA), "{} px", marca.y);
    assert!(!barra_en(&ps, FILA_CADERA, "hip").fuera);
}

#[test]
fn an_over_scale_moment_held_by_the_flexors_is_marked_by_its_size() {
    let respuesta = con_momento("hip", "hip_flexors", -900.0);
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    assert!(muestra_en(&ps, FILA_CADERA, 900.0, "N·m"));
    let b = barra_en(&ps, FILA_CADERA, "hip");
    assert_eq!((b.paso, b.fuera), (PASOS - 1, true));
    assert!(alguno_dice(&ps, textos::FUERA_DE_ESCALA));
}

#[test]
fn a_moment_at_the_scale_itself_is_the_top_step_and_not_marked() {
    let respuesta = con_momento("hip", "hip_extensors", ESCALA_NM);
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    let b = barra_en(&ps, FILA_CADERA, "hip");
    assert_eq!((b.paso, b.fuera), (PASOS - 1, false));
    assert!(!alguno_dice(&ps, textos::FUERA_DE_ESCALA));
}

#[test]
fn a_number_of_a_thousand_or_more_splits_its_digit_groups_with_u_202f() {
    let respuesta = con_momento("knee", "knee_extensors", 1234.0);
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    let fila: Vec<String> = textos_en(&ps, FILA_RODILLA);
    assert!(
        fila.iter().any(|s| s.contains("1\u{202F}234\u{202F}N·m")),
        "{fila:?}"
    );
    assert!(fila.iter().all(|s| !s.contains("1234")), "{fila:?}");
}

#[test]
fn both_rows_above_the_scale_are_both_marked() {
    let respuesta = mutada(|r| {
        fijar_momento(r, "hip", "hip_extensors", 900.0);
        fijar_momento(r, "knee", "knee_extensors", 1000.0);
    });
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    let marcas: Vec<f64> = textos_de(&ps)
        .iter()
        .filter(|t| t.texto.contains(textos::FUERA_DE_ESCALA))
        .map(|t| t.y)
        .collect();
    assert_eq!(marcas.len(), 2, "{marcas:?}");
    assert!(marcas.iter().any(|&y| en_franja(y, FILA_CADERA)));
    assert!(marcas.iter().any(|&y| en_franja(y, FILA_RODILLA)));
}

// ================================================== §2.7: the compact line ==

#[test]
fn the_app_s_compact_line_names_every_other_served_moment_uncoloured() {
    for kg in CARGAS {
        for capa in CAPAS {
            for k in PROFUNDIDADES {
                let e = estado(Modo::App, kg, capa, k);
                let ps = piezas(&e, T);
                let que = format!("{kg} kg {capa:?} k={k}");
                let linea = el_que_dice(&ps, SIN_COLOR_TXT, &que);
                let i = tempo::cuadro_en(&e, T).expect("premise: a drawn frame");
                let r = e.lugar.vigente.as_deref().expect("premise: an answer");
                let otros: Vec<_> = r.rango.frames[i]
                    .moments
                    .iter()
                    .filter(|m| !matches!(m.joint, Articulacion::Hip | Articulacion::Knee))
                    .collect();
                assert!(!otros.is_empty(), "premise: the squat serves more joints");
                for m in otros {
                    let aguja =
                        format!("{} {}", corto(m.joint), con_unidad(&cifra(m.moment), "N·m"));
                    assert!(
                        linea.texto.contains(&aguja),
                        "{que}: «{aguja}» not in «{}»",
                        linea.texto
                    );
                }
            }
        }
    }
}

#[test]
fn the_compact_line_does_not_repeat_the_coloured_rows() {
    let ps = piezas(&estado(Modo::App, 100.0, Capa::Musculo, 1.0), T);
    let linea = el_que_dice(&ps, SIN_COLOR_TXT, "compact line");
    for art in [Articulacion::Hip, Articulacion::Knee] {
        assert!(
            !linea.texto.contains(corto(art)),
            "{art:?}: «{}»",
            linea.texto
        );
    }
}

#[test]
fn the_compact_line_lies_in_its_band_at_read_size() {
    for capa in CAPAS {
        for k in PROFUNDIDADES {
            let ps = piezas(&estado(Modo::App, 100.0, capa, k), T);
            let linea = el_que_dice(&ps, SIN_COLOR_TXT, &format!("{capa:?} k={k}"));
            assert!(
                en_franja(linea.y, SIN_COLOR),
                "{capa:?} k={k}: baseline {} px not in {SIN_COLOR:?}",
                linea.y
            );
            assert!(linea.pt >= LECTURA_PT, "{capa:?} k={k}: {} pt", linea.pt);
        }
    }
}

#[test]
fn the_compact_line_names_a_served_moment_the_squat_does_not_serve_today() {
    let respuesta = mutada(|r| {
        for cuadro in r["frames"].as_array_mut().expect("frames is an array") {
            cuadro["moments"]
                .as_array_mut()
                .expect("moments is an array")
                .push(json!({
                    "joint": "elbow",
                    "resisting": "elbow_flexors",
                    "moment": -12.3,
                    "uncertainty": 0.0,
                }));
        }
    });
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    let linea = el_que_dice(&ps, SIN_COLOR_TXT, "with an elbow");
    let aguja = format!("{} {}", corto(Articulacion::Elbow), con_unidad("12", "N·m"));
    assert!(linea.texto.contains(&aguja), "«{}»", linea.texto);
}

#[test]
fn the_compact_line_names_only_what_is_served() {
    let respuesta = mutada(|r| {
        for cuadro in r["frames"].as_array_mut().expect("frames is an array") {
            cuadro["moments"]
                .as_array_mut()
                .expect("moments is an array")
                .retain(|m| m["joint"] != "ankle");
        }
    });
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    let linea = el_que_dice(&ps, SIN_COLOR_TXT, "without an ankle");
    assert!(
        !linea.texto.contains(corto(Articulacion::Ankle)),
        "«{}»",
        linea.texto
    );
    assert!(linea.texto.contains(corto(Articulacion::Lumbar)));
}

#[test]
fn the_reel_has_no_compact_line() {
    for capa in CAPAS {
        for k in PROFUNDIDADES {
            let ps = piezas(&estado(Modo::Reel, 100.0, capa, k), T);
            assert!(!alguno_dice(&ps, SIN_COLOR_TXT), "{capa:?} k={k}");
            for art in [Articulacion::Ankle, Articulacion::Lumbar] {
                assert!(!alguno_dice(&ps, corto(art)), "{capa:?} k={k}: {art:?}");
            }
        }
    }
}

// ================================================================ AC17 ==

#[test]
fn the_legend_is_the_scale_and_the_provenance_on_their_band() {
    for modo in MODOS {
        for capa in CAPAS {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let que = format!("{modo:?} {capa:?}");
            for aguja in [textos::escala(ESCALA_NM), textos::PROCEDENCIA.to_owned()] {
                let t = el_que_dice(&ps, &aguja, &que);
                assert!(
                    en_franja(t.y, ESCALA_Y_PROCEDENCIA),
                    "{que}: «{aguja}» at {} px",
                    t.y
                );
            }
        }
    }
}

// ================================================================ AC19 ==

/// The served work at 100 kg, J.
fn trabajo_100() -> f64 {
    completa(100.0)
        .rango
        .work_j
        .expect("premise: work is served at 100 kg")
}

#[test]
fn the_app_shows_the_served_work_in_its_app_only_band_below_the_compact_line() {
    for capa in CAPAS {
        for k in PROFUNDIDADES {
            let ps = piezas(&estado(Modo::App, 100.0, capa, k), T);
            let que = format!("{capa:?} k={k}");
            let linea = el_que_dice(&ps, textos::TRABAJO, &que);
            assert!(en_franja(linea.y, SOLO_APP), "{que}: {} px", linea.y);
            assert!(
                linea.y > y_px(SIN_COLOR.hasta_pt),
                "{que}: the work line at {} px is not below the compact line",
                linea.y
            );
            assert!(
                muestra_en(&ps, SOLO_APP, trabajo_100(), "J"),
                "{que}: {} not in {:?}",
                con_unidad(&cifra(trabajo_100()), "J"),
                textos_en(&ps, SOLO_APP)
            );
        }
    }
}

#[test]
fn the_work_shown_is_the_served_number() {
    let respuesta = mutada(|r| r["work_j"] = 123.4.into());
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    assert!(muestra_en(&ps, SOLO_APP, 123.4, "J"));
    assert!(
        !muestra_en(&ps, SOLO_APP, trabajo_100(), "J"),
        "a recomputed work"
    );
}

#[test]
fn no_work_line_at_0_kg() {
    assert_eq!(completa(0.0).rango.work_j, None, "premise: none served");
    for capa in CAPAS {
        let ps = piezas(&estado(Modo::App, 0.0, capa, 1.0), T);
        assert!(!alguno_dice(&ps, "TRABAJO"), "{capa:?}");
        assert!(
            textos_de(&ps)
                .iter()
                .all(|t| !t.texto.contains(&format!("{FINO}J"))),
            "{capa:?}: a work number"
        );
    }
}

#[test]
fn no_work_line_when_none_is_served() {
    let respuesta = mutada(|r| r["work_j"] = Value::Null);
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    assert!(!alguno_dice(&ps, "TRABAJO"));
    assert!(!muestra_en(&ps, SOLO_APP, trabajo_100(), "J"));
}

#[test]
fn the_reel_never_shows_the_work() {
    for capa in CAPAS {
        for k in PROFUNDIDADES {
            let ps = piezas(&estado(Modo::Reel, 100.0, capa, k), T);
            assert!(!alguno_dice(&ps, "TRABAJO"), "{capa:?} k={k}");
            assert!(
                textos_de(&ps)
                    .iter()
                    .all(|t| !t.texto.contains(&format!("{FINO}J"))),
                "{capa:?} k={k}: a work number"
            );
        }
    }
}

#[test]
fn no_power_without_a_measured_time() {
    for (que, e) in barrido() {
        assert_eq!(e.tiempo_subida, None, "premise: {que} has no time");
        for t in textos_de(&piezas(e, T)) {
            assert!(
                !plegar(t.texto).contains("potencia"),
                "{que}: {:?}",
                t.texto
            );
            assert!(
                !t.texto.contains(&format!("{FINO}W")),
                "{que}: {:?}",
                t.texto
            );
        }
    }
}

// ================================================================ AC20 ==

#[test]
fn the_clinical_scan_catches_every_word_whatever_its_case_and_accents() {
    for s in [
        "Es seguro",
        "SEGURO",
        "previene LESIONES",
        "una lesión",
        "Prevenir",
        "DIAGNÓSTICO",
        "tratamiento",
        "Rehabilitación",
        "terapia",
        "terapéutico",
        "sin dolor",
        "se prescribe",
        "PRESCRIPCIÓN",
    ] {
        assert!(clinica(s).is_some(), "{s:?} passes the scan");
    }
    for s in [
        textos::PROCEDENCIA,
        "MOMENTO EN LA ARTICULACIÓN",
        "calculado",
    ] {
        assert_eq!(clinica(s), None, "{s:?}");
    }
}

#[test]
fn no_fixed_string_says_anything_clinical() {
    let mut cadenas = todos();
    cadenas.push(textos::escala(ESCALA_NM));
    assert!(!cadenas.is_empty());
    for s in cadenas {
        assert_eq!(clinica(&s), None, "«{s}»");
    }
}

#[test]
fn no_text_on_the_board_says_anything_clinical() {
    for (que, e) in barrido() {
        for t in textos_de(&piezas(e, T)) {
            assert_eq!(clinica(t.texto), None, "{que}: «{}»", t.texto);
        }
    }
}

#[test]
fn every_text_on_the_board_without_a_number_is_a_listed_string() {
    let lista = todos();
    for (que, e) in barrido() {
        for t in textos_de(&piezas(e, T)) {
            if !t.texto.chars().any(|c| c.is_ascii_digit()) {
                assert!(
                    lista.iter().any(|s| s == t.texto),
                    "{que}: «{}» is not in textos::todos(), so AC20's scan misses it",
                    t.texto
                );
            }
        }
    }
}

// ========================================================= AC21, AC22 ==

#[test]
fn every_piece_lies_in_a_band_of_the_readme() {
    for (que, e) in barrido() {
        let mut franjas = vec![
            FILA_CADERA,
            FILA_RODILLA,
            ESCALA_Y_PROCEDENCIA,
            reparto::PASTILLA,
        ];
        if e.modo == Modo::App {
            franjas.push(SOLO_APP);
        }
        for p in piezas(e, T) {
            let y = y_de(&p);
            let en_encabezado = (y - y_px(ENCABEZADO_PT)).abs() < TOL;
            assert!(
                en_encabezado || franjas.iter().any(|&f| en_franja(y, f)),
                "{que}: {p:?} at {y} px lies in no band"
            );
        }
    }
}

#[test]
fn the_pill_lies_in_the_pill_band() {
    for modo in MODOS {
        for capa in CAPAS {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let t = el_que_dice(&ps, NO_ES_ACTIVACION, &format!("{modo:?} {capa:?}"));
            assert!(
                en_franja(t.y, reparto::PASTILLA),
                "{modo:?} {capa:?}: {} px",
                t.y
            );
        }
    }
}

#[test]
fn every_text_is_at_least_label_size_and_read_text_at_least_16_pt() {
    for (que, e) in barrido() {
        for t in textos_de(&piezas(e, T)) {
            assert!(t.pt >= ETIQUETA_PT, "{que}: «{}» at {} pt", t.texto, t.pt);
            let en_fila = en_franja(t.y, FILA_CADERA) || en_franja(t.y, FILA_RODILLA);
            let se_lee = t.texto.contains(NO_ES_ACTIVACION)
                || t.texto.contains(SIN_COLOR_TXT)
                || t.texto.contains(textos::TRABAJO)
                || t.texto.contains(&format!("{FINO}J"))
                || (en_fila && t.texto.contains("N·m"));
            if se_lee {
                assert!(t.pt >= LECTURA_PT, "{que}: «{}» at {} pt", t.texto, t.pt);
            }
        }
    }
}

#[test]
fn the_unit_scan_catches_a_unit_without_its_thin_space() {
    for s in [
        "445 N·m",
        "445N·m",
        "445\u{A0}N·m",
        "587 J",
        "0–850 N·m",
        "445\u{202F}\u{202F}N·m",
    ] {
        assert!(!unidades_mal_puestas(s).is_empty(), "{s:?} passes the scan");
    }
    for s in [
        "445\u{202F}N·m",
        "0–850\u{202F}N·m · calculado",
        "TRABAJO EN LA SUBIDA",
        "587\u{202F}J",
    ] {
        assert_eq!(unidades_mal_puestas(s), Vec::<String>::new(), "{s:?}");
    }
}

#[test]
fn every_number_has_a_thin_space_before_its_unit() {
    for (que, e) in barrido() {
        for t in textos_de(&piezas(e, T)) {
            assert_eq!(
                unidades_mal_puestas(t.texto),
                Vec::<String>::new(),
                "{que}: {:?}",
                t.texto
            );
        }
    }
}

#[test]
fn every_text_fits_the_canvas_s_width() {
    for (que, e) in barrido() {
        for t in textos_de(&piezas(e, T)) {
            let ancho_px = ancho(t.texto, t.cara, t.pt) * ESCALA;
            let izquierda = match t.alinea {
                Align::Left => t.x,
                Align::Center => t.x - ancho_px / 2.0,
                Align::Right => t.x - ancho_px,
            };
            assert!(
                izquierda >= -TOL && izquierda + ancho_px <= LIENZO.0 + TOL,
                "{que}: «{}» spans {izquierda:.1}–{:.1} px",
                t.texto,
                izquierda + ancho_px
            );
        }
    }
}

#[test]
fn every_text_is_drawn_in_a_solid_palette_token() {
    for (que, e) in barrido() {
        for t in textos_de(&piezas(e, T)) {
            assert!(
                tokens::TODOS.iter().any(|&(_, c)| c == t.color),
                "{que}: «{}» in {:?}",
                t.texto,
                t.color
            );
        }
    }
}

#[test]
fn in_reel_mode_nothing_of_the_board_reaches_the_reel_limit() {
    for (que, e) in barrido().iter().filter(|(_, e)| e.modo == Modo::Reel) {
        let ps = piezas(e, T);
        assert!(!ps.is_empty(), "premise: {que} draws a board");
        for p in &ps {
            assert!(y_de(p) < LIMITE_REEL_PX, "{que}: {p:?}");
        }
        for q in puntos(&dibujar(&ps)) {
            let (_, y) = px(q);
            assert!(y < LIMITE_REEL_PX, "{que}: a point at {y} px");
        }
    }
}

#[test]
fn in_app_mode_the_board_lies_within_the_app_s_canvas() {
    for (que, e) in barrido().iter().filter(|(_, e)| e.modo == Modo::App) {
        for q in puntos(&dibujar(&piezas(e, T))) {
            let (x, y) = px(q);
            assert!(
                (0.0..=LIENZO_APP.0).contains(&x) && (0.0..=LIENZO_APP.1).contains(&y),
                "{que}: a point at ({x}, {y}) px"
            );
        }
    }
}

#[test]
fn the_app_s_board_reaches_below_the_reel_s_canvas_only_in_its_app_only_band() {
    let ps = piezas(&estado(Modo::App, 100.0, Capa::Musculo, 1.0), T);
    let abajo: Vec<&Pieza> = ps.iter().filter(|p| y_de(p) >= LIMITE_REEL_PX).collect();
    assert!(!abajo.is_empty(), "premise: the work and compact lines");
    for p in abajo {
        assert!(en_franja(y_de(p), SOLO_APP), "{p:?}");
    }
}

#[test]
fn app_and_reel_share_every_piece_above_the_reel_limit() {
    for capa in CAPAS {
        for kg in CARGAS {
            for k in PROFUNDIDADES {
                let arriba = |modo| -> Vec<Pieza> {
                    piezas(&estado(modo, kg, capa, k), T)
                        .into_iter()
                        .filter(|p| y_de(p) < LIMITE_REEL_PX)
                        .collect()
                };
                assert_eq!(
                    arriba(Modo::App),
                    arriba(Modo::Reel),
                    "{capa:?} {kg} kg k={k}"
                );
            }
        }
    }
}

// ======================================================== determinism ==

#[test]
fn equal_states_and_instants_give_equal_pieces_and_primitives() {
    for (que, e) in barrido() {
        let otro = e.clone();
        let (a, b) = (piezas(e, T), piezas(&otro, T));
        assert_eq!(a, b, "{que}");
        assert_eq!(dibujar(&a), dibujar(&b), "{que}");
    }
    let a = estado(Modo::App, 100.0, Capa::Musculo, 0.5);
    let b = estado(Modo::App, 100.0, Capa::Musculo, 0.5);
    assert_eq!(piezas(&a, T), piezas(&b, T), "two states built alike");
}

#[test]
fn the_frame_draws_the_board_over_the_figure() {
    let e = estado(Modo::App, 100.0, Capa::Musculo, 1.0);
    let tablero = dibujar(&piezas(&e, T));
    assert!(!tablero.is_empty(), "premise: a board");
    let todo = cuadro(&e, T);
    assert!(todo.len() > tablero.len(), "the figure is drawn too");
    assert!(
        todo.ends_with(&tablero),
        "the board's primitives close the frame, over the figure and its pill's scene"
    );
}

#[test]
fn no_board_without_an_answer() {
    for modo in MODOS {
        let e = abierto(modo, 100.0);
        assert!(e.lugar.vigente.is_none(), "premise: no answer");
        assert_eq!(piezas(&e, T), Vec::<Pieza>::new(), "{modo:?}");
        assert!(cuadro(&e, T).is_empty(), "{modo:?}");
    }
}

#[test]
fn no_board_for_a_rejected_range() {
    for modo in MODOS {
        for capa in CAPAS {
            let e = con(&rechazada(), modo, 100.0, capa, 1.0);
            assert_eq!(tempo::cuadro_en(&e, T), None, "premise: no frame");
            assert_eq!(piezas(&e, T), Vec::<Pieza>::new(), "{modo:?} {capa:?}");
            assert!(cuadro(&e, T).is_empty(), "{modo:?} {capa:?}");
        }
    }
}

// ============================================================ dibujar ==

#[test]
fn nothing_to_draw_draws_nothing() {
    assert_eq!(dibujar(&[]), Vec::<Prim2>::new());
}

#[test]
fn a_text_piece_is_drawn_by_letras_at_its_canvas_position() {
    let blanco = token("monito-blanco");
    for (cara, alinea) in [
        (Cara::Mono, Align::Left),
        (Cara::Saira, Align::Center),
        (Cara::SairaCondensada, Align::Right),
    ] {
        let pieza = Pieza::Texto {
            texto: con_unidad("445", "N·m"),
            cara,
            pt: LECTURA_PT,
            x_px: 812.5,
            y_px: 1350.25,
            alinea,
            color: blanco,
        };
        let esperado = texto(
            &con_unidad("445", "N·m"),
            cara,
            LECTURA_PT,
            unidades(812.5, 1350.25),
            alinea,
            blanco,
        );
        assert!(!esperado.is_empty(), "premise: ink");
        assert!(
            casi_iguales(&dibujar(&[pieza]), &esperado),
            "{cara:?} {alinea:?}"
        );
    }
}

#[test]
fn a_text_piece_below_the_reel_s_canvas_is_drawn_where_the_app_s_canvas_puts_it() {
    let pieza = Pieza::Texto {
        texto: textos::TRABAJO.to_owned(),
        cara: Cara::Saira,
        pt: LECTURA_PT,
        x_px: 60.0,
        y_px: 2100.0,
        alinea: Align::Left,
        color: token("monito-blanco"),
    };
    let prims = dibujar(&[pieza]);
    let ys: Vec<f64> = puntos(&prims).iter().map(|&q| px(q).1).collect();
    assert!(ys.iter().any(|&y| y > LIENZO.1), "below 1920 px");
    assert!(ys.iter().all(|&y| y <= LIENZO_APP.1), "within 2215 px");
}

#[test]
fn several_pieces_are_drawn_in_order_one_after_another() {
    let a = Pieza::Texto {
        texto: textos::ENCABEZADO.to_owned(),
        cara: Cara::Mono,
        pt: TABLERO_PT,
        x_px: 60.0,
        y_px: y_px(ENCABEZADO_PT),
        alinea: Align::Left,
        color: token("monito-blanco"),
    };
    let b = Pieza::Barra {
        x_px: 60.0,
        y_px: y_px(FILA_CADERA.desde_pt) + 20.0,
        paso: 2,
        fuera_de_escala: false,
    };
    let mut juntos = dibujar(std::slice::from_ref(&a));
    juntos.extend(dibujar(std::slice::from_ref(&b)));
    assert_eq!(dibujar(&[a, b]), juntos);
}

#[test]
fn a_bar_is_five_filled_swatches_that_start_at_its_top() {
    let top = 1300.0;
    for paso in 0..PASOS {
        let prims = dibujar(&[Pieza::Barra {
            x_px: 300.0,
            y_px: top,
            paso,
            fuera_de_escala: false,
        }]);
        assert_eq!(prims.len(), usize::from(PASOS), "step {paso}");
        for p in &prims {
            relleno(p);
        }
        let ys: Vec<f64> = puntos(&prims).iter().map(|&q| px(q).1).collect();
        let arriba = ys.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(
            (arriba - top).abs() < 1e-6,
            "step {paso}: top at {arriba} px"
        );
        let xs: Vec<f64> = puntos(&prims).iter().map(|&q| px(q).0).collect();
        let izquierda = xs.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(
            izquierda >= 300.0 - 1e-6,
            "step {paso}: starts at {izquierda} px"
        );
    }
}

#[test]
fn a_bar_lights_its_swatches_up_to_its_step_from_monito_musculo_to_monito_naranja() {
    let encendidas = muestras(PASOS - 1, false);
    let apagada = muestras(0, false)[usize::from(PASOS) - 1];
    assert_eq!(encendidas.len(), usize::from(PASOS));
    assert_eq!(encendidas[0], token("monito-musculo"), "the first step");
    assert_eq!(
        encendidas[usize::from(PASOS) - 1],
        token("monito-naranja"),
        "the top step"
    );
    for c in &encendidas {
        assert_ne!(*c, apagada, "a lit swatch in the unlit colour");
    }
    for paso in 0..PASOS {
        let colores = muestras(paso, false);
        for (i, c) in colores.iter().enumerate() {
            let esperado = if i <= usize::from(paso) {
                encendidas[i]
            } else {
                apagada
            };
            assert_eq!(*c, esperado, "step {paso}, swatch {i}");
        }
    }
}

#[test]
fn each_step_draws_a_different_bar() {
    for paso in 1..PASOS {
        assert_ne!(muestras(paso - 1, false), muestras(paso, false), "{paso}");
    }
}

#[test]
fn an_over_scale_bar_lights_every_swatch() {
    let colores = muestras(PASOS - 1, true);
    assert!(colores.len() >= usize::from(PASOS));
    let encendidas = muestras(PASOS - 1, false);
    for (i, c) in encendidas.iter().enumerate() {
        assert!(colores.contains(c), "swatch {i} is not lit");
    }
}
