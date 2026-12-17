//! SPEC-0069 §2.4 (the touch, picking the figure), slice 69-g2a — a tap on
//! the app's canvas to its action (R-0069 AC4).
//!
//! - The figure is picked by colour: a pick map's surfaces are the drawn
//!   frame's figure paths, in order, each with its group or none.
//! - Seen from the back and from the front, standing and squatting, the
//!   groups the camera faces are picked, in their anatomical order and
//!   dominating their opposites (a limb's sides show a little of them), and a
//!   tap at a picked point opens that group's card; off the figure, none.
//! - Top down: the sheet and the card take their taps, their close buttons
//!   close them; a row opens its joint's coloured group; the legend opens
//!   «Cómo se calcula»; a miss closes the card.
//! - A tap on the figure does nothing on `Piel` or `RayosX` (owner,
//!   2026-12-17) nor in a reel; the pill changes once a card has opened.
//! - A non-finite tap is refused.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;
#[allow(dead_code)]
mod servido;

use std::collections::BTreeMap;

use estudio::reparto::{tam_px, y_px, BOTON_PT, FIGURA_X, FIGURA_Y, LIENZO_APP};
use estudio::tablero::{self, Pieza};
use estudio::toque::{self, Blanco};
use estudio::{
    aplicar, cuadro, textos, transicion, Accion, Capa, ErrorAccion, Estado, Grupo, Modo,
};
use motoreel::Prim2;

use servido::{abrir, completa, hacer, servir};

/// The instant every tap lands at: long after every animation.
const T: f64 = 10.0;
/// The grid the figure is sampled on, px.
const PASO_PX: f64 = 10.0;
/// The margins, pt.
const MARGEN_PT: f64 = 34.0;

// ---------------------------------------------------------------- helpers --

/// The served squat at 100 kg, turned to `grados` (0° the front, 180° the
/// back), at depth `k`, in `capa` of `modo`.
fn estado_en(grados: f64, k: f64, capa: Capa, modo: Modo) -> Estado {
    let abierto = Estado::nuevo("back_squat", 100.0, modo)
        .expect("the squat opens")
        .0;
    let e = servir(&abierto, completa(100.0), 0.0);
    let e = hacer(&e, Accion::Girar(grados.to_radians() - e.azimut), 0.0);
    let e = hacer(&e, Accion::Profundidad(k), 0.0);
    hacer(&e, Accion::Capa(capa), 0.0)
}

fn musculo(grados: f64, k: f64) -> Estado {
    estado_en(grados, k, Capa::Musculo, Modo::App)
}

/// `accion` at [`T`]; its effects, which a tap never has.
fn tocar(e: &Estado, x: f64, y: f64) -> Estado {
    let (nuevo, efectos) =
        aplicar(e, Accion::Tocar { x_px: x, y_px: y }, T).expect("a finite tap is accepted");
    assert!(efectos.is_empty(), "a tap asks the host for nothing");
    nuevo
}

/// Every grid point of the figure's region the map picks, by group.
fn regiones(e: &Estado) -> BTreeMap<String, Vec<(f64, f64)>> {
    let mapa = toque::mapa(e, T).expect("the muscle layer has a map");
    let mut v: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
    let mut y = FIGURA_Y.0;
    while y < FIGURA_Y.1 {
        let mut x = FIGURA_X.0;
        while x < FIGURA_X.1 {
            if let Some(g) = mapa.grupo_en(x, y) {
                v.entry(format!("{g:?}")).or_default().push((x, y));
            }
            x += PASO_PX;
        }
        y += PASO_PX;
    }
    v
}

/// The mean point of `puntos`.
fn centro(puntos: &[(f64, f64)]) -> (f64, f64) {
    #[allow(clippy::cast_precision_loss)] // a few thousand points
    let n = puntos.len() as f64;
    let (sx, sy) = puntos
        .iter()
        .fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
    (sx / n, sy / n)
}

/// The picked point of `puntos` nearest their mean: inside the region.
fn dentro(puntos: &[(f64, f64)]) -> (f64, f64) {
    let (cx, cy) = centro(puntos);
    *puntos
        .iter()
        .min_by(|a, b| {
            let d = |p: &&(f64, f64)| (p.0 - cx).powi(2) + (p.1 - cy).powi(2);
            d(a).total_cmp(&d(b))
        })
        .expect("a non-empty region")
}

fn grupo(nombre: &str) -> Grupo {
    Grupo::TODOS
        .into_iter()
        .find(|g| format!("{g:?}") == nombre)
        .unwrap_or_else(|| panic!("{nombre} is a group"))
}

