//! SPEC-0069 §2.7, §2.9, §2.11, §2.11a, slice 69-f2a — the board, as data
//! first (`tablero::piezas`: texts, meters and backgrounds in canvas px, y
//! down) and then drawn (`tablero::dibujar`: texts through `letras::texto`,
//! a meter as its track, fill and marker, a background as one path); `cuadro`
//! draws it over the figure. Within the README's bands the mockup
//! (`fbf/docs/estudio/maqueta.html`) governs the layout (§2.11a, owner,
//! 2026-12-05); every height is phone pt through `reparto::y_px`.
//!
//! - The header by layer, Mono 15.2 pt in `bone` on the mockup's 442–462 pt
//!   line box; the pill on its background at 96–126 pt, in the app bar
//!   under its title (69-f3): «arrastra para girar» in `Piel` and `RayosX`,
//!   «toca un músculo · no es activación» in `Musculo`, where it stays
//!   (R-0069 AC13: while there is colour the screen says it is not
//!   activation).
//! - The hip and knee rows say both legs and show the served moment at the
//!   drawn frame (`tempo::cuadro_en`), as served: never doubled, halved or
//!   signed (AC15); the number Mono 23 pt on the left, the label Mono 14.5 pt
//!   on the right.
//! - Each row's meter fills to `min(|M| / escala, 1)`; in `Musculo` it takes
//!   its moment's step, and a joint the opposite group holds shows an empty
//!   meter at step 0; a moment above the scale keeps its real number and is
//!   marked «fuera de escala» on the meter's line (AC13, AC16).
//! - Every other served moment is named, uncoloured, on one compact line in
//!   the app only, in `reparto::SIN_COLOR`, under the work card (§2.7).
//! - The legend is «0–850 N·m · calculado», after the five-step key in
//!   `Musculo` (AC17, §2.11a).
//! - The work card only in the app and only when `work_j` is served (AC19).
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
    self, px, tam_px, y_px, Franja, ESCALA, ESCALA_Y_PROCEDENCIA, ETIQUETA_PT, FILA_CADERA,
    FILA_RODILLA, LECTURA_PT, LIENZO, LIENZO_APP, LIMITE_REEL_PX, SIN_COLOR, SOLO_APP, TABLERO_PT,
};
use estudio::tablero::{dibujar, piezas, Pieza};
use estudio::textos::{self, corto, fila, todos};
use estudio::{
    cuadro, tempo, tokens, Accion, Articulacion, Capa, Estado, GrupoResistente, Modo, Momento,
    Respuesta,
};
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

/// Rounding in a drawn px (through image units and back).
const TOL_DIBUJO: f64 = 1e-6;

/// The three layers.
const CAPAS: [Capa; 3] = [Capa::Piel, Capa::Musculo, Capa::RayosX];

/// The two modes.
const MODOS: [Modo; 2] = [Modo::App, Modo::Reel];

/// The loads every sweep is served at, kg: none, the README's, the
/// screen's largest.
const CARGAS: [f64; 3] = [0.0, 100.0, 200.0];

/// The depths every sweep is drawn at: standing, half-way, the bottom.
const PROFUNDIDADES: [f64; 3] = [0.0, 0.5, 1.0];

/// The leg rows and their bands.
const FILAS: [(Articulacion, Franja); 2] = [
    (Articulacion::Hip, FILA_CADERA),
    (Articulacion::Knee, FILA_RODILLA),
];

/// The compact line's own words (SPEC-0069 §2.7, the owner's example).
const SIN_COLOR_TXT: &str = "sin color";

/// What the screen must say while there is colour (AC13).
const NO_ES_ACTIVACION: &str = "no es activación";

// The mockup's measures (§2.11a), phone pt.

/// The board's margins.
const MARGEN_PT: f64 = 34.0;
/// The header's line box: the mockup's `h4`, 20 pt from the board's top.
const ENCABEZADO_CAJA_PT: (f64, f64) = (442.0, 462.0);
/// A row's number.
const CIFRA_PT: f64 = 23.0;
/// A meter's top below its row's top.
const MEDIDOR_BAJO_FILA_PT: f64 = 25.0;
/// A meter's track's height.
const VIA_ALTO_PT: f64 = 11.0;
/// A meter's marker: width, height, and how far above the track's top.
const MARCA_PT: (f64, f64, f64) = (2.0, 17.0, 3.0);
/// The pill's top and height.
const PASTILLA_PT: (f64, f64) = (96.0, 30.0);
/// The pill's padding on each side.
const PASTILLA_RELLENO_PT: f64 = 14.0;
/// The pill text's baseline, about.
const PASTILLA_BASE_PT: f64 = 116.5;
/// The legend's baseline.
const LEYENDA_BASE_PT: f64 = 566.0;
/// The five-step key: its top, its width, its height.
const CLAVE_PT: (f64, f64, f64) = (556.0, 36.0, 10.0);
/// The work card: its top, its foot, its radius, its padding.
const TARJETA_PT: (f64, f64, f64, f64) = (656.0, 714.0, 14.0, 14.0);
/// The work card's title and note baselines, about.
const TARJETA_BASES_PT: (f64, f64) = (679.0, 699.0);
/// The work card's number.
const TARJETA_CIFRA_PT: f64 = 28.0;
/// How far an «about» baseline may sit from the mockup's, pt.
const CASI_PT: f64 = 1.0;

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

/// The board's margin, px.
fn margen() -> f64 {
    tam_px(MARGEN_PT)
}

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

/// The served moment at `art` of the frame drawn at `t`.
fn servido_en(e: &Estado, t: f64, art: Articulacion) -> Momento {
    let r = e.lugar.vigente.as_deref().expect("premise: an answer");
    let i = tempo::cuadro_en(e, t).expect("premise: a drawn frame");
    *r.rango.frames[i]
        .moments
        .iter()
        .find(|m| m.joint == art)
        .unwrap_or_else(|| panic!("premise: {art:?} is served"))
}

/// The moment at `art` of the frame drawn at `t`, N·m as served.
fn momento(e: &Estado, t: f64, art: Articulacion) -> f64 {
    servido_en(e, t, art).moment
}

/// Whether the group opposite a leg joint's extensors holds it (§2.7: the
/// figure then lights the extensor at step 0).
fn sostiene_el_opuesto(m: &Momento) -> bool {
    let extensores = match m.joint {
        Articulacion::Hip => GrupoResistente::HipExtensors,
        Articulacion::Knee => GrupoResistente::KneeExtensors,
        otra => panic!("premise: {otra:?} has no row"),
    };
    m.resisting != extensores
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

impl Txt<'_> {
    /// Its left and right ends, px.
    fn extremos(&self) -> (f64, f64) {
        let ancho_px = ancho(self.texto, self.cara, self.pt) * ESCALA;
        let izquierda = match self.alinea {
            Align::Left => self.x,
            Align::Center => self.x - ancho_px / 2.0,
            Align::Right => self.x - ancho_px,
        };
        (izquierda, izquierda + ancho_px)
    }
}

/// A meter piece.
#[derive(Clone, Copy, Debug)]
struct Bar {
    x: f64,
    y: f64,
    ancho: f64,
    llena: f64,
    paso: Option<u8>,
    fuera: bool,
}

/// A background piece.
#[derive(Clone, Copy, Debug)]
struct Fnd {
    x: f64,
    y: f64,
    ancho: f64,
    alto: f64,
    radio: f64,
    relleno: Option<Rgb>,
    borde: Option<Rgb>,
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
            Pieza::Barra { .. } | Pieza::Fondo { .. } | Pieza::Trazo { .. } => None,
        })
        .collect()
}

