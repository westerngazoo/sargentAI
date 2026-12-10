//! SPEC-0069 §2.10, slice 69-g1 — camera and layers. The layer changes
//! (`transicion::dibujo`): the skin opening and closing over
//! `APERTURA_PIEL_S`, the sweep to and from `RayosX` over `BARRIDO_S` with
//! its line in `monito-cian`, and each layer's end state past its window,
//! byte for byte as before 69-g1 (R-0069 AC7). The held camera: the opening's
//! first `RETENCION_S`, the closing's last, never a sweep (AC7). The pelvis
//! order at 35°, 55° and 125°, and the shorts off the hands from three
//! quarters front (AC9). The blink strip: every 5° over a full turn, in each
//! layer, at the top, middle and deepest frames (AC8).

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;
mod figura_sola;
#[allow(dead_code)]
mod servido;

use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::thread;

use estudio::camara::{self, envolver, pelvis_encima};
use estudio::colocacion::colocacion;
use estudio::reparto::{px, FIGURA_X, FIGURA_Y, VISTA};
use estudio::tempo::{azimut_en, cuadro_en, APERTURA_PIEL_S, RETENCION_S};
use estudio::transicion::{dibujo, Dibujo, BARRIDO_S};
use estudio::{ajuste, cuadro, grupos, pose, tokens, Accion, Capa, Estado, Respuesta};
use garust::pga::Point;
use motoreel::{FrameSink, Paint, PpmSink, Prim2, Rgb, Seg};
use motoreel_humano::{Capas, Lado};

use figura_sola::figura;
use servido::{abrir, completa, hacer, rechazada, servir};

/// The instant every layer change in these tests starts at.
const EN: f64 = 10.0;

/// The squat, the one exercise drawn so far.
const EJERCICIO: &str = "back_squat";

/// The three layers.
const CAPAS: [Capa; 3] = [Capa::Piel, Capa::Musculo, Capa::RayosX];

/// Every change to or from `RayosX`: the sweep's (from, to).
const BARRIDOS: [(Capa, Capa); 4] = [
    (Capa::Piel, Capa::RayosX),
    (Capa::RayosX, Capa::Piel),
    (Capa::Musculo, Capa::RayosX),
    (Capa::RayosX, Capa::Musculo),
];

/// Every layer change: the skin's two, then the sweeps.
const CAMBIOS: [(Capa, Capa); 6] = [
    (Capa::Piel, Capa::Musculo),
    (Capa::Musculo, Capa::Piel),
    (Capa::Piel, Capa::RayosX),
    (Capa::RayosX, Capa::Piel),
    (Capa::Musculo, Capa::RayosX),
    (Capa::RayosX, Capa::Musculo),
];

fn assert_cerca(got: f64, want: f64, tol: f64, que: &str) {
    assert!((got - want).abs() <= tol, "{que}: want {want}, got {got}");
}

/// The standard squat at 100 kg, computed once.
fn respuesta() -> Respuesta {
    static R: OnceLock<Respuesta> = OnceLock::new();
    R.get_or_init(|| completa(100.0)).clone()
}

/// The squat served at depth `k`, in `capa` since 0 s (on the skin it has
/// never changed layer), facing its initial view.
fn en_capa(capa: Capa, k: f64) -> Estado {
    let e = servir(&abrir(), respuesta(), 0.0);
    let e = hacer(&e, Accion::Profundidad(k), 0.0);
    if capa == Capa::Piel {
        e
    } else {
        hacer(&e, Accion::Capa(capa), 0.0)
    }
}

/// [`en_capa`] `desde`, changed to `hacia` at [`EN`].
fn cambiado(desde: Capa, hacia: Capa, k: f64) -> Estado {
    hacer(&en_capa(desde, k), Accion::Capa(hacia), EN)
}

/// The window of the change from `desde` to `hacia`.
fn ventana(desde: Capa, hacia: Capa) -> f64 {
    if desde == Capa::RayosX || hacia == Capa::RayosX {
        BARRIDO_S
    } else {
        APERTURA_PIEL_S
    }
}

/// The layers `capa` draws for the frame `e` shows at `t`
/// (`grupos::capas_de` of that served frame's moments).
fn capas_de(e: &Estado, capa: Capa, t: f64) -> Capas {
    let r = e.lugar.vigente.as_deref().expect("premise: an answer");
    let i = cuadro_en(e, t).expect("premise: a served frame");
    grupos::capas_de(capa, EJERCICIO, &r.rango.frames[i].moments)
        .unwrap_or_else(|| panic!("premise: {capa:?} draws"))
}

/// `got` is `want`, the skin's level within 1e-9.
fn assert_capas(got: Capas, want: Capas, que: &str) {
    match (got.piel, want.piel) {
        (Some(a), Some(b)) => assert_cerca(a, b, 1e-9, &format!("{que}: the skin's level")),
        (a, b) => assert_eq!(a, b, "{que}: the skin"),
    }
    assert_eq!(
        Capas { piel: None, ..got },
        Capas { piel: None, ..want },
        "{que}: the rest of the layers"
    );
}

/// `d` is one look in `capa` with `capas`.
fn assert_uno(d: Option<Dibujo>, capa: Capa, capas: Capas, que: &str) {
    match d {
        Some(Dibujo::Uno {
            capa: c,
            capas: got,
        }) => {
            assert_eq!(c, capa, "{que}: the layer");
            assert_capas(got, capas, que);
        }
        otro => panic!("{que}: want one look in {capa:?}, got {otro:?}"),
    }
}

/// `d` is the sweep: its line's x, `hacia` on the left, `desde` on the right.
fn barrido(d: Option<Dibujo>, que: &str) -> (f64, (Capa, Capas), (Capa, Capas)) {
    match d {
        Some(Dibujo::Barrido {
            x_px,
            izquierda,
            derecha,
        }) => (x_px, izquierda, derecha),
        otro => panic!("{que}: want the sweep, got {otro:?}"),
    }
}

