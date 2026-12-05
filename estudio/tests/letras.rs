//! SPEC-0069 §2.10 «Letters», slice 69-f1 — `letras::texto` draws text as
//! filled glyph outlines from the three embedded faces (Saira 400, Saira
//! Condensed 800, `JetBrains Mono` 500): one `Prim2::Path` per glyph with ink,
//! filled in the colour by the nonzero rule, no stroke; `pt` phone points
//! tall (em = pt · `reparto::PX_POR_PT` px), the baseline anchored at `en`
//! (image units, y up) and aligned on it. `ancho` is the run's advance,
//! image units. Equal inputs give equal outlines (R-0069 AC3, AC21).
//! `con_unidad` joins a number and its unit with U+202F, brand/notation.md's
//! narrow no-break space (AC21).

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

use estudio::letras::{ancho, con_unidad, miles, texto, Cara};
use estudio::reparto::{ESCALA, PX_POR_PT};
use motoreel::{Align, Paint, Prim2, Pt2, Rgb, Seg, Style, Subpath};

/// The three faces.
const CARAS: [Cara; 3] = [Cara::Saira, Cara::SairaCondensada, Cara::Mono];

/// `monito-blanco`, the labels' colour.
const BLANCO: Rgb = Rgb {
    r: 246,
    g: 248,
    b: 255,
};

/// Read text's size, pt (README: «lo que se lee mide al menos 16 pt»).
const PT: f64 = 16.0;

/// An anchor off the origin, so a run drawn at the origin cannot pass.
const EN: Pt2 = Pt2 { x: 0.13, y: -0.27 };

/// Spanish letters and the notation's signs every face must draw: accents,
/// ñ, ü, the opening marks, the guillemets, the middle dot of «N·m» and
/// U+2212, the minus sign brand/notation.md requires.
const ESPANOL: &str = "áéíóúñüÁÉÍÓÚÑÜ¿¡«»·−";

/// The narrow no-break space (U+202F).
const FINO: char = '\u{202F}';

/// `pt`'s em in image units: `pt · PX_POR_PT` px over `ESCALA` px per unit.
fn em(pt: f64) -> f64 {
    pt * PX_POR_PT / ESCALA
}

fn dibujar(s: &str, cara: Cara) -> Vec<Prim2> {
    texto(s, cara, PT, EN, Align::Left, BLANCO)
}

/// Each primitive's subpaths and style; any other primitive fails.
fn caminos(prims: &[Prim2]) -> Vec<(&[Subpath<Pt2>], &Style)> {
    prims
        .iter()
        .map(|p| match p {
            Prim2::Path { subpaths, style } => (subpaths.as_slice(), style),
            otra => panic!("a glyph is a Path, not {otra:?}"),
        })
        .collect()
}

/// The on-curve points of a subpath: its start and every segment's end.
fn sobre_la_curva(s: &Subpath<Pt2>) -> Vec<Pt2> {
    std::iter::once(s.start)
        .chain(s.segs.iter().map(|seg| match *seg {
            Seg::Line(b) | Seg::Cubic(_, _, b) => b,
        }))
        .collect()
}

/// Every control point of every subpath, handles included, in order.
fn puntos(prims: &[Prim2]) -> Vec<Pt2> {
    caminos(prims)
        .into_iter()
        .flat_map(|(subpaths, _)| subpaths.iter())
        .flat_map(|s| {
            std::iter::once(s.start).chain(s.segs.iter().flat_map(|seg| match *seg {
                Seg::Line(b) => vec![b],
                Seg::Cubic(h1, h2, b) => vec![h1, h2, b],
            }))
        })
        .collect()
}

/// Every on-curve point of every subpath.
fn puntos_sobre_la_curva(prims: &[Prim2]) -> Vec<Pt2> {
    caminos(prims)
        .into_iter()
        .flat_map(|(subpaths, _)| subpaths.iter())
        .flat_map(sobre_la_curva)
        .collect()
}