fn barras_de(ps: &[Pieza]) -> Vec<Bar> {
    ps.iter()
        .filter_map(|p| match p {
            Pieza::Barra {
                x_px,
                y_px: y,
                ancho_px,
                llena,
                paso,
                fuera_de_escala,
            } => Some(Bar {
                x: *x_px,
                y: *y,
                ancho: *ancho_px,
                llena: *llena,
                paso: *paso,
                fuera: *fuera_de_escala,
            }),
            Pieza::Texto { .. } | Pieza::Fondo { .. } | Pieza::Trazo { .. } => None,
        })
        .collect()
}

fn fondos_de(ps: &[Pieza]) -> Vec<Fnd> {
    ps.iter()
        .filter_map(|p| match p {
            Pieza::Fondo {
                x_px,
                y_px: y,
                ancho_px,
                alto_px,
                radio_px,
                relleno,
                borde,
            } => Some(Fnd {
                x: *x_px,
                y: *y,
                ancho: *ancho_px,
                alto: *alto_px,
                radio: *radio_px,
                relleno: *relleno,
                borde: *borde,
            }),
            Pieza::Texto { .. } | Pieza::Barra { .. } | Pieza::Trazo { .. } => None,
        })
        .collect()
}

/// A piece's baseline (a text) or top (a meter, a background), canvas px.
fn y_de(p: &Pieza) -> f64 {
    match p {
        Pieza::Texto { y_px: y, .. }
        | Pieza::Barra { y_px: y, .. }
        | Pieza::Fondo { y_px: y, .. } => *y,
        Pieza::Trazo { desde_px, .. } => desde_px.1,
    }
}

/// Whether `y` (canvas px) lies in `f`, its ends included.
fn en_franja(y: f64, f: Franja) -> bool {
    y_px(f.desde_pt) - TOL <= y && y <= y_px(f.hasta_pt) + TOL
}

/// Whether a background lies wholly in `f`, its top and its foot.
fn fondo_en(f: &Fnd, franja: Franja) -> bool {
    en_franja(f.y, franja) && en_franja(f.y + f.alto, franja)
}

/// Whether `a` and `b` (px) agree up to `tol`.
fn casi(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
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

/// The one meter whose top lies in `franja`.
fn barra_en(ps: &[Pieza], franja: Franja, que: &str) -> Bar {
    let hallados: Vec<Bar> = barras_de(ps)
        .into_iter()
        .filter(|b| en_franja(b.y, franja))
        .collect();
    match hallados.as_slice() {
        [una] => *una,
        otras => panic!("{que}: {} meters in {franja:?}: {otras:?}", otras.len()),
    }
}

/// The one text piece in `franja` that carries a unit of N·m: the row's
/// number.
fn numero_en<'a>(ps: &'a [Pieza], franja: Franja, que: &str) -> Txt<'a> {
    let hallados: Vec<Txt<'a>> = textos_de(ps)
        .into_iter()
        .filter(|t| en_franja(t.y, franja) && t.texto.contains("N·m"))
        .collect();
    match hallados.as_slice() {
        [uno] => *uno,
        otros => panic!("{que}: {} numbers in {franja:?}: {otros:?}", otros.len()),
    }
}

/// The backgrounds lying wholly in `franja`.
fn fondos_en(ps: &[Pieza], franja: Franja) -> Vec<Fnd> {
    fondos_de(ps)
        .into_iter()
        .filter(|f| fondo_en(f, franja))
        .collect()
}

/// The one background lying wholly in `franja`.
fn el_fondo_en(ps: &[Pieza], franja: Franja, que: &str) -> Fnd {
    match fondos_en(ps, franja).as_slice() {
        [uno] => *uno,
        otros => panic!(
            "{que}: {} backgrounds in {franja:?}: {otros:?}",
            otros.len()
        ),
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

/// The pill's text for `capa` in 69-f2a (no touch yet).
fn pastilla_de(capa: Capa) -> &'static str {
    match capa {
        Capa::Musculo => textos::PASTILLA,
        Capa::Piel | Capa::RayosX => textos::ARRASTRA,
    }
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
        otra => panic!("a meter's part is a flat-filled Path, not {otra:?}"),
    }
}

/// The palette token `nombre`.
fn token(nombre: &str) -> Rgb {
    tokens::TODOS
        .iter()
        .find(|(n, _)| *n == nombre)
        .map_or_else(|| panic!("«{nombre}» is a palette token"), |&(_, c)| c)
}

/// Whether `c` is a solid palette token.
fn es_token(c: Rgb) -> bool {
    tokens::TODOS.iter().any(|&(_, t)| t == c)
}

/// The box a primitive list's points span, canvas px.
#[derive(Clone, Copy, Debug)]
struct Caja {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

impl Caja {
    fn alto(&self) -> f64 {
        self.y1 - self.y0
    }

    fn ancho(&self) -> f64 {
        self.x1 - self.x0
    }

    /// Whether it is (`x`, `y`, `ancho`, `alto`) up to drawing rounding.
    fn es(&self, x: f64, y: f64, ancho: f64, alto: f64) -> bool {
        casi(self.x0, x, TOL_DIBUJO)
            && casi(self.y0, y, TOL_DIBUJO)
            && casi(self.x1, x + ancho, TOL_DIBUJO)
            && casi(self.y1, y + alto, TOL_DIBUJO)
    }
}

fn caja(prims: &[Prim2]) -> Caja {
    let ps: Vec<(f64, f64)> = puntos(prims).into_iter().map(px).collect();
    assert!(!ps.is_empty(), "premise: something drawn");
    Caja {
        x0: ps.iter().map(|p| p.0).fold(f64::INFINITY, f64::min),
        y0: ps.iter().map(|p| p.1).fold(f64::INFINITY, f64::min),
        x1: ps.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max),
        y1: ps.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max),
    }
}

/// The meter every `dibujar` test draws: its left edge, top and width, px.
const MEDIDOR_PX: (f64, f64, f64) = (300.0, 1300.0, 600.0);

fn medidor_pieza(llena: f64, paso: Option<u8>) -> Pieza {
    Pieza::Barra {
        x_px: MEDIDOR_PX.0,
        y_px: MEDIDOR_PX.1,
        ancho_px: MEDIDOR_PX.2,
        llena,
        paso,
        fuera_de_escala: false,
    }
}

/// A drawn part of a meter: its box and its colour, and where it was drawn.
#[derive(Clone, Copy, Debug)]
struct Parte {
    caja: Caja,
    color: Rgb,
    orden: usize,
}

/// A drawn meter's parts: the marker is the one 17 pt tall; of the 11 pt
/// tall ones the track is drawn first (a fill under its track would not
/// show) and the fill second.
#[derive(Clone, Copy, Debug)]
struct Partes {
    via: Parte,
    relleno: Option<Parte>,
    marca: Parte,
}

fn partes(llena: f64, paso: Option<u8>) -> Partes {
    let prims = dibujar(&[medidor_pieza(llena, paso)]);
    let todas: Vec<Parte> = prims
        .iter()
        .enumerate()
        .map(|(orden, p)| Parte {
            caja: caja(std::slice::from_ref(p)),
            color: relleno(p),
            orden,
        })
        .collect();
    let (marcas, tiras): (Vec<Parte>, Vec<Parte>) = todas
        .iter()
        .partition(|p| casi(p.caja.alto(), tam_px(MARCA_PT.1), TOL_DIBUJO));
    let [marca] = marcas.as_slice() else {
        panic!("llena {llena} {paso:?}: one 17 pt marker, not {marcas:?}");
    };
    match tiras.as_slice() {
        [via] => Partes {
            via: *via,
            relleno: None,
            marca: *marca,
        },
        [via, tira] => Partes {
            via: *via,
            relleno: Some(*tira),
            marca: *marca,
        },
        otras => panic!("llena {llena} {paso:?}: a track and at most a fill, not {otras:?}"),
    }
}