/// The sweep's line's x at `t` for `e`.
fn x_en(e: &Estado, t: f64, que: &str) -> f64 {
    barrido(dibujo(e, t), que).0
}

/// The instant just before the window that starts at [`EN`] ends.
fn casi_fin(ventana: f64) -> f64 {
    (EN + ventana).next_down()
}

/// The token `nombre` of the palette.
fn token(nombre: &str) -> Rgb {
    tokens::TODOS
        .iter()
        .find(|(n, _)| *n == nombre)
        .map_or_else(|| panic!("«{nombre}» is a palette token"), |&(_, c)| c)
}

// ---------------------------------------------------------------------------
// The constants (SPEC-0069 §2.10)
// ---------------------------------------------------------------------------

#[test]
fn the_skin_opens_in_0_5_s_the_sweep_takes_0_6_s_and_the_camera_holds_0_25_s() {
    assert_cerca(APERTURA_PIEL_S, 0.5, 0.0, "the skin's opening");
    assert_cerca(BARRIDO_S, 0.6, 0.0, "the sweep");
    assert_cerca(RETENCION_S, 0.25, 0.0, "the hold");
}

/// motoreel-humano §7: every skin facet has started to lift at
/// u = 0.14 + 0.4 · 0.86 = 0.484 of the opening; the hold must cover it.
#[test]
fn the_hold_covers_the_instant_every_skin_facet_has_started_to_lift() {
    let todas_empezadas = 0.14 + 0.4 * (1.0 - 0.14);
    assert!(
        RETENCION_S / APERTURA_PIEL_S >= todas_empezadas,
        "hold {RETENCION_S} s of {APERTURA_PIEL_S} s < u = {todas_empezadas}"
    );
}

// ---------------------------------------------------------------------------
// The animation instants (R-0069 AC7)
// ---------------------------------------------------------------------------

#[test]
fn opening_the_skin_peels_it_over_half_a_second() {
    let e = cambiado(Capa::Piel, Capa::Musculo, 0.5);
    for s in [0.0, 0.25, 0.5, 0.75] {
        let t = EN + s * APERTURA_PIEL_S;
        let musculo = capas_de(&e, Capa::Musculo, t);
        assert_uno(
            dibujo(&e, t),
            Capa::Musculo,
            Capas {
                piel: Some(s),
                ..musculo
            },
            &format!("s = {s}"),
        );
    }
    let t = casi_fin(APERTURA_PIEL_S);
    let musculo = capas_de(&e, Capa::Musculo, t);
    assert_uno(
        dibujo(&e, t),
        Capa::Musculo,
        Capas {
            piel: Some(1.0),
            ..musculo
        },
        "s → 1: the skin all but gone",
    );
}

#[test]
fn closing_the_skin_lays_it_back_over_half_a_second() {
    let e = cambiado(Capa::Musculo, Capa::Piel, 0.5);
    for s in [0.0, 0.25, 0.5, 0.75] {
        let t = EN + s * APERTURA_PIEL_S;
        let musculo = capas_de(&e, Capa::Musculo, t);
        assert_uno(
            dibujo(&e, t),
            Capa::Piel,
            Capas {
                piel: Some(1.0 - s),
                ..musculo
            },
            &format!("s = {s}"),
        );
    }
    let t = casi_fin(APERTURA_PIEL_S);
    let musculo = capas_de(&e, Capa::Musculo, t);
    assert_uno(
        dibujo(&e, t),
        Capa::Piel,
        Capas {
            piel: Some(0.0),
            ..musculo
        },
        "s → 1: the skin all but whole",
    );
}

#[test]
fn a_change_to_or_from_x_ray_is_the_sweep_new_layer_on_the_left_old_on_the_right() {
    for (desde, hacia) in BARRIDOS {
        let e = cambiado(desde, hacia, 0.5);
        for t in [EN, EN + 0.5 * BARRIDO_S, casi_fin(BARRIDO_S)] {
            let que = format!("{desde:?} → {hacia:?} at {t}");
            let (_, izquierda, derecha) = barrido(dibujo(&e, t), &que);
            assert_eq!(izquierda.0, hacia, "{que}: the new layer on the left");
            assert_capas(izquierda.1, capas_de(&e, hacia, t), &format!("{que}, left"));
            assert_eq!(derecha.0, desde, "{que}: the old layer on the right");
            assert_capas(derecha.1, capas_de(&e, desde, t), &format!("{que}, right"));
            // The x-ray side is motoreel-humano's own; the skin is never peeled first.
            for (capa, capas) in [izquierda, derecha] {
                match capa {
                    Capa::RayosX => assert_eq!(capas, Capas::RAYOS, "{que}"),
                    Capa::Piel => assert_eq!(capas, Capas::PIEL, "{que}"),
                    Capa::Musculo => assert_eq!(capas.piel, None, "{que}: no skin"),
                }
            }
        }
    }
}

#[test]
fn the_sweep_crosses_the_figure_region_from_its_left_edge_to_its_right() {
    for (desde, hacia) in BARRIDOS {
        let e = cambiado(desde, hacia, 0.5);
        let que = format!("{desde:?} → {hacia:?}");
        assert_cerca(
            x_en(&e, EN, &que),
            FIGURA_X.0,
            1e-9,
            &format!("{que}, s = 0"),
        );
        assert_cerca(
            x_en(&e, EN + 0.5 * BARRIDO_S, &que),
            f64::midpoint(FIGURA_X.0, FIGURA_X.1),
            1e-6,
            &format!("{que}, s = 0.5: the middle"),
        );
        assert_cerca(
            x_en(&e, casi_fin(BARRIDO_S), &que),
            FIGURA_X.1,
            1e-6,
            &format!("{que}, s → 1"),
        );
    }
}