/// The close button's centre on a sheet whose top is `arriba_pt`.
fn cruz(arriba_pt: f64) -> (f64, f64) {
    let lado = tam_px(BOTON_PT);
    (
        LIENZO_APP.0 - tam_px(MARGEN_PT) - lado / 2.0,
        y_px(arriba_pt + 22.0) + lado / 2.0,
    )
}

fn caminos(ps: &[Prim2]) -> Vec<&[motoreel::Subpath<motoreel::Pt2>]> {
    ps.iter()
        .filter_map(|p| match p {
            Prim2::Path { subpaths, .. } => Some(subpaths.as_slice()),
            _ => None,
        })
        .collect()
}

// ------------------------------------------------------------- the map --

#[test]
fn the_map_s_surfaces_are_the_drawn_figure_s_paths_in_order() {
    // An orbit, every 30°, at three depths: a motoreel bump that breaks the
    // passes' alignment shows here.
    for (grados, k) in (0..12).flat_map(|i| [0.0, 0.5, 1.0].map(|k| (f64::from(i) * 30.0, k))) {
        let e = musculo(grados, k);
        let mapa = toque::mapa(&e, T).expect("a map at every angle and depth");
        let dibujado = cuadro(&e, T);
        let dibujados = caminos(&dibujado);
        let superficies: Vec<&[motoreel::Subpath<motoreel::Pt2>]> = mapa
            .superficies()
            .iter()
            .map(|s| s.subpaths.as_slice())
            .collect();
        assert!(!superficies.is_empty());
        assert_eq!(
            dibujados[..superficies.len()],
            superficies[..],
            "{grados}° at {k}: the figure comes first in the frame"
        );
    }
}

#[test]
fn from_the_back_the_glutes_hamstrings_and_calves_are_picked_top_down() {
    for k in [0.0, 0.5] {
        let r = regiones(&musculo(180.0, k));
        for g in ["Gluteo", "Isquiotibiales", "Pantorrilla", "Dorsal"] {
            assert!(
                r.contains_key(g),
                "{k}: {g} not picked from the back: {:?}",
                r.keys()
            );
        }
        let y = |g: &str| centro(&r[g]).1;
        assert!(y("Gluteo") < y("Isquiotibiales"), "{k}");
        assert!(y("Isquiotibiales") < y("Pantorrilla"), "{k}");
        assert!(y("Dorsal") < y("Gluteo"), "{k}");
        // The thigh's sides show some quadriceps; the back's groups dominate.
        let n = |g: &str| r.get(g).map_or(0, Vec::len);
        assert!(n("Isquiotibiales") >= 2 * n("Cuadriceps"), "{k}: {r:?}");
        assert!(n("Dorsal") >= 2 * n("Pectoral"), "{k}");
        assert_eq!(n("Abdomen"), 0, "{k}: the abdomen from the back");
    }
}

#[test]
fn from_the_front_the_chest_abdomen_and_quadriceps_are_picked_top_down() {
    let r = regiones(&musculo(0.0, 0.0));
    for g in ["Cuadriceps", "Abdomen", "Pectoral"] {
        assert!(
            r.contains_key(g),
            "{g} not picked from the front: {:?}",
            r.keys()
        );
    }
    let y = |g: &str| centro(&r[g]).1;
    assert!(y("Pectoral") < y("Abdomen"));
    assert!(y("Abdomen") < y("Cuadriceps"));
    // The hip's and the back's sides show a little; the front dominates.
    let n = |g: &str| r.get(g).map_or(0, Vec::len);
    assert!(n("Cuadriceps") >= 2 * n("Isquiotibiales"));
    assert!(n("Pectoral") >= 2 * n("Dorsal"));
    assert!(n("Cuadriceps") >= 2 * n("Gluteo"));
}

/// Whether a drawn fill carries the load's warm ramp rather than the
/// neutral muscle: the frame's own colouring, which the map never reads.
fn calido(p: &Prim2) -> bool {
    match p {
        Prim2::Path { style, .. } => match style.fill.as_ref().map(|f| &f.paint) {
            Some(motoreel::Paint::Flat(c)) => i32::from(c.r) - i32::from(c.g) > 40,
            _ => false,
        },
        _ => false,
    }
}

#[test]
fn the_map_labels_exactly_the_surfaces_the_frame_colours_by_load() {
    // An oracle the map does not derive from itself: in the squat's muscle
    // frame only the scale's groups (glúteo, cuádriceps) are drawn in the
    // load's ramp, every other surface neutral.
    for grados in [0.0, 125.0, 180.0] {
        let e = musculo(grados, 0.0);
        let mapa = toque::mapa(&e, T).expect("a map");
        let dibujado = cuadro(&e, T);
        let figura = dibujado.iter().filter(|p| matches!(p, Prim2::Path { .. }));
        let mut vistos = 0;
        for (s, p) in mapa.superficies().iter().zip(figura) {
            let escala = matches!(s.grupo, Some(Grupo::Gluteo | Grupo::Cuadriceps));
            assert_eq!(calido(p), escala, "{grados}°: {:?}", s.grupo);
            vistos += usize::from(escala);
        }
        assert!(vistos > 0, "{grados}°: the scale's groups are on screen");
    }
}