/// The shape of a run: per path, per subpath, which segments are cubic.
fn estructura(prims: &[Prim2]) -> Vec<Vec<Vec<bool>>> {
    caminos(prims)
        .into_iter()
        .map(|(subpaths, _)| {
            subpaths
                .iter()
                .map(|s| s.segs.iter().map(|g| matches!(g, Seg::Cubic(..))).collect())
                .collect()
        })
        .collect()
}

/// `b` is `a` moved by `(dx, dy)`: the same structure, every control point
/// shifted, within `tol`.
fn assert_movido(a: &[Prim2], b: &[Prim2], dx: f64, dy: f64, tol: f64) {
    assert_eq!(estructura(a), estructura(b), "same glyphs, same pieces");
    for (p, q) in puntos(a).iter().zip(puntos(b).iter()) {
        assert!(
            (p.x + dx - q.x).abs() < tol && (p.y + dy - q.y).abs() < tol,
            "{p:?} moved by ({dx}, {dy}) is not {q:?}"
        );
    }
}

/// The lowest and highest on-curve y of a run.
fn alto(prims: &[Prim2]) -> (f64, f64) {
    puntos_sobre_la_curva(prims)
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p.y), hi.max(p.y))
        })
}

/// The leftmost and rightmost on-curve x of a run.
fn ancho_dibujado(prims: &[Prim2]) -> (f64, f64) {
    puntos_sobre_la_curva(prims)
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p.x), hi.max(p.x))
        })
}

/// Twice the signed area of the polygon through a subpath's on-curve
/// points (shoelace): its sign is the subpath's winding.
fn area_con_signo(s: &Subpath<Pt2>) -> f64 {
    let p = sobre_la_curva(s);
    p.iter()
        .zip(p.iter().cycle().skip(1))
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum()
}

// ---------------------------------------------------------------- texto --

#[test]
fn equal_strings_give_equal_outlines() {
    for cara in CARAS {
        let s = "MOMENTO EN LA RODILLA: 242\u{202F}N·m";
        let a = dibujar(s, cara);
        assert!(!a.is_empty(), "{cara:?} draws");
        assert_eq!(a, dibujar(s, cara), "{cara:?}");
        assert_eq!(format!("{a:?}"), format!("{:?}", dibujar(s, cara)));
    }
}

#[test]
fn every_coordinate_is_finite() {
    for cara in CARAS {
        for p in puntos(&dibujar("Glúteo ¿y cuádriceps?", cara)) {
            assert!(p.x.is_finite() && p.y.is_finite(), "{cara:?}: {p:?}");
        }
    }
}

#[test]
fn every_primitive_is_a_filled_path_in_the_colour_without_a_stroke() {
    let naranja = Rgb {
        r: 255,
        g: 138,
        b: 31,
    };
    for cara in CARAS {
        for color in [BLANCO, naranja] {
            let prims = texto("Rodilla 0,85", cara, PT, EN, Align::Center, color);
            assert!(!prims.is_empty());
            for (_, style) in caminos(&prims) {
                let fill = style.fill.expect("a glyph is filled");
                assert_eq!(fill.paint, Paint::Flat(color), "{cara:?}");
                assert_eq!(fill.alpha.to_bits(), 1.0_f64.to_bits(), "opaque");
                assert_eq!(style.width.to_bits(), 0.0_f64.to_bits(), "no stroke");
            }
        }
    }
}

#[test]
fn there_is_one_path_per_glyph_with_ink() {
    for cara in CARAS {
        assert_eq!(dibujar("Hola", cara).len(), 4, "{cara:?}");
        assert_eq!(
            dibujar("a b", cara).len(),
            2,
            "{cara:?}: a space has no ink"
        );
        assert_eq!(dibujar("N·m", cara).len(), 3, "{cara:?}");
    }
}

#[test]
fn every_subpath_has_segments() {
    for cara in CARAS {
        for (subpaths, _) in caminos(&dibujar("Isquiotibiales 8", cara)) {
            assert!(!subpaths.is_empty(), "{cara:?}: a path has a subpath");
            for s in subpaths {
                assert!(!s.segs.is_empty(), "{cara:?}: motoreel's invariant");
            }
        }
    }
}