/// Step `paso`'s colour: the fill a half-full meter at that step draws.
fn color_de_paso(paso: u8) -> Rgb {
    partes(0.5, Some(paso))
        .relleno
        .expect("a half-full meter has a fill")
        .color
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
fn the_header_is_mono_15_2_pt_in_bone_at_the_left_margin_within_its_line_box() {
    let (arriba, abajo) = (y_px(ENCABEZADO_CAJA_PT.0), y_px(ENCABEZADO_CAJA_PT.1));
    for modo in MODOS {
        for capa in CAPAS {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let que = format!("{modo:?} {capa:?}");
            let h = el_que_dice(&ps, textos::ENCABEZADO, &que);
            assert_eq!(h.cara, Cara::Mono, "{que}");
            assert_eq!(h.pt.to_bits(), TABLERO_PT.to_bits(), "{que}");
            assert_eq!(h.color, token("bone"), "{que}");
            assert_eq!(h.alinea, Align::Left, "{que}");
            assert!(casi(h.x, margen(), TOL), "{que}: at x {} px", h.x);
            assert!(
                arriba - TOL <= h.y && h.y <= abajo + TOL,
                "{que}: baseline {} px outside the line box {arriba}–{abajo} px",
                h.y
            );
        }
    }
}

#[test]
fn the_header_s_ink_lies_between_the_layer_control_and_the_hip_row() {
    for modo in MODOS {
        for capa in CAPAS {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let que = format!("{modo:?} {capa:?}");
            let h = el_que_dice(&ps, textos::ENCABEZADO, &que);
            let tinta = texto(h.texto, h.cara, h.pt, unidades(h.x, h.y), h.alinea, h.color);
            let c = caja(&tinta);
            assert!(
                c.y0 > y_px(reparto::CAPAS.hasta_pt),
                "{que}: the glyph tops at {} px reach the layer control ({} px)",
                c.y0,
                y_px(reparto::CAPAS.hasta_pt)
            );
            assert!(
                c.y1 < y_px(FILA_CADERA.desde_pt),
                "{que}: the glyphs reach {} px, into the hip row",
                c.y1
            );
        }
    }
}

#[test]
fn the_pill_in_skin_and_x_ray_says_drag_to_turn() {
    for modo in MODOS {
        for capa in [Capa::Piel, Capa::RayosX] {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let que = format!("{modo:?} {capa:?}");
            let p = el_que_dice(&ps, textos::ARRASTRA, &que);
            assert_eq!(p.texto, textos::ARRASTRA, "{que}");
            for otra in [textos::PASTILLA, textos::PASTILLA_COLOR] {
                assert!(!alguno_dice(&ps, otra), "{que}: «{otra}»");
            }
        }
    }
}

#[test]
fn the_pill_in_the_muscle_layer_says_touch_a_muscle_it_is_not_activation() {
    for modo in MODOS {
        let ps = piezas(&estado(modo, 100.0, Capa::Musculo, 1.0), T);
        let p = el_que_dice(&ps, textos::PASTILLA, &format!("{modo:?}"));
        assert_eq!(p.texto, textos::PASTILLA);
        assert!(
            !alguno_dice(&ps, textos::ARRASTRA),
            "{modo:?}: the drag pill goes in Musculo"
        );
        assert!(
            !alguno_dice(&ps, textos::PASTILLA_COLOR),
            "{modo:?}: the after-touch pill before any touch (69-g2)"
        );
    }
}

#[test]
fn the_muscle_layer_s_pill_stays_at_every_depth() {
    for modo in MODOS {
        for i in 0..=20 {
            let k = f64::from(i) / 20.0;
            let ps = piezas(&estado(modo, 100.0, Capa::Musculo, k), T);
            assert!(alguno_dice(&ps, NO_ES_ACTIVACION), "{modo:?} at k = {k}");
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
            assert!(alguno_dice(&ps, NO_ES_ACTIVACION), "{modo:?} at {t} s");
        }
    }
}

#[test]
fn while_there_is_colour_the_screen_says_it_is_not_activation() {
    for modo in MODOS {
        for kg in CARGAS {
            for k in PROFUNDIDADES {
                let ps = piezas(&estado(modo, kg, Capa::Musculo, k), T);
                assert!(alguno_dice(&ps, NO_ES_ACTIVACION), "{modo:?} {kg} kg k={k}");
            }
        }
    }
}

#[test]
fn the_pill_says_it_again_after_a_round_trip_through_skin() {
    for modo in MODOS {
        let e = estado(modo, 100.0, Capa::Musculo, 0.5);
        let e = hacer(&e, Accion::Capa(Capa::Piel), 1.0);
        assert!(
            !alguno_dice(&piezas(&e, T), NO_ES_ACTIVACION),
            "premise: {modo:?} Piel shows the drag pill"
        );
        let e = hacer(&e, Accion::Capa(Capa::Musculo), 2.0);
        let ps = piezas(&e, T);
        assert_eq!(
            el_que_dice(&ps, NO_ES_ACTIVACION, &format!("{modo:?}")).texto,
            textos::PASTILLA,
            "{modo:?}"
        );
    }
}

#[test]
fn the_pill_s_background_is_a_fully_rounded_marino_rectangle_centred_at_96_to_126_pt() {
    for modo in MODOS {
        for capa in CAPAS {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let que = format!("{modo:?} {capa:?}");
            let f = el_fondo_en(&ps, reparto::PASTILLA, &que);
            let alto = tam_px(PASTILLA_PT.1);
            assert!(casi(f.y, y_px(PASTILLA_PT.0), TOL), "{que}: top {} px", f.y);
            assert!(casi(f.alto, alto, TOL), "{que}: {} px tall", f.alto);
            assert!(
                casi(f.radio, alto / 2.0, TOL),
                "{que}: radius {} px",
                f.radio
            );
            assert_eq!(f.relleno, Some(token("monito-marino")), "{que}");
            assert_eq!(f.borde, Some(token("monito-dial-apagado")), "{que}");
            assert!(
                casi(f.x + f.ancho / 2.0, LIENZO.0 / 2.0, TOL),
                "{que}: centred at {} px",
                f.x + f.ancho / 2.0
            );
            let texto_px = ancho(pastilla_de(capa), Cara::Saira, LECTURA_PT) * ESCALA;
            assert!(
                casi(f.ancho, texto_px + 2.0 * tam_px(PASTILLA_RELLENO_PT), TOL),
                "{que}: {} px wide for a text of {texto_px} px",
                f.ancho
            );
        }
    }
}

#[test]
fn the_pill_s_text_is_saira_16_pt_gris_centred_on_its_background() {
    for modo in MODOS {
        for capa in CAPAS {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let que = format!("{modo:?} {capa:?}");
            let t = el_que_dice(&ps, pastilla_de(capa), &que);
            assert_eq!(t.cara, Cara::Saira, "{que}");
            assert_eq!(t.pt.to_bits(), LECTURA_PT.to_bits(), "{que}");
            assert_eq!(t.color, token("monito-gris"), "{que}");
            assert_eq!(t.alinea, Align::Center, "{que}");
            assert!(casi(t.x, LIENZO.0 / 2.0, TOL), "{que}: at x {} px", t.x);
            assert!(
                en_franja(t.y, reparto::PASTILLA),
                "{que}: baseline {} px",
                t.y
            );
            assert!(
                casi(t.y, y_px(PASTILLA_BASE_PT), tam_px(CASI_PT)),
                "{que}: baseline {} px, not about {} px",
                t.y,
                y_px(PASTILLA_BASE_PT)
            );
        }
    }
}

#[test]
fn every_background_comes_before_the_texts_on_it() {
    for (que, e) in barrido() {
        let ps = piezas(e, T);
        for (i, p) in ps.iter().enumerate() {
            let Some(f) = fondos_de(std::slice::from_ref(p)).pop() else {
                continue;
            };
            for (j, q) in ps.iter().enumerate().take(i) {
                for t in textos_de(std::slice::from_ref(q)) {
                    let (izquierda, derecha) = t.extremos();
                    let encima = f.y <= t.y
                        && t.y <= f.y + f.alto
                        && izquierda < f.x + f.ancho
                        && f.x < derecha;
                    assert!(
                        !encima,
                        "{que}: «{}» (piece {j}) is drawn under its background {f:?} (piece {i})",
                        t.texto
                    );
                }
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
            for (art, franja) in FILAS {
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
fn each_row_s_number_is_mono_23_pt_bone_on_the_left_and_one_piece_with_its_unit() {
    for (que, e) in barrido() {
        let ps = piezas(e, T);
        for (art, franja) in FILAS {
            let n = numero_en(&ps, franja, &format!("{que} {art:?}"));
            let que = format!("{que} {art:?}: «{}»", n.texto);
            assert_eq!(n.cara, Cara::Mono, "{que}");
            assert_eq!(n.pt.to_bits(), CIFRA_PT.to_bits(), "{que}");
            assert_eq!(n.color, token("bone"), "{que}");
            assert_eq!(n.alinea, Align::Left, "{que}");
            assert!(casi(n.x, margen(), TOL), "{que}: at x {} px", n.x);
            assert!(dice(n.texto, momento(e, T, art), "N·m"), "{que}");
        }
    }
}

#[test]
fn each_row_s_label_is_mono_14_5_pt_gris_on_the_right() {
    for (que, e) in barrido() {
        let ps = piezas(e, T);
        for (art, _) in FILAS {
            let que = format!("{que} {art:?}");
            let l = el_que_dice(&ps, &fila(art, e.capa), &que);
            assert_eq!(l.cara, Cara::Mono, "{que}");
            assert_eq!(l.pt.to_bits(), ETIQUETA_PT.to_bits(), "{que}");
            assert_eq!(l.color, token("monito-gris"), "{que}");
            assert_eq!(l.alinea, Align::Right, "{que}");
            assert!(
                casi(l.x, LIENZO.0 - margen(), TOL),
                "{que}: at x {} px",
                l.x
            );
        }
    }
}

#[test]
fn each_row_s_number_and_label_sit_above_its_meter_without_touching() {
    for (que, e) in barrido() {
        let ps = piezas(e, T);
        for (art, franja) in FILAS {
            let que = format!("{que} {art:?}");
            let n = numero_en(&ps, franja, &que);
            let l = el_que_dice(&ps, &fila(art, e.capa), &que);
            let b = barra_en(&ps, franja, &que);
            assert!(n.y <= b.y + TOL, "{que}: the number under the meter");
            assert!(l.y <= b.y + TOL, "{que}: the label under the meter");
            assert!(
                n.extremos().1 < l.extremos().0,
                "{que}: «{}» runs into «{}»",
                n.texto,
                l.texto
            );
        }
    }
}

#[test]
fn the_row_numbers_are_the_served_moments_at_the_drawn_frame() {
    for kg in CARGAS {
        for capa in CAPAS {
            for i in 0..=8 {
                let k = f64::from(i) / 8.0;
                let e = estado(Modo::App, kg, capa, k);
                let ps = piezas(&e, T);
                for (art, franja) in FILAS {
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
        for (art, franja) in FILAS {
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
    for (art, franja) in FILAS {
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
    for (art, franja) in FILAS {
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
    for (art, franja) in FILAS {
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

// ========================================================== AC13, AC16 ==

#[test]
fn each_row_s_meter_fills_to_its_moment_over_the_scale_and_in_musculo_takes_its_step() {
    for kg in CARGAS {
        for capa in CAPAS {
            for i in 0..=8 {
                let k = f64::from(i) / 8.0;
                let e = estado(Modo::App, kg, capa, k);
                let ps = piezas(&e, T);
                for (art, franja) in FILAS {
                    let que = format!("{kg} kg {capa:?} k={k} {art:?}");
                    let b = barra_en(&ps, franja, &que);
                    let servido = servido_en(&e, T, art);
                    let escalon = nivel(servido.moment, ESCALA_NM);
                    assert_eq!(b.fuera, escalon.fuera_de_escala, "{que}");
                    let parte = (servido.moment.abs() / ESCALA_NM).min(1.0);
                    let (llena, paso) = match capa {
                        Capa::Musculo if sostiene_el_opuesto(&servido) => (0.0, Some(0)),
                        Capa::Musculo => (parte, Some(escalon.paso)),
                        Capa::Piel | Capa::RayosX => (parte, None),
                    };
                    assert!(
                        casi(b.llena, llena, 1e-12),
                        "{que}: filled to {}, not {llena}",
                        b.llena
                    );
                    assert_eq!(b.paso, paso, "{que}");
                }
            }
        }
    }
}

#[test]
fn the_sweep_meets_both_a_joint_the_extensors_hold_and_one_the_flexors_hold_in_musculo() {
    let mut vistos = (false, false);
    for k in PROFUNDIDADES {
        let e = estado(Modo::App, 100.0, Capa::Musculo, k);
        for (art, _) in FILAS {
            if sostiene_el_opuesto(&servido_en(&e, T, art)) {
                vistos.1 = true;
            } else {
                vistos.0 = true;
            }
        }
    }
    assert_eq!(vistos, (true, true), "premise of the meter sweep");
}

#[test]
fn every_meter_s_fill_lies_between_0_and_1() {
    for (que, e) in barrido() {
        for b in barras_de(&piezas(e, T)) {
            assert!((0.0..=1.0).contains(&b.llena), "{que}: {b:?}");
        }
    }
}

#[test]
fn a_flexor_held_hip_in_the_muscle_layer_shows_an_empty_meter_at_step_0_and_its_real_number() {
    let respuesta = con_momento("hip", "hip_flexors", -300.0);
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    let b = barra_en(&ps, FILA_CADERA, "hip");
    assert_eq!(b.llena.to_bits(), 0.0_f64.to_bits(), "{b:?}");
    assert_eq!(b.paso, Some(0), "{b:?}");
    assert!(!b.fuera, "{b:?}");
    assert!(muestra_en(&ps, FILA_CADERA, 300.0, "N·m"));
}

#[test]
fn a_flexor_held_hip_in_skin_and_x_ray_fills_its_meter_to_its_size_without_colour() {
    let respuesta = con_momento("hip", "hip_flexors", -300.0);
    for capa in [Capa::Piel, Capa::RayosX] {
        let ps = piezas(&con(&respuesta, Modo::App, 100.0, capa, 1.0), T);
        let b = barra_en(&ps, FILA_CADERA, "hip");
        assert!(casi(b.llena, 300.0 / ESCALA_NM, 1e-12), "{capa:?}: {b:?}");
        assert_eq!(b.paso, None, "{capa:?}");
    }
}

#[test]
fn the_meter_spans_the_row_between_the_margins_its_top_25_pt_below_the_row_s_top() {
    for capa in CAPAS {
        for k in PROFUNDIDADES {
            let ps = piezas(&estado(Modo::App, 100.0, capa, k), T);
            for (art, franja) in FILAS {
                let que = format!("{capa:?} k={k} {art:?}");
                let b = barra_en(&ps, franja, &que);
                assert!(!b.fuera, "premise: {que} within the scale");
                assert!(
                    casi(b.y, y_px(franja.desde_pt + MEDIDOR_BAJO_FILA_PT), TOL),
                    "{que}: top {} px",
                    b.y
                );
                assert!(casi(b.x, margen(), TOL), "{que}: from {} px", b.x);
                assert!(
                    casi(b.x + b.ancho, LIENZO.0 - margen(), TOL),
                    "{que}: to {} px",
                    b.x + b.ancho
                );
            }
        }
    }
}

#[test]
fn the_board_has_one_meter_per_leg_row_and_no_other() {
    for (que, e) in barrido() {
        let ps = piezas(e, T);
        assert_eq!(barras_de(&ps).len(), 2, "{que}");
        barra_en(&ps, FILA_CADERA, que);
        barra_en(&ps, FILA_RODILLA, que);
    }
}

#[test]
fn no_meter_is_marked_out_of_scale_within_the_scale() {
    for kg in CARGAS {
        for k in PROFUNDIDADES {
            let ps = piezas(&estado(Modo::App, kg, Capa::Musculo, k), T);
            assert!(!alguno_dice(&ps, textos::FUERA_DE_ESCALA), "{kg} kg k={k}");
            assert!(barras_de(&ps).iter().all(|b| !b.fuera), "{kg} kg k={k}");
        }
    }
}

#[test]
fn a_hip_moment_above_the_scale_keeps_its_number_fills_its_meter_and_is_marked() {
    let respuesta = con_momento("hip", "hip_extensors", 900.0);
    for capa in CAPAS {
        let ps = piezas(&con(&respuesta, Modo::App, 100.0, capa, 1.0), T);
        assert!(muestra_en(&ps, FILA_CADERA, 900.0, "N·m"), "{capa:?}");
        assert!(
            !muestra_en(&ps, FILA_CADERA, ESCALA_NM, "N·m"),
            "{capa:?}: clipped to the scale"
        );
        let b = barra_en(&ps, FILA_CADERA, "hip");
        let paso = (capa == Capa::Musculo).then_some(PASOS - 1);
        assert_eq!(b.llena.to_bits(), 1.0_f64.to_bits(), "{capa:?}: {b:?}");
        assert_eq!((b.paso, b.fuera), (paso, true), "{capa:?}");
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
    assert_eq!(b.llena.to_bits(), 1.0_f64.to_bits(), "{b:?}");
    assert_eq!((b.paso, b.fuera), (Some(PASOS - 1), true));
    let marca = el_que_dice(&ps, textos::FUERA_DE_ESCALA, "knee");
    assert!(en_franja(marca.y, FILA_RODILLA), "{} px", marca.y);
    assert!(!barra_en(&ps, FILA_CADERA, "hip").fuera);
}

#[test]
fn an_over_scale_moment_the_flexors_hold_shows_step_0_in_musculo_and_is_still_marked() {
    let respuesta = con_momento("hip", "hip_flexors", -900.0);
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    assert!(muestra_en(&ps, FILA_CADERA, 900.0, "N·m"));
    let b = barra_en(&ps, FILA_CADERA, "hip");
    assert_eq!(b.llena.to_bits(), 0.0_f64.to_bits(), "{b:?}");
    assert_eq!((b.paso, b.fuera), (Some(0), true), "{b:?}");
    let marca = el_que_dice(&ps, textos::FUERA_DE_ESCALA, "hip");
    assert!(en_franja(marca.y, FILA_CADERA), "{} px", marca.y);
}

#[test]
fn an_over_scale_moment_the_flexors_hold_fills_its_meter_in_skin_and_x_ray() {
    let respuesta = con_momento("hip", "hip_flexors", -900.0);
    for capa in [Capa::Piel, Capa::RayosX] {
        let ps = piezas(&con(&respuesta, Modo::App, 100.0, capa, 1.0), T);
        let b = barra_en(&ps, FILA_CADERA, "hip");
        assert_eq!(b.llena.to_bits(), 1.0_f64.to_bits(), "{capa:?}: {b:?}");
        assert_eq!((b.paso, b.fuera), (None, true), "{capa:?}");
        assert!(alguno_dice(&ps, textos::FUERA_DE_ESCALA), "{capa:?}");
    }
}

#[test]
fn the_out_of_scale_mark_is_saira_14_5_naranja_on_the_meter_s_line_and_the_meter_starts_after_it() {
    let respuesta = mutada(|r| {
        fijar_momento(r, "hip", "hip_extensors", 900.0);
        fijar_momento(r, "knee", "knee_flexors", -1000.0);
    });
    for modo in MODOS {
        for capa in CAPAS {
            let ps = piezas(&con(&respuesta, modo, 100.0, capa, 1.0), T);
            let marcas: Vec<Txt<'_>> = textos_de(&ps)
                .into_iter()
                .filter(|t| t.texto == textos::FUERA_DE_ESCALA)
                .collect();
            assert_eq!(marcas.len(), 2, "{modo:?} {capa:?}: {marcas:?}");
            for (art, franja) in FILAS {
                let que = format!("{modo:?} {capa:?} {art:?}");
                let b = barra_en(&ps, franja, &que);
                let m = marcas
                    .iter()
                    .find(|t| en_franja(t.y, franja))
                    .unwrap_or_else(|| panic!("{que}: no mark in its row"));
                assert_eq!(m.cara, Cara::Saira, "{que}");
                assert_eq!(m.pt.to_bits(), ETIQUETA_PT.to_bits(), "{que}");
                assert_eq!(m.color, token("monito-naranja"), "{que}");
                assert_eq!(m.alinea, Align::Left, "{que}");
                assert!(casi(m.x, margen(), TOL), "{que}: at x {} px", m.x);
                assert!(
                    casi(m.y, b.y + tam_px(VIA_ALTO_PT), TOL),
                    "{que}: baseline {} px, the track's bottom {} px",
                    m.y,
                    b.y + tam_px(VIA_ALTO_PT)
                );
                assert!(
                    casi(b.y, y_px(franja.desde_pt + MEDIDOR_BAJO_FILA_PT), TOL),
                    "{que}: the meter's top {} px",
                    b.y
                );
                assert!(
                    b.x >= m.extremos().1 - TOL,
                    "{que}: the meter starts at {} px, under the mark ending at {} px",
                    b.x,
                    m.extremos().1
                );
                assert!(
                    casi(b.x + b.ancho, LIENZO.0 - margen(), TOL),
                    "{que}: the meter ends at {} px",
                    b.x + b.ancho
                );
            }
        }
    }
}

#[test]
fn a_moment_at_the_scale_itself_fills_its_meter_at_the_top_step_and_is_not_marked() {
    let respuesta = con_momento("hip", "hip_extensors", ESCALA_NM);
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    let b = barra_en(&ps, FILA_CADERA, "hip");
    assert_eq!(b.llena.to_bits(), 1.0_f64.to_bits(), "{b:?}");
    assert_eq!((b.paso, b.fuera), (Some(PASOS - 1), false));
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
fn the_compact_line_lies_in_its_band_in_saira_16_pt_gris() {
    for capa in CAPAS {
        for k in PROFUNDIDADES {
            let ps = piezas(&estado(Modo::App, 100.0, capa, k), T);
            let que = format!("{capa:?} k={k}");
            let linea = el_que_dice(&ps, SIN_COLOR_TXT, &que);
            assert!(
                en_franja(linea.y, SIN_COLOR),
                "{que}: baseline {} px not in {SIN_COLOR:?}",
                linea.y
            );
            assert_eq!(linea.cara, Cara::Saira, "{que}");
            assert_eq!(linea.pt.to_bits(), LECTURA_PT.to_bits(), "{que}");
            assert_eq!(linea.color, token("monito-gris"), "{que}");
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
fn the_legend_is_the_scale_and_calculated_in_mono_14_5_gris_on_its_band() {
    for modo in MODOS {
        for capa in CAPAS {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let que = format!("{modo:?} {capa:?}");
            let leyenda = textos::leyenda(ESCALA_NM);
            let t = el_que_dice(&ps, &leyenda, &que);
            assert_eq!(t.texto, leyenda, "{que}");
            assert_eq!(t.cara, Cara::Mono, "{que}");
            assert_eq!(t.pt.to_bits(), ETIQUETA_PT.to_bits(), "{que}");
            assert_eq!(t.color, token("monito-gris"), "{que}");
            assert_eq!(t.alinea, Align::Left, "{que}");
            assert!(en_franja(t.y, ESCALA_Y_PROCEDENCIA), "{que}: {} px", t.y);
            assert!(
                casi(t.y, y_px(LEYENDA_BASE_PT), TOL),
                "{que}: baseline {} px, not {} px",
                t.y,
                y_px(LEYENDA_BASE_PT)
            );
        }
    }
}

#[test]
fn the_long_provenance_label_is_not_on_the_board() {
    for (que, e) in barrido() {
        assert!(
            !alguno_dice(&piezas(e, T), textos::PROCEDENCIA),
            "{que}: it heads the sheet (69-f2b)"
        );
    }
}

#[test]
fn the_muscle_layer_s_legend_opens_with_the_five_step_key() {
    for modo in MODOS {
        let ps = piezas(&estado(modo, 100.0, Capa::Musculo, 1.0), T);
        let mut clave = fondos_en(&ps, ESCALA_Y_PROCEDENCIA);
        assert_eq!(clave.len(), usize::from(PASOS), "{modo:?}: {clave:?}");
        clave.sort_by(|a, b| a.x.total_cmp(&b.x));
        let (arriba, ancho_total, alto) =
            (y_px(CLAVE_PT.0), tam_px(CLAVE_PT.1), tam_px(CLAVE_PT.2));
        let mut x = margen();
        for (i, f) in clave.iter().enumerate() {
            let que = format!("{modo:?} swatch {i}");
            assert!(casi(f.x, x, TOL), "{que}: from {} px, not {x} px", f.x);
            assert!(casi(f.y, arriba, TOL), "{que}: top {} px", f.y);
            assert!(casi(f.alto, alto, TOL), "{que}: {} px tall", f.alto);
            #[allow(clippy::cast_possible_truncation)]
            let paso = i as u8;
            assert_eq!(f.relleno, Some(color_de_paso(paso)), "{que}");
            x += f.ancho;
        }
        assert!(
            casi(x, margen() + ancho_total, TOL),
            "{modo:?}: the key ends at {x} px, not {} px",
            margen() + ancho_total
        );
        let t = el_que_dice(&ps, &textos::leyenda(ESCALA_NM), &format!("{modo:?}"));
        assert!(
            t.x >= x - TOL,
            "{modo:?}: the legend at {} px starts inside the key",
            t.x
        );
    }
}

#[test]
fn skin_and_x_ray_have_no_key_and_their_legend_starts_at_the_margin() {
    for modo in MODOS {
        for capa in [Capa::Piel, Capa::RayosX] {
            let ps = piezas(&estado(modo, 100.0, capa, 1.0), T);
            let que = format!("{modo:?} {capa:?}");
            assert!(
                fondos_en(&ps, ESCALA_Y_PROCEDENCIA).is_empty(),
                "{que}: a colour key without colour"
            );
            let t = el_que_dice(&ps, &textos::leyenda(ESCALA_NM), &que);
            assert!(casi(t.x, margen(), TOL), "{que}: at x {} px", t.x);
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
fn the_app_s_work_card_lies_at_656_to_714_pt_between_the_margins_above_the_compact_line() {
    for capa in CAPAS {
        for k in PROFUNDIDADES {
            let ps = piezas(&estado(Modo::App, 100.0, capa, k), T);
            let que = format!("{capa:?} k={k}");
            let f = el_fondo_en(&ps, SOLO_APP, &que);
            assert!(casi(f.y, y_px(TARJETA_PT.0), TOL), "{que}: top {} px", f.y);
            assert!(
                casi(f.y + f.alto, y_px(TARJETA_PT.1), TOL),
                "{que}: foot {} px",
                f.y + f.alto
            );
            assert!(casi(f.x, margen(), TOL), "{que}: from {} px", f.x);
            assert!(
                casi(f.x + f.ancho, LIENZO.0 - margen(), TOL),
                "{que}: to {} px",
                f.x + f.ancho
            );
            assert!(
                casi(f.radio, tam_px(TARJETA_PT.2), TOL),
                "{que}: radius {} px",
                f.radio
            );
            assert_eq!(f.relleno, None, "{que}");
            assert_eq!(f.borde, Some(token("monito-dial-apagado")), "{que}");
            assert!(
                f.y + f.alto <= y_px(SIN_COLOR.desde_pt) + TOL,
                "{que}: the card reaches the compact line's band"
            );
            let linea = el_que_dice(&ps, SIN_COLOR_TXT, &que);
            assert!(
                linea.y > f.y + f.alto,
                "{que}: the compact line at {} px is not below the card",
                linea.y
            );
        }
    }
}

#[test]
fn the_work_card_says_its_title_and_note_on_the_left_in_gris() {
    let ps = piezas(&estado(Modo::App, 100.0, Capa::Musculo, 1.0), T);
    let izquierda = margen() + tam_px(TARJETA_PT.3);
    for (aguja, cara, base) in [
        (textos::TRABAJO, Cara::Mono, TARJETA_BASES_PT.0),
        (textos::TRABAJO_NOTA, Cara::Saira, TARJETA_BASES_PT.1),
    ] {
        let t = el_que_dice(&ps, aguja, aguja);
        assert_eq!(t.texto, aguja);
        assert_eq!(t.cara, cara, "{aguja}");
        assert_eq!(t.pt.to_bits(), ETIQUETA_PT.to_bits(), "{aguja}");
        assert_eq!(t.color, token("monito-gris"), "{aguja}");
        assert_eq!(t.alinea, Align::Left, "{aguja}");
        assert!(casi(t.x, izquierda, TOL), "{aguja}: at x {} px", t.x);
        assert!(
            casi(t.y, y_px(base), tam_px(CASI_PT)),
            "{aguja}: baseline {} px, not about {} px",
            t.y,
            y_px(base)
        );
    }
}

#[test]
fn the_work_card_s_number_is_mono_28_pt_bone_right_aligned_inside_the_card() {
    let ps = piezas(&estado(Modo::App, 100.0, Capa::Musculo, 1.0), T);
    let n = el_que_dice(&ps, &format!("{FINO}J"), "the work");
    assert_eq!(n.texto, con_unidad(&cifra(trabajo_100()), "J"));
    assert_eq!(n.cara, Cara::Mono);
    assert_eq!(n.pt.to_bits(), TARJETA_CIFRA_PT.to_bits());
    assert_eq!(n.color, token("bone"));
    assert_eq!(n.alinea, Align::Right);
    assert!(
        casi(n.x, LIENZO.0 - margen() - tam_px(TARJETA_PT.3), TOL),
        "at x {} px",
        n.x
    );
    assert!(
        y_px(TARJETA_PT.0) < n.y && n.y < y_px(TARJETA_PT.1),
        "baseline {} px outside the card",
        n.y
    );
    for aguja in [textos::TRABAJO, textos::TRABAJO_NOTA] {
        let t = el_que_dice(&ps, aguja, aguja);
        assert!(
            t.extremos().1 < n.extremos().0,
            "«{aguja}» runs into the number"
        );
    }
}

#[test]
fn the_app_shows_the_served_work_in_its_app_only_band() {
    for capa in CAPAS {
        for k in PROFUNDIDADES {
            let ps = piezas(&estado(Modo::App, 100.0, capa, k), T);
            let que = format!("{capa:?} k={k}");
            let linea = el_que_dice(&ps, textos::TRABAJO, &que);
            assert!(en_franja(linea.y, SOLO_APP), "{que}: {} px", linea.y);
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
fn no_work_card_at_0_kg() {
    assert_eq!(completa(0.0).rango.work_j, None, "premise: none served");
    for capa in CAPAS {
        let ps = piezas(&estado(Modo::App, 0.0, capa, 1.0), T);
        assert!(!alguno_dice(&ps, "TRABAJO"), "{capa:?}");
        assert!(!alguno_dice(&ps, textos::TRABAJO_NOTA), "{capa:?}");
        assert!(fondos_en(&ps, SOLO_APP).is_empty(), "{capa:?}: a card");
        assert!(
            textos_de(&ps)
                .iter()
                .all(|t| !t.texto.contains(&format!("{FINO}J"))),
            "{capa:?}: a work number"
        );
    }
}

#[test]
fn no_work_card_when_none_is_served() {
    let respuesta = mutada(|r| r["work_j"] = Value::Null);
    let ps = piezas(&con(&respuesta, Modo::App, 100.0, Capa::Musculo, 1.0), T);
    assert!(!alguno_dice(&ps, "TRABAJO"));
    assert!(!alguno_dice(&ps, textos::TRABAJO_NOTA));
    assert!(fondos_en(&ps, SOLO_APP).is_empty(), "a card");
    assert!(!muestra_en(&ps, SOLO_APP, trabajo_100(), "J"));
}

#[test]
fn the_reel_never_shows_the_work() {
    for capa in CAPAS {
        for k in PROFUNDIDADES {
            let ps = piezas(&estado(Modo::Reel, 100.0, capa, k), T);
            assert!(!alguno_dice(&ps, "TRABAJO"), "{capa:?} k={k}");
            assert!(!alguno_dice(&ps, textos::TRABAJO_NOTA), "{capa:?} k={k}");
            assert!(fondos_en(&ps, SOLO_APP).is_empty(), "{capa:?} k={k}");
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
    cadenas.push(textos::leyenda(ESCALA_NM));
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
    let encabezado = Franja {
        desde_pt: ENCABEZADO_CAJA_PT.0,
        hasta_pt: ENCABEZADO_CAJA_PT.1,
    };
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
            let dentro = match &p {
                Pieza::Texto { y_px: y, .. } => {
                    en_franja(*y, encabezado) || franjas.iter().any(|&f| en_franja(*y, f))
                }
                Pieza::Barra { y_px: y, .. } => [FILA_CADERA, FILA_RODILLA]
                    .iter()
                    .any(|&f| en_franja(*y, f) && en_franja(y + tam_px(VIA_ALTO_PT), f)),
                Pieza::Fondo {
                    y_px: y, alto_px, ..
                } => franjas
                    .iter()
                    .any(|&f| en_franja(*y, f) && en_franja(y + alto_px, f)),
                // The board draws no stroke (only the card does).
                Pieza::Trazo { .. } => false,
            };
            assert!(dentro, "{que}: {p:?} lies in no band");
        }
    }
}

#[test]
fn the_board_s_backgrounds_are_the_pill_the_key_and_the_work_card() {
    for (que, e) in barrido() {
        let ps = piezas(e, T);
        let pastilla = fondos_en(&ps, reparto::PASTILLA).len();
        let clave = fondos_en(&ps, ESCALA_Y_PROCEDENCIA).len();
        let tarjeta = fondos_en(&ps, SOLO_APP).len();
        assert_eq!(pastilla, 1, "{que}: the pill");
        let pasos = if e.capa == Capa::Musculo {
            usize::from(PASOS)
        } else {
            0
        };
        assert_eq!(clave, pasos, "{que}: the key");
        let con_trabajo = e.modo == Modo::App
            && e.lugar
                .vigente
                .as_deref()
                .is_some_and(|r| r.rango.work_j.is_some());
        assert_eq!(tarjeta, usize::from(con_trabajo), "{que}: the work card");
        assert_eq!(
            fondos_de(&ps).len(),
            pastilla + clave + tarjeta,
            "{que}: a background outside its band"
        );
    }
}

#[test]
fn every_text_is_at_least_label_size_and_read_text_at_least_16_pt() {
    for (que, e) in barrido() {
        for t in textos_de(&piezas(e, T)) {
            assert!(t.pt >= ETIQUETA_PT, "{que}: «{}» at {} pt", t.texto, t.pt);
            let en_fila = en_franja(t.y, FILA_CADERA) || en_franja(t.y, FILA_RODILLA);
            let se_lee = t.texto == textos::ARRASTRA
                || t.texto.contains(NO_ES_ACTIVACION)
                || t.texto.contains(SIN_COLOR_TXT)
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
            let (izquierda, derecha) = t.extremos();
            assert!(
                izquierda >= -TOL && derecha <= LIENZO.0 + TOL,
                "{que}: «{}» spans {izquierda:.1}–{derecha:.1} px",
                t.texto
            );
        }
    }
}

#[test]
fn every_text_but_the_compact_line_lies_between_the_margins() {
    for (que, e) in barrido() {
        for t in textos_de(&piezas(e, T)) {
            if t.texto.contains(SIN_COLOR_TXT) {
                continue;
            }
            let (izquierda, derecha) = t.extremos();
            assert!(
                izquierda >= margen() - TOL && derecha <= LIENZO.0 - margen() + TOL,
                "{que}: «{}» spans {izquierda:.1}–{derecha:.1} px",
                t.texto
            );
        }
    }
}

#[test]
fn every_text_is_drawn_in_a_solid_palette_token() {
    for (que, e) in barrido() {
        for t in textos_de(&piezas(e, T)) {
            assert!(es_token(t.color), "{que}: «{}» in {:?}", t.texto, t.color);
        }
    }
}

#[test]
fn every_background_but_the_key_is_filled_and_bordered_in_solid_palette_tokens() {
    for (que, e) in barrido() {
        let ps = piezas(e, T);
        for f in fondos_de(&ps) {
            if fondo_en(&f, ESCALA_Y_PROCEDENCIA) {
                // The key's swatches are the meter's step colours, checked
                // against them in `the_muscle_layer_s_legend_opens_with_the_five_step_key`.
                continue;
            }
            for c in [f.relleno, f.borde].into_iter().flatten() {
                assert!(es_token(c), "{que}: {f:?} in {c:?}");
            }
            assert!(
                f.relleno.is_some() || f.borde.is_some(),
                "{que}: an invisible background {f:?}"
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
    assert!(
        !abajo.is_empty(),
        "premise: the work card and the compact line"
    );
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
        "the board's primitives close the frame, over the figure"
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
        y_px: y_px(457.0),
        alinea: Align::Left,
        color: token("bone"),
    };
    let b = Pieza::Barra {
        x_px: 60.0,
        y_px: y_px(FILA_CADERA.desde_pt + MEDIDOR_BAJO_FILA_PT),
        ancho_px: 900.0,
        llena: 0.4,
        paso: Some(2),
        fuera_de_escala: false,
    };
    let c = Pieza::Fondo {
        x_px: 400.0,
        y_px: y_px(PASTILLA_PT.0),
        ancho_px: 280.0,
        alto_px: tam_px(PASTILLA_PT.1),
        radio_px: tam_px(PASTILLA_PT.1) / 2.0,
        relleno: Some(token("monito-marino")),
        borde: Some(token("monito-dial-apagado")),
    };
    let mut juntos = dibujar(std::slice::from_ref(&a));
    juntos.extend(dibujar(std::slice::from_ref(&b)));
    juntos.extend(dibujar(std::slice::from_ref(&c)));
    assert_eq!(dibujar(&[a, b, c]), juntos);
}

#[test]
fn a_meter_draws_its_track_in_ash_dim_its_fill_and_last_its_marker_in_bone() {
    for paso in [None, Some(0), Some(2), Some(PASOS - 1)] {
        let prims = dibujar(&[medidor_pieza(0.5, paso)]);
        assert_eq!(prims.len(), 3, "{paso:?}: track, fill, marker");
        let p = partes(0.5, paso);
        assert_eq!(p.via.color, token("ash-dim"), "{paso:?}");
        assert_eq!(p.marca.color, token("bone"), "{paso:?}");
        let lleno = p.relleno.expect("a half-full meter has a fill");
        assert!(
            p.via.orden < lleno.orden && lleno.orden < p.marca.orden,
            "{paso:?}: drawn track, fill, marker, not {p:?}"
        );
    }
}

#[test]
fn an_empty_meter_draws_its_track_and_its_marker_and_no_fill() {
    for paso in [None, Some(0)] {
        let prims = dibujar(&[medidor_pieza(0.0, paso)]);
        assert_eq!(prims.len(), 2, "{paso:?}: track and marker");
        let p = partes(0.0, paso);
        assert!(p.relleno.is_none(), "{paso:?}");
        assert!(
            p.via.orden < p.marca.orden,
            "{paso:?}: the marker over the track"
        );
    }
}

#[test]
fn a_meter_s_track_is_its_width_and_11_pt_tall_from_its_top() {
    let (x, y, w) = MEDIDOR_PX;
    for llena in [0.0, 0.3, 1.0] {
        let p = partes(llena, Some(1));
        assert!(
            p.via.caja.es(x, y, w, tam_px(VIA_ALTO_PT)),
            "llena {llena}: track {:?}",
            p.via.caja
        );
    }
}

#[test]
fn a_meter_s_fill_covers_its_share_of_the_track() {
    let (x, y, w) = MEDIDOR_PX;
    for llena in [0.05, 0.3, 0.5, 0.89, 1.0] {
        let lleno = partes(llena, None)
            .relleno
            .unwrap_or_else(|| panic!("llena {llena}: a fill"));
        assert!(
            lleno.caja.es(x, y, w * llena, tam_px(VIA_ALTO_PT)),
            "llena {llena}: fill {:?}",
            lleno.caja
        );
    }
}

#[test]
fn a_meter_s_marker_is_2_by_17_pt_from_3_pt_above_the_track_at_the_fill_s_end() {
    let (x, y, w) = MEDIDOR_PX;
    for llena in [0.0, 0.25, 0.5, 1.0] {
        let m = partes(llena, Some(3)).marca.caja;
        let fin = x + w * llena;
        assert!(
            casi(m.ancho(), tam_px(MARCA_PT.0), TOL_DIBUJO),
            "llena {llena}: {} px wide",
            m.ancho()
        );
        assert!(
            casi(m.alto(), tam_px(MARCA_PT.1), TOL_DIBUJO),
            "llena {llena}: {} px tall",
            m.alto()
        );
        assert!(
            casi(m.y0, y - tam_px(MARCA_PT.2), TOL_DIBUJO),
            "llena {llena}: top {} px",
            m.y0
        );
        assert!(
            m.x0 - TOL_DIBUJO <= fin && fin <= m.x1 + TOL_DIBUJO,
            "llena {llena}: the marker {m:?} misses the fill's end {fin} px"
        );
    }
}

#[test]
fn a_meter_s_fill_is_its_step_s_colour_from_monito_musculo_to_monito_naranja() {
    assert_eq!(color_de_paso(0), token("monito-musculo"), "step 0");
    assert_eq!(
        color_de_paso(PASOS - 1),
        token("monito-naranja"),
        "the top step"
    );
    for paso in 1..PASOS {
        assert_ne!(color_de_paso(paso - 1), color_de_paso(paso), "step {paso}");
    }
    for paso in 0..PASOS {
        let c = color_de_paso(paso);
        assert_ne!(c, token("ash-dim"), "step {paso}: the track's colour");
        assert_ne!(c, token("bone"), "step {paso}: the uncoloured fill");
    }
}

#[test]
fn a_meter_without_a_step_fills_in_bone() {
    for llena in [0.1, 0.5, 1.0] {
        let lleno = partes(llena, None)
            .relleno
            .unwrap_or_else(|| panic!("llena {llena}: a fill"));
        assert_eq!(lleno.color, token("bone"), "llena {llena}");
    }
}

#[test]
fn the_out_of_scale_flag_does_not_change_how_a_meter_is_drawn() {
    let con_bandera = |fuera_de_escala| {
        dibujar(&[Pieza::Barra {
            x_px: MEDIDOR_PX.0,
            y_px: MEDIDOR_PX.1,
            ancho_px: MEDIDOR_PX.2,
            llena: 1.0,
            paso: Some(PASOS - 1),
            fuera_de_escala,
        }])
    };
    assert_eq!(con_bandera(true), con_bandera(false));
}

/// A background piece at the pill's place, with `relleno` and `borde`.
fn fondo_pieza(radio_px: f64, relleno: Option<Rgb>, borde: Option<Rgb>) -> Pieza {
    Pieza::Fondo {
        x_px: 400.0,
        y_px: 1200.0,
        ancho_px: 280.0,
        alto_px: 83.0,
        radio_px,
        relleno,
        borde,
    }
}

#[test]
fn a_background_draws_one_path_filled_in_its_fill_and_stroked_in_its_border() {
    let (marino, dial) = (token("monito-marino"), token("monito-dial-apagado"));
    for (relleno, borde) in [
        (Some(marino), Some(dial)),
        (Some(marino), None),
        (None, Some(dial)),
    ] {
        let que = format!("{relleno:?} {borde:?}");
        let prims = dibujar(&[fondo_pieza(41.5, relleno, borde)]);
        let [Prim2::Path { style, .. }] = prims.as_slice() else {
            panic!("{que}: one path, not {prims:?}");
        };
        match relleno {
            Some(c) => assert_eq!(
                style.fill,
                Some(Fill {
                    paint: Paint::Flat(c),
                    alpha: 1.0
                }),
                "{que}"
            ),
            None => assert_eq!(style.fill, None, "{que}"),
        }
        match borde {
            Some(c) => {
                assert_eq!(style.stroke, c, "{que}");
                assert!(style.width > 0.0, "{que}: a border of width 0");
                assert!(casi(style.alpha, 1.0, 0.0), "{que}: a translucent border");
            }
            None => assert_eq!(style.width.to_bits(), 0.0_f64.to_bits(), "{que}"),
        }
    }
}

#[test]
fn a_background_s_path_spans_its_box() {
    for radio in [0.0, 14.0, 41.5] {
        let prims = dibujar(&[fondo_pieza(radio, Some(token("monito-marino")), None)]);
        let c = caja(&prims);
        assert!(c.es(400.0, 1200.0, 280.0, 83.0), "radius {radio}: {c:?}");
    }
}

#[test]
fn a_rounded_background_rounds_its_corners() {
    let tiene_curva = |radio| {
        let prims = dibujar(&[fondo_pieza(radio, Some(token("monito-marino")), None)]);
        prims.iter().any(|p| match p {
            Prim2::Path { subpaths, .. } => subpaths
                .iter()
                .any(|s| s.segs.iter().any(|g| matches!(g, Seg::Cubic(..)))),
            _ => false,
        })
    };
    assert!(tiene_curva(41.5), "a pill without round ends");
    assert!(tiene_curva(14.0), "a card without round corners");
}

#[test]
fn drawing_a_hand_built_piece_of_any_size_never_panics() {
    let raras = [
        Pieza::Barra {
            x_px: 100.0,
            y_px: 1300.0,
            ancho_px: 1.0,
            llena: 0.5,
            paso: Some(2),
            fuera_de_escala: false,
        },
        Pieza::Barra {
            x_px: 100.0,
            y_px: 1300.0,
            ancho_px: -50.0,
            llena: 2.0,
            paso: None,
            fuera_de_escala: true,
        },
        Pieza::Fondo {
            x_px: 100.0,
            y_px: 1300.0,
            ancho_px: -20.0,
            alto_px: 10.0,
            radio_px: 5.0,
            relleno: Some(token("monito-marino")),
            borde: None,
        },
        Pieza::Fondo {
            x_px: 100.0,
            y_px: 1300.0,
            ancho_px: 40.0,
            alto_px: -10.0,
            radio_px: -3.0,
            relleno: None,
            borde: Some(token("monito-dial-apagado")),
        },
    ];
    for p in &raras {
        let _ = dibujar(std::slice::from_ref(p));
    }
}