#[test]
fn a_tap_inside_a_picked_group_opens_its_card() {
    for grados in [0.0, 180.0, 125.0] {
        let e = musculo(grados, 0.0);
        for (nombre, puntos) in regiones(&e) {
            let (x, y) = dentro(&puntos);
            assert_eq!(
                toque::blanco(&e, T, x, y),
                Blanco::Grupo(grupo(&nombre)),
                "{grados}°"
            );
            assert_eq!(tocar(&e, x, y).tarjeta, Some(grupo(&nombre)), "{grados}°");
        }
    }
}

#[test]
fn off_the_figure_nothing_is_picked() {
    let e = musculo(180.0, 0.0);
    let mapa = toque::mapa(&e, T).expect("a map");
    let medio = f64::midpoint(FIGURA_Y.0, FIGURA_Y.1);
    for (x, y) in [
        (FIGURA_X.0 + 2.0, medio),
        (FIGURA_X.1 - 2.0, medio),
        (FIGURA_X.0 + 2.0, FIGURA_Y.0 + 2.0),
        (-50.0, -50.0),
        (1e9, 1e9),
    ] {
        assert_eq!(mapa.grupo_en(x, y), None, "({x}, {y})");
    }
}

#[test]
fn no_map_outside_the_app_s_muscle_layer_or_before_an_answer() {
    assert!(toque::mapa(&estado_en(180.0, 0.0, Capa::Piel, Modo::App), T).is_none());
    assert!(toque::mapa(&estado_en(180.0, 0.0, Capa::RayosX, Modo::App), T).is_none());
    assert!(toque::mapa(&estado_en(180.0, 0.0, Capa::Musculo, Modo::Reel), T).is_none());
    assert!(toque::mapa(&abrir(), T).is_none());
}

// ------------------------------------------------------- what a tap hits --

#[test]
fn a_row_opens_its_joint_s_coloured_group() {
    let e = musculo(125.0, 0.0);
    for (franja, g) in [
        (estudio::reparto::FILA_CADERA, Grupo::Gluteo),
        (estudio::reparto::FILA_RODILLA, Grupo::Cuadriceps),
    ] {
        let y = y_px(f64::midpoint(franja.desde_pt, franja.hasta_pt));
        assert_eq!(toque::blanco(&e, T, 540.0, y), Blanco::Fila(g));
        assert_eq!(tocar(&e, 540.0, y).tarjeta, Some(g));
    }
}

#[test]
fn the_legend_opens_how_it_is_computed() {
    let e = musculo(125.0, 0.0);
    let f = estudio::reparto::ESCALA_Y_PROCEDENCIA;
    let y = y_px(f64::midpoint(f.desde_pt, f.hasta_pt));
    assert_eq!(toque::blanco(&e, T, 540.0, y), Blanco::Leyenda);
    assert!(tocar(&e, 540.0, y).hoja);
}

#[test]
fn the_card_takes_its_taps_and_its_cross_closes_it() {
    let e = hacer(
        &musculo(125.0, 0.0),
        Accion::Elegir(Some(Grupo::Gluteo)),
        0.0,
    );
    let (x, y) = cruz(578.0);
    assert_eq!(toque::blanco(&e, T, x, y), Blanco::CerrarTarjeta);
    assert_eq!(tocar(&e, x, y).tarjeta, None);
    let sobre = (540.0, y_px(700.0));
    assert_eq!(toque::blanco(&e, T, sobre.0, sobre.1), Blanco::EnTarjeta);
    assert_eq!(tocar(&e, sobre.0, sobre.1), e, "the card takes the tap");
}

#[test]
fn the_sheet_takes_its_taps_and_its_cross_closes_it() {
    let e = hacer(&musculo(180.0, 0.0), Accion::Hoja(true), 0.0);
    let (x, y) = cruz(134.0);
    assert_eq!(toque::blanco(&e, T, x, y), Blanco::CerrarHoja);
    assert!(!tocar(&e, x, y).hoja);
    // Over the figure and over a row: the sheet covers both.
    for (sx, sy) in [(540.0, y_px(300.0)), (540.0, y_px(485.0))] {
        assert_eq!(toque::blanco(&e, T, sx, sy), Blanco::EnHoja);
        assert_eq!(tocar(&e, sx, sy), e);
    }
}