#[test]
fn spanish_letters_and_the_notation_s_signs_draw_in_every_face() {
    for cara in CARAS {
        for c in ESPANOL.chars() {
            assert_eq!(
                dibujar(&c.to_string(), cara).len(),
                1,
                "{cara:?} draws «{c}» ({:04X})",
                u32::from(c)
            );
        }
        let frase = "¡Cómo se calcula! «Pequeño» pingüino · −12";
        let con_tinta = frase.chars().filter(|c| !c.is_whitespace()).count();
        assert_eq!(dibujar(frase, cara).len(), con_tinta, "{cara:?}");
    }
}

#[test]
fn the_narrow_no_break_space_draws_nothing() {
    // None of the three fonts maps U+202F: their missing glyph has ink, and
    // a box between a number and its unit is the defect this catches.
    for cara in CARAS {
        assert!(dibujar(&FINO.to_string(), cara).is_empty(), "{cara:?}");
        assert_eq!(dibujar("1\u{202F}2", cara).len(), 2, "{cara:?}");
    }
}

#[test]
fn the_narrow_no_break_space_takes_room_no_wider_than_a_word_space() {
    for cara in CARAS {
        let fino = ancho(&FINO.to_string(), cara, PT);
        let palabra = ancho(" ", cara, PT);
        assert!(fino > 0.0, "{cara:?}: U+202F separates");
        assert!(
            fino <= palabra + 1e-12,
            "{cara:?}: U+202F {fino} is wider than a space {palabra}"
        );
        assert!(ancho("1\u{202F}2", cara, PT) > ancho("12", cara, PT));
    }
}

#[test]
fn a_space_draws_nothing_but_advances() {
    for cara in CARAS {
        assert!(dibujar("   ", cara).is_empty(), "{cara:?}");
        assert!(ancho("   ", cara, PT) > 0.0, "{cara:?}");
    }
}

#[test]
fn the_empty_string_draws_nothing_and_is_zero_wide() {
    for cara in CARAS {
        for alinea in [Align::Left, Align::Center, Align::Right] {
            assert!(texto("", cara, PT, EN, alinea, BLANCO).is_empty());
        }
        assert_eq!(ancho("", cara, PT).to_bits(), 0.0_f64.to_bits(), "{cara:?}");
    }
}

#[test]
fn the_three_faces_differ() {
    let s = "Rodilla";
    let dibujos: Vec<_> = CARAS.iter().map(|&c| dibujar(s, c)).collect();
    let anchos: Vec<_> = CARAS.iter().map(|&c| ancho(s, c, PT)).collect();
    for i in 0..CARAS.len() {
        for j in i + 1..CARAS.len() {
            assert_ne!(dibujos[i], dibujos[j], "{:?} vs {:?}", CARAS[i], CARAS[j]);
            assert!(
                (anchos[i] - anchos[j]).abs() > 1e-6,
                "{:?} vs {:?}",
                CARAS[i],
                CARAS[j]
            );
        }
    }
}

#[test]
fn an_o_keeps_its_counter_by_opposite_winding() {
    // The nonzero rule fills a counter that winds like its outer contour.
    let mut casos: Vec<(Cara, &str)> = CARAS.iter().map(|&c| (c, "o")).collect();
    // JetBrains Mono's zero carries a third contour, its inner mark.
    casos.extend([(Cara::Saira, "0"), (Cara::SairaCondensada, "0")]);
    for (cara, s) in casos {
        let prims = dibujar(s, cara);
        let caminos = caminos(&prims);
        assert_eq!(caminos.len(), 1, "{cara:?} «{s}»");
        let subpaths = caminos[0].0;
        assert_eq!(subpaths.len(), 2, "{cara:?} «{s}»: outer and counter");
        let (a, b) = (area_con_signo(&subpaths[0]), area_con_signo(&subpaths[1]));
        assert!(a * b < 0.0, "{cara:?} «{s}»: windings {a} and {b}");
    }
}

// -------------------------------------------------------- the baseline --