#[test]
fn the_sweep_s_line_only_moves_right_eased_in_and_out() {
    let ancho = FIGURA_X.1 - FIGURA_X.0;
    for (desde, hacia) in BARRIDOS {
        let e = cambiado(desde, hacia, 0.5);
        let que = format!("{desde:?} → {hacia:?}");
        let instantes = (0..20_u32)
            .map(|i| EN + BARRIDO_S * f64::from(i) / 20.0)
            .chain([casi_fin(BARRIDO_S)]);
        let xs: Vec<(f64, f64)> = instantes.map(|t| (t, x_en(&e, t, &que))).collect();
        for w in xs.windows(2) {
            let ((t0, x0), (t1, x1)) = (w[0], w[1]);
            assert!(x1 > x0, "{que}: x {x0} at {t0} then {x1} at {t1}");
        }
        for &(t, x) in &xs {
            assert!(
                (FIGURA_X.0..=FIGURA_X.1).contains(&x),
                "{que}: x {x} at {t} outside the figure region"
            );
        }
        // Eased: slower than linear near both ends.
        let x_s = |s: f64| x_en(&e, EN + s * BARRIDO_S, &que);
        assert!(x_s(0.05) - FIGURA_X.0 < 0.05 * ancho, "{que}: eased in");
        assert!(FIGURA_X.1 - x_s(0.95) < 0.05 * ancho, "{que}: eased out");
    }
}

#[test]
fn past_its_window_a_change_draws_its_layer_s_end_state() {
    for (desde, hacia) in CAMBIOS {
        let e = cambiado(desde, hacia, 0.5);
        for t in [EN + ventana(desde, hacia) + 1e-3, EN + 1.0, EN + 100.0] {
            assert_uno(
                dibujo(&e, t),
                hacia,
                capas_de(&e, hacia, t),
                &format!("{desde:?} → {hacia:?} at {t}"),
            );
        }
    }
}

/// At the window's exact end the layer's end state is drawn, wherever the
/// change happened: `(t − en) / ventana` rounds below 1 for some `en`
/// (architect review of 69-g1, finding 4).
#[test]
fn at_the_window_s_exact_end_the_change_draws_its_layer_s_end_state() {
    for (desde, hacia) in CAMBIOS {
        for en in [3.7, EN, 1234.567] {
            let e = hacer(&en_capa(desde, 0.5), Accion::Capa(hacia), en);
            let t = en + ventana(desde, hacia);
            assert_uno(
                dibujo(&e, t),
                hacia,
                capas_de(&e, hacia, t),
                &format!("{desde:?} → {hacia:?} changed at {en}, drawn at {t}"),
            );
        }
    }
}

#[test]
fn with_no_change_the_layer_draws_its_end_state() {
    let e = en_capa(Capa::Piel, 0.5);
    assert_eq!(e.cambio, None, "premise: never changed");
    for t in [0.0, EN, 1e6] {
        assert_uno(
            dibujo(&e, t),
            Capa::Piel,
            Capas::PIEL,
            &format!("Piel at {t}"),
        );
    }
    for capa in [Capa::Musculo, Capa::RayosX] {
        let e = en_capa(capa, 0.5);
        assert_uno(
            dibujo(&e, EN),
            capa,
            capas_de(&e, capa, EN),
            &format!("{capa:?}"),
        );
    }
    let rayos = en_capa(Capa::RayosX, 1.0);
    assert_uno(dibujo(&rayos, EN), Capa::RayosX, Capas::RAYOS, "RayosX");
}