#[test]
fn a_miss_closes_the_card() {
    let e = hacer(
        &musculo(180.0, 0.0),
        Accion::Elegir(Some(Grupo::Gluteo)),
        0.0,
    );
    let medio = f64::midpoint(FIGURA_Y.0, FIGURA_Y.1);
    assert_eq!(toque::blanco(&e, T, 20.0, medio), Blanco::Nada);
    assert_eq!(tocar(&e, 20.0, medio).tarjeta, None);
}

#[test]
fn a_tap_on_the_figure_does_nothing_on_the_skin_or_the_x_ray() {
    let r = regiones(&musculo(180.0, 0.0));
    let (x, y) = dentro(&r["Gluteo"]);
    for capa in [Capa::Piel, Capa::RayosX] {
        let e = estado_en(180.0, 0.0, capa, Modo::App);
        assert_eq!(toque::blanco(&e, T, x, y), Blanco::Nada, "{capa:?}");
        assert_eq!(tocar(&e, x, y), e, "{capa:?}");
    }
}

#[test]
fn a_tap_during_the_x_ray_sweep_hits_no_figure() {
    let r = regiones(&musculo(180.0, 0.0));
    let (x, y) = dentro(&r["Gluteo"]);
    let rayos = estado_en(180.0, 0.0, Capa::RayosX, Modo::App);
    let e = hacer(&rayos, Accion::Capa(Capa::Musculo), T);
    let durante = T + transicion::BARRIDO_S / 2.0;
    assert_eq!(toque::blanco(&e, durante, x, y), Blanco::Nada);
    assert!(toque::mapa(&e, durante).is_none());
}

#[test]
fn a_tap_while_the_skin_opens_lands_on_the_skin() {
    let r = regiones(&musculo(180.0, 0.0));
    let (x, y) = dentro(&r["Gluteo"]);
    let piel = estado_en(180.0, 0.0, Capa::Piel, Modo::App);
    let e = hacer(&piel, Accion::Capa(Capa::Musculo), T);
    // Just after the change the skin still covers the hips.
    assert_eq!(toque::blanco(&e, T + 0.01, x, y), Blanco::Nada);
    // Once it has opened the same point is the glúteo.
    assert_eq!(
        toque::blanco(&e, T + 5.0, x, y),
        Blanco::Grupo(Grupo::Gluteo)
    );
}

#[test]
fn a_row_on_the_skin_opens_no_card() {
    let e = estado_en(125.0, 0.0, Capa::Piel, Modo::App);
    assert_eq!(tocar(&e, 540.0, y_px(485.0)).tarjeta, None);
}

#[test]
fn a_legend_tap_in_a_reel_opens_no_sheet() {
    let e = estado_en(125.0, 0.0, Capa::Musculo, Modo::Reel);
    assert!(!tocar(&e, 540.0, y_px(561.5)).hoja);
}

#[test]
fn a_tap_in_a_reel_does_nothing() {
    let e = estado_en(125.0, 0.0, Capa::Musculo, Modo::Reel);
    let y = y_px(485.0);
    assert_eq!(tocar(&e, 540.0, y), e);
}

#[test]
fn the_pill_says_the_colour_is_not_activation_once_a_card_has_opened() {
    let e = musculo(125.0, 0.0);
    assert!(!e.tocado);
    let pill = |e: &Estado| {
        tablero::piezas(e, T)
            .into_iter()
            .any(|p| matches!(p, Pieza::Texto { ref texto, .. } if texto == textos::PASTILLA_COLOR))
    };
    assert!(!pill(&e));
    let abierta = tocar(&e, 540.0, y_px(485.0));
    assert!(abierta.tocado);
    assert!(pill(&abierta));
    let cerrada = hacer(&abierta, Accion::Elegir(None), 0.0);
    assert!(cerrada.tocado, "it stays");
    assert!(pill(&cerrada));
    let en_la_piel = hacer(&cerrada, Accion::Capa(Capa::Piel), 0.0);
    assert!(!pill(&en_la_piel), "the skin's pill is its own");
}

#[test]
fn a_tap_that_is_not_finite_is_refused() {
    let e = musculo(125.0, 0.0);
    for (x, y) in [
        (f64::NAN, 10.0),
        (10.0, f64::INFINITY),
        (f64::NEG_INFINITY, f64::NAN),
    ] {
        assert!(
            matches!(
                aplicar(&e, Accion::Tocar { x_px: x, y_px: y }, T),
                Err(ErrorAccion::Toque(..))
            ),
            "({x}, {y})"
        );
    }
}