#[test]
fn an_x_sits_on_the_baseline_and_rises_above_it() {
    for cara in CARAS {
        for pt in [PT, 32.0] {
            let (lo, hi) = alto(&texto("x", cara, pt, EN, Align::Left, BLANCO));
            assert!((lo - EN.y).abs() < 0.01 * em(pt), "{cara:?} {pt}: {lo}");
            // y is up: an x-height is about half an em above the baseline.
            assert!(hi > EN.y + 0.4 * em(pt), "{cara:?} {pt}: {hi}");
            assert!(hi < EN.y + 0.7 * em(pt), "{cara:?} {pt}: {hi}");
        }
    }
}

#[test]
fn a_p_descends_below_the_baseline() {
    for cara in CARAS {
        let (lo, _) = alto(&dibujar("p", cara));
        assert!(lo < EN.y - 0.15 * em(PT), "{cara:?}: {lo}");
    }
}

// ----------------------------------------------------- size and anchor --

#[test]
fn the_em_is_pt_times_px_por_pt_pixels() {
    // JetBrains Mono's cell is 600 of its 1000 units per em.
    for pt in [PT, 14.5, 44.0] {
        let celda = ancho("M", Cara::Mono, pt);
        assert!((celda - 0.6 * em(pt)).abs() < 1e-12, "{pt} pt: {celda}");
        assert!((ancho("iiii", Cara::Mono, pt) - 4.0 * celda).abs() < 1e-12);
    }
}

#[test]
fn the_outlines_scale_with_pt_about_the_anchor() {
    for cara in CARAS {
        let chico = texto("Hx", cara, PT, EN, Align::Left, BLANCO);
        let grande = texto("Hx", cara, 2.0 * PT, EN, Align::Left, BLANCO);
        assert_eq!(estructura(&chico), estructura(&grande), "{cara:?}");
        for (p, q) in puntos(&chico).iter().zip(puntos(&grande).iter()) {
            let doble = Pt2 {
                x: EN.x + 2.0 * (p.x - EN.x),
                y: EN.y + 2.0 * (p.y - EN.y),
            };
            assert!(
                (doble.x - q.x).abs() < 1e-12 && (doble.y - q.y).abs() < 1e-12,
                "{cara:?}: {doble:?} vs {q:?}"
            );
        }
    }
}

#[test]
fn the_anchor_moves_the_outlines_rigidly() {
    let origen = Pt2 { x: 0.0, y: 0.0 };
    for cara in CARAS {
        for alinea in [Align::Left, Align::Center, Align::Right] {
            let a = texto("Cadera 1.33", cara, PT, origen, alinea, BLANCO);
            let b = texto("Cadera 1.33", cara, PT, EN, alinea, BLANCO);
            assert_movido(&a, &b, EN.x, EN.y, 1e-12);
        }
    }
}

#[test]
fn left_aligned_text_starts_at_the_anchor_and_spans_ancho() {
    for cara in CARAS {
        let s = "Hola";
        let w = ancho(s, cara, PT);
        let (izq, der) = ancho_dibujado(&dibujar(s, cara));
        // A side bearing is a small fraction of the em (Saira's «H»: 0.1).
        let holgura = 0.15 * em(PT);
        assert!(izq >= EN.x && izq < EN.x + holgura, "{cara:?}: {izq}");
        assert!(
            der <= EN.x + w && der > EN.x + w - holgura,
            "{cara:?}: {der}"
        );
    }
}

#[test]
fn center_and_right_shift_by_half_and_whole_ancho() {
    for cara in CARAS {
        let s = "Trabajo 1.2\u{202F}kJ";
        let w = ancho(s, cara, PT);
        let izq = texto(s, cara, PT, EN, Align::Left, BLANCO);
        let centro = texto(s, cara, PT, EN, Align::Center, BLANCO);
        let der = texto(s, cara, PT, EN, Align::Right, BLANCO);
        assert_movido(&izq, &centro, -w / 2.0, 0.0, 1e-12);
        assert_movido(&izq, &der, -w, 0.0, 1e-12);
    }
}