#[test]
fn without_an_answer_or_with_a_rejected_one_nothing_is_drawn() {
    let sin = abrir();
    let rechazado = servir(&abrir(), rechazada(), 0.0);
    for (que, base) in [("no answer", sin), ("rejected", rechazado)] {
        for capa in CAPAS {
            let e = if capa == Capa::Piel {
                base.clone()
            } else {
                hacer(&base, Accion::Capa(capa), 0.0)
            };
            assert_eq!(dibujo(&e, EN), None, "{que}, {capa:?}");
        }
        for (desde, hacia) in CAMBIOS {
            let e = if desde == Capa::Piel {
                base.clone()
            } else {
                hacer(&base, Accion::Capa(desde), 0.0)
            };
            let e = hacer(&e, Accion::Capa(hacia), EN);
            for s in [0.0, 0.5] {
                let t = EN + s * ventana(desde, hacia);
                assert_eq!(dibujo(&e, t), None, "{que}, {desde:?} → {hacia:?}, s = {s}");
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The end state, byte for byte as before 69-g1 (SPEC-0069 §2.10)
// ---------------------------------------------------------------------------

#[test]
fn past_its_window_the_frame_is_the_one_of_a_state_that_opened_in_that_layer() {
    for (desde, hacia) in CAMBIOS {
        for k in [0.0, 1.0] {
            let t = EN + ventana(desde, hacia) + 1e-3;
            let cambiado = cambiado(desde, hacia, k);
            let quieto = en_capa(hacia, k);
            let que = format!("{desde:?} → {hacia:?}, k = {k}, at {t}");
            assert_eq!(
                azimut_en(&cambiado, t).to_bits(),
                azimut_en(&quieto, t).to_bits(),
                "premise, {que}: the same azimuth"
            );
            let (a, b) = (cuadro(&cambiado, t), cuadro(&quieto, t));
            assert!(!a.is_empty(), "premise, {que}: a frame");
            assert!(
                a == b,
                "{que}: the frame differs from the layer's end state"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// The held camera (R-0069 AC7; SPEC-0069 §2.10)
// ---------------------------------------------------------------------------

#[test]
fn opening_the_skin_holds_the_camera_for_its_first_quarter_second() {
    let e = cambiado(Capa::Piel, Capa::Musculo, 0.0);
    let az = e.azimut;
    let girado = hacer(&e, Accion::Girar(0.3), EN + 0.1);
    assert_eq!(girado.azimut.to_bits(), az.to_bits(), "held");
    assert_cerca(girado.giro_pendiente, 0.3, 1e-12, "pending");
    for t in [EN, EN + 0.1, casi_fin(RETENCION_S)] {
        assert_eq!(
            azimut_en(&girado, t).to_bits(),
            az.to_bits(),
            "drawn held at {t}"
        );
    }
    for t in [EN + RETENCION_S, EN + 0.4, EN + APERTURA_PIEL_S, EN + 5.0] {
        assert_cerca(
            azimut_en(&girado, t),
            envolver(az + 0.3),
            1e-12,
            &format!("shown at {t}"),
        );
    }
    let plegado = hacer(&girado, Accion::MedirTiempo(1.0), EN + RETENCION_S);
    assert_cerca(plegado.azimut, envolver(az + 0.3), 1e-12, "folded");
    assert_eq!(plegado.giro_pendiente.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn after_the_hold_a_turn_applies_at_once_while_the_skin_still_opens() {
    let e = cambiado(Capa::Piel, Capa::Musculo, 0.0);
    let az = e.azimut;
    for t in [EN + RETENCION_S, EN + 0.4, casi_fin(APERTURA_PIEL_S)] {
        let g = hacer(&e, Accion::Girar(0.3), t);
        assert_cerca(
            g.azimut,
            envolver(az + 0.3),
            1e-12,
            &format!("turned at {t}"),
        );
        assert_eq!(g.giro_pendiente.to_bits(), 0.0_f64.to_bits(), "{t}");
        assert_eq!(azimut_en(&g, t).to_bits(), g.azimut.to_bits(), "{t}");
    }
}

#[test]
fn closing_the_skin_holds_the_camera_for_its_last_quarter_second() {
    let e = cambiado(Capa::Musculo, Capa::Piel, 0.0);
    let az = e.azimut;
    for t in [EN, EN + 0.1, casi_fin(APERTURA_PIEL_S - RETENCION_S)] {
        let g = hacer(&e, Accion::Girar(0.3), t);
        assert_cerca(
            g.azimut,
            envolver(az + 0.3),
            1e-12,
            &format!("before the hold, turned at {t}"),
        );
        assert_eq!(g.giro_pendiente.to_bits(), 0.0_f64.to_bits(), "{t}");
    }
    for t in [
        EN + APERTURA_PIEL_S - RETENCION_S,
        EN + 0.4,
        casi_fin(APERTURA_PIEL_S),
    ] {
        let g = hacer(&e, Accion::Girar(0.3), t);
        assert_eq!(g.azimut.to_bits(), az.to_bits(), "held at {t}");
        assert_cerca(g.giro_pendiente, 0.3, 1e-12, &format!("pending at {t}"));
        for dibujado in [t, casi_fin(APERTURA_PIEL_S)] {
            assert_eq!(
                azimut_en(&g, dibujado).to_bits(),
                az.to_bits(),
                "turned at {t}, drawn held at {dibujado}"
            );
        }
        assert_cerca(
            azimut_en(&g, EN + APERTURA_PIEL_S),
            envolver(az + 0.3),
            1e-12,
            &format!("turned at {t}, shown once the skin has closed"),
        );
        let plegado = hacer(&g, Accion::MedirTiempo(1.0), EN + APERTURA_PIEL_S);
        assert_cerca(plegado.azimut, envolver(az + 0.3), 1e-12, "folded");
        assert_eq!(plegado.giro_pendiente.to_bits(), 0.0_f64.to_bits());
    }
}

/// A turn held while the skin opens, then the skin closing again: the turn
/// is never taken back. Before the fix the held turn showed until the
/// closing's hold began, vanished for it, and came back (architect review
/// of 69-g1, finding 1).
#[test]
fn reversing_while_a_turn_is_held_never_turns_the_camera_back() {
    let e = cambiado(Capa::Piel, Capa::Musculo, 0.5);
    let az = e.azimut;
    let girado = hacer(&e, Accion::Girar(0.3), EN + 0.1);
    let vuelto = hacer(&girado, Accion::Capa(Capa::Piel), EN + 0.2);
    let mut t = EN + 0.2;
    while t < EN + 1.2 {
        assert_cerca(
            azimut_en(&vuelto, t),
            envolver(az + 0.3),
            1e-12,
            &format!("the turn shown at {t}"),
        );
        t += 0.01;
    }
}

#[test]
fn a_sweep_never_holds_the_camera() {
    for (desde, hacia) in BARRIDOS {
        let e = cambiado(desde, hacia, 0.0);
        let az = e.azimut;
        for t in [
            EN,
            EN + 0.1,
            EN + RETENCION_S,
            EN + 0.3,
            EN + 0.45,
            casi_fin(BARRIDO_S),
        ] {
            let que = format!("{desde:?} → {hacia:?}, turned at {t}");
            let g = hacer(&e, Accion::Girar(0.3), t);
            assert_cerca(g.azimut, envolver(az + 0.3), 1e-12, &que);
            assert_eq!(g.giro_pendiente.to_bits(), 0.0_f64.to_bits(), "{que}");
            assert_eq!(azimut_en(&g, t).to_bits(), g.azimut.to_bits(), "{que}");
        }
    }
}

// ---------------------------------------------------------------------------
// The sweep's line (SPEC-0069 §2.10: fbf's `linea_barrido`)
// ---------------------------------------------------------------------------

/// A flat-filled path: its index, colour, opacity, and its box in canvas px
/// `(x0, x1, y0, y1)`.
struct Relleno {
    indice: usize,
    color: Rgb,
    alfa: f64,
    caja: (f64, f64, f64, f64),
}

/// Every flat-filled path of `prims`.
fn rellenos(prims: &[Prim2]) -> Vec<Relleno> {
    prims
        .iter()
        .enumerate()
        .filter_map(|(indice, p)| {
            let Prim2::Path { subpaths, style } = p else {
                return None;
            };
            let fill = style.fill?;
            let Paint::Flat(color) = fill.paint else {
                return None;
            };
            let mut puntos = Vec::new();
            for s in subpaths {
                puntos.push(s.start);
                for seg in &s.segs {
                    match seg {
                        Seg::Line(q) => puntos.push(*q),
                        Seg::Cubic(a, b, c) => puntos.extend([*a, *b, *c]),
                    }
                }
            }
            let en_px: Vec<(f64, f64)> = puntos.into_iter().map(px).collect();
            let caja = en_px.iter().fold(
                (
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                ),
                |(x0, x1, y0, y1), &(x, y)| (x0.min(x), x1.max(x), y0.min(y), y1.max(y)),
            );
            Some(Relleno {
                indice,
                color,
                alfa: fill.alpha,
                caja,
            })
        })
        .collect()
}

/// `r` is a band `ancho` px wide centred on `x`, the figure region's height.
fn assert_banda(r: &Relleno, x: f64, ancho: f64, que: &str) {
    let (x0, x1, y0, y1) = r.caja;
    assert_cerca(
        f64::midpoint(x0, x1),
        x,
        0.5,
        &format!("{que}: centred on the line"),
    );
    assert_cerca(x1 - x0, ancho, 0.5, &format!("{que}: its width"));
    assert_cerca(y0, FIGURA_Y.0, 0.5, &format!("{que}: its top"));
    assert_cerca(y1, FIGURA_Y.1, 0.5, &format!("{que}: its bottom"));
}

#[test]
fn during_the_sweep_its_line_is_drawn_over_the_figure_at_the_sweep_s_x() {
    let (cian, blanco) = (token("monito-cian"), token("monito-blanco"));
    let alto = FIGURA_Y.1 - FIGURA_Y.0;
    for (desde, hacia) in BARRIDOS {
        let e = cambiado(desde, hacia, 0.5);
        for s in [0.25, 0.5, 0.75] {
            let t = EN + s * BARRIDO_S;
            let que = format!("{desde:?} → {hacia:?}, s = {s}");
            let x = x_en(&e, t, &que);
            let prims = figura(&e, t);
            let todos = rellenos(&prims);

            let mut velos: Vec<&Relleno> = todos.iter().filter(|r| r.color == cian).collect();
            velos.sort_by(|a, b| (a.caja.1 - a.caja.0).total_cmp(&(b.caja.1 - b.caja.0)));
            assert_eq!(velos.len(), 3, "{que}: three monito-cian veils");
            for (v, (ancho, alfa)) in velos.iter().zip([(16.0, 0.35), (40.0, 0.12), (90.0, 0.06)]) {
                assert_banda(v, x, ancho, &format!("{que}, the {ancho} px veil"));
                assert_cerca(
                    v.alfa,
                    alfa,
                    1e-9,
                    &format!("{que}, the {ancho} px veil's opacity"),
                );
            }

            let nucleos: Vec<&Relleno> = todos
                .iter()
                .filter(|r| r.color == blanco && r.caja.3 - r.caja.2 > 0.9 * alto)
                .collect();
            assert_eq!(nucleos.len(), 1, "{que}: one monito-blanco core");
            let nucleo = nucleos[0];
            assert_banda(nucleo, x, 5.0, &format!("{que}, the core"));
            assert_cerca(nucleo.alfa, 1.0, 0.0, &format!("{que}, the core's opacity"));

            let linea: Vec<usize> = velos
                .iter()
                .map(|r| r.indice)
                .chain([nucleo.indice])
                .collect();
            let primera = *linea.iter().min().expect("the line's primitives");
            let resto_max = (0..prims.len())
                .filter(|i| !linea.contains(i))
                .max()
                .expect("premise: a figure under the line");
            assert!(
                primera > resto_max,
                "{que}: the line is drawn over the figure (line from {primera}, figure to {resto_max})"
            );
            assert!(
                velos.iter().all(|v| v.indice < nucleo.indice),
                "{que}: the core over its veils"
            );
        }
    }
}

/// The flat `monito-cian` fills in the whole frame for `e` at `t`.
fn cian_en(e: &Estado, t: f64) -> usize {
    let cian = token("monito-cian");
    rellenos(&cuadro(e, t))
        .iter()
        .filter(|r| r.color == cian)
        .count()
}

/// Mid-sweep, away from the line, each side is its layer's own image: the
/// new layer left of the line, the old one right of it (architect review
/// of 69-g1, finding 5). Rasterized at half the canvas; the band of ±50
/// canvas px around the line (its veils, the halves' overlap) is left out.
#[test]
fn mid_sweep_each_side_of_the_line_is_its_own_layer_s_image() {
    const RASTER: (u32, u32) = (540, 960);
    let ancho = RASTER.0;
    for (desde, hacia) in BARRIDOS {
        let e = cambiado(desde, hacia, 0.5);
        let t = EN + BARRIDO_S / 2.0;
        let (x_px, _, _) = barrido(dibujo(&e, t), "mid-sweep");
        let cuadros = [
            figura(&e, t),
            figura(&en_capa(hacia, 0.5), t),
            figura(&en_capa(desde, 0.5), t),
        ];
        let [mezcla, nueva, vieja] = <[Vec<u8>; 3]>::try_from(rasterizar(
            &format!("lados-{desde:?}-{hacia:?}"),
            RASTER,
            &cuadros,
        ))
        .expect("three frames");
        let (mut izquierda, mut derecha, mut figura_vista) = (0_u32, 0_u32, 0_u32);
        for (i, ((m, n), v)) in mezcla
            .chunks_exact(3)
            .zip(nueva.chunks_exact(3))
            .zip(vieja.chunks_exact(3))
            .enumerate()
        {
            let columna = u32::try_from(i).expect("a 540 × 960 raster") % ancho;
            let x = 2.0 * (f64::from(columna) + 0.5);
            if (x - x_px).abs() <= 50.0 {
                continue;
            }
            let esperado = if x < x_px { n } else { v };
            figura_vista += u32::from(esperado != [0, 0, 0]);
            if m != esperado {
                if x < x_px {
                    izquierda += 1;
                } else {
                    derecha += 1;
                }
            }
        }
        assert!(
            figura_vista > 0,
            "premise: {desde:?} → {hacia:?} draws a figure"
        );
        assert_eq!(
            (izquierda, derecha),
            (0, 0),
            "{desde:?} → {hacia:?}: pixels unlike the new layer (left) or the old (right)"
        );
    }
}

#[test]
fn outside_a_sweep_no_line_is_drawn() {
    for capa in CAPAS {
        let e = en_capa(capa, 0.5);
        assert!(!cuadro(&e, EN).is_empty(), "premise, {capa:?}: a frame");
        assert_eq!(cian_en(&e, EN), 0, "{capa:?}, no change running");
    }
    for (desde, hacia) in [(Capa::Piel, Capa::Musculo), (Capa::Musculo, Capa::Piel)] {
        let e = cambiado(desde, hacia, 0.5);
        for s in [0.0, 0.5] {
            let t = EN + s * APERTURA_PIEL_S;
            assert_eq!(
                cian_en(&e, t),
                0,
                "{desde:?} → {hacia:?}, s = {s}: the skin, no sweep"
            );
        }
    }
    for (desde, hacia) in BARRIDOS {
        let e = cambiado(desde, hacia, 0.5);
        let t = EN + BARRIDO_S + 1e-3;
        assert_eq!(cian_en(&e, t), 0, "{desde:?} → {hacia:?}: past the sweep");
    }
}

// ---------------------------------------------------------------------------
// The pelvis order (R-0069 AC9)
// ---------------------------------------------------------------------------

#[test]
fn the_pelvis_is_over_the_torso_at_125_degrees_not_at_35_or_55() {
    for (g, encima) in [(35.0_f64, false), (55.0, false), (125.0, true)] {
        assert_eq!(pelvis_encima(g.to_radians()), encima, "{g}°");
    }
}

/// The frame's pixels, RGB, row-major, rasterized by motoreel's `PpmSink`
/// at `raster` over `VISTA` on black, one per entry of `cuadros`.
fn rasterizar(nombre: &str, raster: (u32, u32), cuadros: &[Vec<Prim2>]) -> Vec<Vec<u8>> {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("estudio-69g1-{}-{nombre}", std::process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("a stale test directory is removed");
    }
    let mut sink = PpmSink::with_view(&dir, raster, VISTA).expect("a PPM sink");
    let cabecera = format!("P6\n{} {}\n255\n", raster.0, raster.1).into_bytes();
    let pixeles = cuadros
        .iter()
        .enumerate()
        .map(|(i, prims)| {
            sink.frame(i, prims).expect("the frame is written");
            let bytes = fs::read(dir.join(format!("frame_{i:05}.ppm"))).expect("read back");
            assert!(bytes.starts_with(&cabecera), "a {raster:?} PPM");
            bytes[cabecera.len()..].to_vec()
        })
        .collect();
    fs::remove_dir_all(&dir).expect("the test directory is removed");
    pixeles
}

/// From three quarters front (35°) the shorts must not cover the hands
/// (R-0069 AC9). The check is on the painted image: at each depth, the
/// figure alone is rasterized at the canvas's full 1080 × 1920 px (a hand
/// is a few px at 270 × 480), and around each hand's grip, projected by
/// the scene's own camera, no pixel is a shorts tone while some are skin.
///
/// Where the figure lands on the canvas is `colocacion`'s placement, public
/// since 69-f3: the camera at its scale `px_por_m`, and the orbit's centre
/// (the image origin) at `Colocacion::centro_px`. If the drawing drifts from
/// that placement, the grip lands off the hand and the premise "skin around
/// the grip" fails loudly instead of passing on empty background.
///
/// In the squat the hands hold the bar at the shoulders, far from the
/// shorts: this passes with either pelvis order, so it guards AC9's outcome
/// here, not `pelvis_encima`'s wiring. It binds once an exercise with the
/// hands near the hip is drawn (SPEC-0069 §2.10).
#[test]
fn from_three_quarters_front_the_shorts_do_not_cover_the_hands() {
    const RADIO_PX: i32 = 12;
    let corto = ["monito-short-sombra", "monito-short", "monito-short-luz"].map(token);
    let piel = ["monito-azul-sombra", "monito-azul", "monito-azul-luz"].map(token);
    let servida = respuesta();
    let rango = &servida.rango;
    let cadera = rango.frames[0]
        .points
        .iter()
        .find(|punto| punto.name == "hip")
        .expect("premise: a served hip");
    let centro = [0.0, cadera.at.y, cadera.at.x];
    let ajuste = ajuste::ajuste(rango).expect("premise: the standard body fits");
    let col = colocacion(rango).expect("premise: the standard body is placed");
    let (cx, cy) = col.centro_px(centro);

    let mut estados = Vec::new();
    for k in [0.0, 0.5, 1.0] {
        let estado = hacer(
            &en_capa(Capa::Piel, k),
            Accion::Girar((35.0_f64 - 125.0).to_radians()),
            EN,
        );
        let az = azimut_en(&estado, EN);
        assert_cerca(az.to_degrees(), 35.0, 1e-9, "premise: 35°");
        assert!(
            !pelvis_encima(az),
            "premise: the pelvis under the torso at 35°"
        );
        estados.push((k, estado, az));
    }
    let cuadros: Vec<Vec<Prim2>> = estados
        .iter()
        .map(|(_, estado, _)| figura(estado, EN))
        .collect();
    let rasters = rasterizar("manos", (1080, 1920), &cuadros);

    for ((k, estado, az), pix) in estados.iter().zip(&rasters) {
        let i = cuadro_en(estado, EN).expect("premise: a served frame");
        let sagital = pose::posada(rango, &ajuste, i, pelvis_encima(*az)).expect("premise: posed");
        let cam = camara::camara(centro, *az, col.px_por_m);
        let vista = cam.pose.inverse();
        for lado in [Lado::Izquierdo, Lado::Derecho] {
            let que = format!("k = {k}, {lado:?} hand");
            let agarre = sagital.agarre(lado);
            let proyectado = cam
                .projection
                .project(&Point::new(agarre[0], agarre[1], agarre[2]).transform(&vista))
                .unwrap_or_else(|| panic!("premise, {que}: in front of the camera"));
            let x = cx + proyectado.x * 600.0;
            let y = cy - proyectado.y * 600.0;
            assert!(
                (0.0..1080.0).contains(&x) && (0.0..1920.0).contains(&y),
                "premise, {que}: the grip at ({x}, {y}) px is on the canvas"
            );
            // On the canvas, checked above: the rounded pixel fits an i32.
            #[allow(clippy::cast_possible_truncation)]
            let (cx, cy) = (x.round() as i32, y.round() as i32);
            let (mut cortos, mut pieles) = (0, 0);
            for dy in -RADIO_PX..=RADIO_PX {
                for dx in -RADIO_PX..=RADIO_PX {
                    let (px_x, px_y) = (cx + dx, cy + dy);
                    if dx * dx + dy * dy > RADIO_PX * RADIO_PX
                        || !(0..1080).contains(&px_x)
                        || !(0..1920).contains(&px_y)
                    {
                        continue;
                    }
                    let o_px = usize::try_from((px_y * 1080 + px_x) * 3).expect("on the canvas");
                    let color = Rgb {
                        r: pix[o_px],
                        g: pix[o_px + 1],
                        b: pix[o_px + 2],
                    };
                    cortos += usize::from(corto.contains(&color));
                    pieles += usize::from(piel.contains(&color));
                }
            }
            assert!(
                pieles > 0,
                "premise, {que} at ({x:.0}, {y:.0}) px: skin around the grip"
            );
            assert_eq!(
                cortos, 0,
                "{que} at ({x:.0}, {y:.0}) px: {cortos} shorts pixels on the hand"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// The blink strip (R-0069 AC8; SPEC-0069 §2.10)
// ---------------------------------------------------------------------------

/// The strip's step and its frames over a full turn.
const PASO_GRADOS: u32 = 5;
const VUELTA: u32 = 360 / PASO_GRADOS;
/// The strip's raster: the canvas at a quarter of its size.
const RASTER_TIRA: (u32, u32) = (270, 480);

/// A pixel's class: the background, a grey (no hue to speak of), or one of
/// twelve 30° hue sectors. A faceted finish shades a part in bands of one
/// hue, so turning the camera changes a pixel's value far more often than
/// its class; a part that jumps in paint order paints another material,
/// another hue, over it (SPEC-0069 §2.10, the blink strip).
fn clase(pixel: &[u8]) -> u8 {
    let (rojo, verde, azul) = (pixel[0], pixel[1], pixel[2]);
    let (mayor, menor) = (rojo.max(verde).max(azul), rojo.min(verde).min(azul));
    if mayor == 0 {
        return 0;
    }
    let croma = f64::from(mayor - menor);
    if croma < 0.12 * f64::from(mayor) {
        return 1;
    }
    let [r, v, a] = [rojo, verde, azul].map(f64::from);
    // The hue in sixths of a turn (HSV), by which channel is largest.
    let sextos = if mayor == rojo {
        ((v - a) / croma).rem_euclid(6.0)
    } else if mayor == verde {
        (a - r) / croma + 2.0
    } else {
        (r - v) / croma + 4.0
    };
    // In [0, 6): the 30° sector is in [0, 12).
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let sector = (sextos * 2.0) as u8;
    2 + sector.min(11)
}

/// For each frame of a full turn, the share of the figure's pixels (not
/// the background in all three frames) whose class ([`clase`]) differs from
/// the same class in both neighbours: a pixel that changes and changes
/// back. A continuous 5° turn does that only at edges; a part that jumps in
/// paint order for one frame does it over its whole area (architect review
/// of 69-g1, finding 2).
fn transitorios(rasters: &[Vec<u8>]) -> Vec<f64> {
    let n = rasters.len();
    (0..n)
        .map(|i| {
            let (antes, ahora, despues) = (
                &rasters[(i + n - 1) % n],
                &rasters[i],
                &rasters[(i + 1) % n],
            );
            let (mut figura, mut vuelven) = (0_u32, 0_u32);
            for ((a, b), c) in antes
                .chunks_exact(3)
                .zip(ahora.chunks_exact(3))
                .zip(despues.chunks_exact(3))
            {
                if a != [0, 0, 0] || b != [0, 0, 0] || c != [0, 0, 0] {
                    figura += 1;
                    let (ka, kb, kc) = (clase(a), clase(b), clase(c));
                    vuelven += u32::from(ka == kc && kb != ka);
                }
            }
            assert!(figura > 0, "premise: a figure is drawn");
            f64::from(vuelven) / f64::from(figura)
        })
        .collect()
}

/// The frames whose transient share is over [`VECES_MEDIANA`] times the
/// strip's median, and that median.
fn picos(partes: &[f64]) -> (f64, Vec<usize>) {
    let n = partes.len();
    let mut ordenadas = partes.to_vec();
    ordenadas.sort_by(f64::total_cmp);
    let mediana = if n.is_multiple_of(2) {
        f64::midpoint(ordenadas[n / 2 - 1], ordenadas[n / 2])
    } else {
        ordenadas[n / 2]
    };
    let picos = (0..n)
        .filter(|&i| partes[i] > VECES_MEDIANA * mediana)
        .collect();
    (mediana, picos)
}

/// The peak threshold over the median. Measured on the squat's nine clean
/// strips: the median is 0.007–0.009 (skin) and 0.022–0.026 (muscle,
/// x-ray), the largest frame 2.6–3.4 times it (3 failed the skin's clean
/// strip at k = 0).
const VECES_MEDIANA: f64 = 4.0;

/// The failing sectors of `capa`'s strip at depth `k`: a frame every 5° over
/// a full turn from the initial view, each turned by `Accion::Girar` at an
/// instant past every window, the figure alone rasterized at 270 × 480.
fn sectores_que_parpadean(capa: Capa, k: f64) -> Vec<String> {
    let base = en_capa(capa, k);
    let inicial = azimut_en(&base, EN).to_degrees().round();
    let cuadros: Vec<Vec<Prim2>> = (0..VUELTA)
        .map(|i| {
            let giro = f64::from(i * PASO_GRADOS).to_radians();
            figura(&hacer(&base, Accion::Girar(giro), EN), EN)
        })
        .collect();
    let rasters = rasterizar(&format!("tira-{capa:?}-{k}"), RASTER_TIRA, &cuadros);
    let partes = transitorios(&rasters);
    let (mediana, picos) = picos(&partes);
    let grados = |i: usize| {
        let i = u32::try_from(i).expect("72 frames");
        (inicial + f64::from(PASO_GRADOS * i)).rem_euclid(360.0)
    };
    picos
        .into_iter()
        .map(|i| (i, partes[i]))
        .map(|(i, p)| {
            format!(
                "{capa:?}, k = {k}: at {}° {:.1} % of the figure's pixels change and \
                 change back, over {VECES_MEDIANA} × the strip's median {:.1} %",
                grados(i),
                100.0 * p,
                100.0 * mediana
            )
        })
        .collect()
}

#[test]
fn every_5_degrees_over_a_full_turn_no_part_blinks_in_any_layer_or_depth() {
    let casos: Vec<(Capa, f64)> = CAPAS
        .iter()
        .flat_map(|&c| [0.0, 0.5, 1.0].map(|k| (c, k)))
        .collect();
    let fallos: Vec<String> = thread::scope(|s| {
        let hilos: Vec<_> = casos
            .iter()
            .map(|&(capa, k)| s.spawn(move || sectores_que_parpadean(capa, k)))
            .collect();
        hilos
            .into_iter()
            .flat_map(|h| h.join().expect("a strip's thread"))
            .collect()
    });
    assert!(
        fallos.is_empty(),
        "blinking sectors (report to the owner, R-0069 AC8):\n{}",
        fallos.join("\n")
    );
}

/// Twelve frames 5° apart from `base`'s view, frame 6 replaced by
/// `sexto(frame 6)`; the transient shares of the eleven inner frames (the
/// strip is not a full turn: its ends have no true neighbour).
fn tira_con_sexto(
    base: &Estado,
    sexto: impl Fn(Vec<Prim2>) -> Vec<Prim2>,
    nombre: &str,
) -> Vec<f64> {
    let cuadros: Vec<Vec<Prim2>> = (0..12_u32)
        .map(|i| {
            let giro = f64::from(i * PASO_GRADOS).to_radians();
            let prims = figura(&hacer(base, Accion::Girar(giro), EN), EN);
            if i == 6 {
                sexto(prims)
            } else {
                prims
            }
        })
        .collect();
    let partes = transitorios(&rasterizar(nombre, RASTER_TIRA, &cuadros));
    partes[1..11].to_vec()
}

/// The check can fail on the worst blink: one frame painted in another
/// layer's materials.
#[test]
fn the_blink_check_catches_a_frame_painted_in_other_materials() {
    let partes = tira_con_sexto(
        &en_capa(Capa::Musculo, 0.5),
        |_| {
            let giro = f64::from(6 * PASO_GRADOS).to_radians();
            figura(
                &hacer(&en_capa(Capa::Piel, 0.5), Accion::Girar(giro), EN),
                EN,
            )
        },
        "autoprueba-capa",
    );
    let (_, picos) = picos(&partes);
    assert_eq!(
        picos,
        vec![5],
        "frame 6 (index 5 of the inner ten): {partes:?}"
    );
}

/// The check catches a part that jumps in paint order on the skin: a tenth
/// of frame 6's primitives, from 30 % into the paint order, painted last.
/// On the muscle and x-ray layers the same jump stays under the clean
/// strip's own peaks (SPEC-0069 §2.10, the blink strip's limit).
#[test]
fn the_blink_check_catches_a_part_jumping_in_paint_order_on_the_skin() {
    let partes = tira_con_sexto(
        &en_capa(Capa::Piel, 0.5),
        |mut prims| {
            let n = prims.len();
            let desde = n * 3 / 10;
            let tramo: Vec<Prim2> = prims.drain(desde..desde + n / 10).collect();
            prims.extend(tramo);
            prims
        },
        "autoprueba-salto",
    );
    let (_, picos) = picos(&partes);
    assert_eq!(
        picos,
        vec![5],
        "frame 6 (index 5 of the inner ten): {partes:?}"
    );
}