// ---------------------------------------------------------------- ancho --

#[test]
fn ancho_grows_with_the_string() {
    for cara in CARAS {
        let s = "Momento en la rodilla";
        let mut antes = 0.0;
        for (i, _) in s.char_indices().skip(1) {
            let w = ancho(&s[..i], cara, PT);
            assert!(w > antes, "{cara:?}: «{}»", &s[..i]);
            antes = w;
        }
        assert!(ancho(s, cara, PT) > antes, "{cara:?}");
    }
}

#[test]
fn ancho_is_linear_in_pt() {
    for cara in CARAS {
        let s = "Glúteo 242\u{202F}N·m";
        let uno = ancho(s, cara, 1.0);
        assert!(uno > 0.0);
        for pt in [14.5, PT, 15.2, 44.0] {
            let w = ancho(s, cara, pt);
            assert!((w - pt * uno).abs() < 1e-12, "{cara:?} {pt}: {w}");
        }
    }
}

#[test]
fn the_drawn_ink_fits_within_ancho_in_every_alignment() {
    for cara in CARAS {
        let s = "Escala";
        let w = ancho(s, cara, PT);
        for alinea in [Align::Left, Align::Center, Align::Right] {
            let (izq, der) = ancho_dibujado(&texto(s, cara, PT, EN, alinea, BLANCO));
            assert!(der - izq <= w, "{cara:?} {alinea:?}");
        }
    }
}

// ----------------------------------------------------------- con_unidad --

#[test]
fn con_unidad_joins_a_number_and_its_unit_with_a_narrow_no_break_space() {
    assert_eq!(con_unidad("242", "N·m"), "242\u{202F}N·m");
    assert_eq!(con_unidad("242", "N·m").matches(FINO).count(), 1);
}

#[test]
fn con_unidad_uses_neither_a_plain_nor_a_no_break_space() {
    let s = con_unidad("850", "N·m");
    assert!(!s.contains(' '), "U+0020 breaks the line between them");
    assert!(
        !s.contains('\u{00A0}'),
        "U+00A0 is not the notation's space"
    );
    assert_ne!(s, "850 N·m");
    assert_ne!(s, "850N·m");
}

#[test]
fn con_unidad_keeps_a_sign_and_decimals_as_given() {
    // brand/notation.md: the minus sign is U+2212, and digit groups are
    // themselves split by U+202F; the number passes through untouched.
    for (numero, unidad) in [
        ("−12.5", "kg"),
        ("+0,85", "m"),
        ("-3", "N·m"),
        ("2\u{202F}650", "m"),
        ("0.000", "J"),
    ] {
        let s = con_unidad(numero, unidad);
        assert_eq!(s, format!("{numero}\u{202F}{unidad}"));
        assert!(s.starts_with(numero) && s.ends_with(unidad), "{s}");
    }
}

#[test]
fn a_number_with_its_unit_draws_without_a_box_between_them() {
    for cara in CARAS {
        let prims = dibujar(&con_unidad("242", "N·m"), cara);
        assert_eq!(prims.len(), 6, "{cara:?}: 2, 4, 2, N, ·, m");
    }
}

// ---------------------------------------------------------------- miles --

#[test]
fn miles_groups_digits_by_three_with_u_202f() {
    // brand/notation.md: U+202F also between digit groups («2 650 m»).
    assert_eq!(miles(2650), "2\u{202F}650");
    assert_eq!(miles(1000), "1\u{202F}000");
    assert_eq!(miles(1_234_567), "1\u{202F}234\u{202F}567");
}

#[test]
fn miles_leaves_numbers_below_a_thousand_alone() {
    assert_eq!(miles(0), "0");
    assert_eq!(miles(7), "7");
    assert_eq!(miles(999), "999");
}

#[test]
fn miles_never_groups_with_a_comma_a_point_or_a_plain_space() {
    let s = miles(12_345);
    assert_eq!(s, "12\u{202F}345");
    assert!(
        !s.contains(',') && !s.contains('.') && !s.contains(' '),
        "{s:?}"
    );
}
