//! SPEC-0069 §2.13a, slice 69-p — `primlist`: the frame as a little-endian
//! binary list, version 1, the contract the hosts' decoders follow.
//!
//! - Every `Prim2` kind but a gradient round-trips: coordinates, widths,
//!   alphas and sizes come back as the input cast `as f32 as f64`, exactly;
//!   colours, `closed`, `align`, `face` and text exactly.
//! - A real Estudio frame (the 100 kg squat at depth 1) round-trips.
//! - The bytes are §2.13a's, byte by byte: the header (version, `u32` count)
//!   and each kind's record.
//! - A gradient fill is refused naming its primitive; every malformed list
//!   (empty, truncated anywhere, an unknown version, kind, fill, align or
//!   segment tag, text that is not UTF-8, bytes left over, a count larger
//!   than the bytes) is a typed error, never a panic or an abort.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;
#[allow(dead_code)]
mod servido;

use estudio::primlist::{codificar, decodificar, ErrorPrimlist, VERSION};
use estudio::{cuadro, Accion, Capa};
use motoreel::{Align, Fill, Gradient, Paint, Prim2, Pt2, Rgb, Stop, Style, Subpath};

use servido::{abrir, completa, hacer, servir};

/// The instant every frame is drawn at: past every layer's animation.
const T: f64 = 10.0;

/// The header's length: the version and the `u32` count.
const CABECERA: usize = 5;

// -------------------------------------------------------------- helpers --

/// `x` as the list carries it: an `f32`, read back as `f64`.
#[allow(clippy::cast_possible_truncation)]
fn f(x: f64) -> f64 {
    f64::from(x as f32)
}

fn pt(x: f64, y: f64) -> Pt2 {
    Pt2 { x, y }
}

fn pt_f32(p: Pt2) -> Pt2 {
    pt(f(p.x), f(p.y))
}

fn style_f32(s: &Style) -> Style {
    Style {
        stroke: s.stroke,
        width: f(s.width),
        alpha: f(s.alpha),
        fill: s.fill.map(|r| Fill {
            paint: r.paint,
            alpha: f(r.alpha),
        }),
    }
}

/// `p` with every coordinate, width, alpha and size cast through `f32`:
/// what a round trip must give back, exactly.
fn a_f32(p: &Prim2) -> Prim2 {
    match p {
        Prim2::Point { at, style } => Prim2::Point {
            at: pt_f32(*at),
            style: style_f32(style),
        },
        Prim2::Segment { a, b, style } => Prim2::Segment {
            a: pt_f32(*a),
            b: pt_f32(*b),
            style: style_f32(style),
        },
        Prim2::Polyline { points, style } => Prim2::Polyline {
            points: points.iter().map(|q| pt_f32(*q)).collect(),
            style: style_f32(style),
        },
        Prim2::Edges { segments, style } => Prim2::Edges {
            segments: segments
                .iter()
                .map(|(a, b)| (pt_f32(*a), pt_f32(*b)))
                .collect(),
            style: style_f32(style),
        },
        Prim2::Text {
            at,
            text,
            size,
            align,
            face,
            style,
        } => Prim2::Text {
            at: pt_f32(*at),
            text: text.clone(),
            size: f(*size),
            align: *align,
            face: *face,
            style: style_f32(style),
        },
        Prim2::Path { subpaths, style } => Prim2::Path {
            subpaths: subpaths.iter().map(|s| s.map(|q| pt_f32(*q))).collect(),
            style: style_f32(style),
        },
    }
}

/// `prims` encoded and decoded, which must both succeed.
fn ida_y_vuelta(prims: &[Prim2]) -> Vec<Prim2> {
    let bytes = codificar(prims).expect("a list without gradients encodes");
    decodificar(&bytes).expect("an encoded list decodes")
}

/// Asserts that `prims` round-trips to their `f32` cast, exactly.
fn assert_ida_y_vuelta(prims: &[Prim2]) {
    let esperado: Vec<Prim2> = prims.iter().map(a_f32).collect();
    assert_eq!(ida_y_vuelta(prims), esperado);
}

/// A stroke with no fill; widths and alphas no `f32` holds exactly.
fn trazo() -> Style {
    Style {
        stroke: Rgb {
            r: 12,
            g: 200,
            b: 255,
        },
        width: 0.1,
        alpha: 1.0 / 3.0,
        fill: None,
    }
}

/// [`trazo`] with a flat fill.
fn relleno() -> Style {
    Style {
        fill: Some(Fill::solid(Rgb { r: 0, g: 7, b: 128 }, 0.7)),
        ..trazo()
    }
}

/// A two-stop linear gradient, built through motoreel's public constructor.
fn degradado() -> Fill {
    let stops = [
        Stop {
            offset: 0.0,
            colour: Rgb::BLACK,
            alpha: 1.0,
        },
        Stop {
            offset: 1.0,
            colour: Rgb::WHITE,
            alpha: 0.5,
        },
    ];
    let g = Gradient::linear(pt(0.0, 0.0), pt(1.0, 0.0), &stops).expect("a valid gradient");
    Fill::gradient(g, 0.9)
}

/// Every text alignment.
const ALINEACIONES: [Align; 3] = [Align::Left, Align::Center, Align::Right];

fn texto(text: &str, align: Align, face: usize) -> Prim2 {
    Prim2::Text {
        at: pt(-0.3, 1.7),
        text: text.to_owned(),
        size: 0.045,
        align,
        face,
        style: trazo(),
    }
}

/// A path of two subpaths: a closed one of lines and cubics, then an open
/// one of a single line.
fn camino(style: &Style) -> Prim2 {
    let cerrado = Subpath::new(pt(0.1, 0.2))
        .line_to(pt(1.1, 0.2))
        .cubic_to(pt(1.3, 0.4), pt(1.3, 0.9), pt(1.1, 1.1))
        .line_to(pt(0.1, 1.1))
        .close();
    let abierto = Subpath::new(pt(-0.7, -0.7)).line_to(pt(-0.2, -0.9));
    Prim2::Path {
        subpaths: vec![cerrado, abierto],
        style: *style,
    }
}

/// One of every kind, each with values no `f32` holds exactly.
fn de_todo() -> Vec<Prim2> {
    vec![
        Prim2::Point {
            at: pt(0.1, -0.2),
            style: trazo(),
        },
        Prim2::Segment {
            a: pt(1.0 / 3.0, 2.0 / 3.0),
            b: pt(-1.9, 1.95),
            style: trazo(),
        },
        Prim2::Polyline {
            points: vec![pt(0.0, 0.0), pt(0.3, 0.1), pt(0.6, -0.1), pt(0.9, 0.7)],
            style: trazo(),
        },
        Prim2::Edges {
            segments: vec![(pt(0.1, 0.1), pt(0.2, 0.3)), (pt(-0.4, 0.5), pt(-0.6, 0.7))],
            style: trazo(),
        },
        texto("¿Cuánto? 850\u{202F}N·m", Align::Center, 2),
        camino(&relleno()),
    ]
}

/// The bytes of `x` as an `f32`, little-endian.
#[allow(clippy::cast_possible_truncation)]
fn b32(x: f64) -> [u8; 4] {
    (x as f32).to_le_bytes()
}

/// The bytes of `n` as a `u32`, little-endian.
fn u32le(n: u32) -> [u8; 4] {
    n.to_le_bytes()
}

/// A header for `n` records.
fn cabecera(n: u32) -> Vec<u8> {
    let mut v = vec![VERSION];
    v.extend_from_slice(&u32le(n));
    v
}

/// [`trazo`]'s style bytes: `r g b`, `width`, `alpha`, fill 0.
fn bytes_trazo() -> Vec<u8> {
    let mut v = vec![12, 200, 255];
    v.extend_from_slice(&b32(0.1));
    v.extend_from_slice(&b32(1.0 / 3.0));
    v.push(0);
    v
}

/// [`relleno`]'s style bytes: [`trazo`]'s stroke, then fill 1, `r g b` and
/// `alpha`.
fn bytes_relleno() -> Vec<u8> {
    let mut v = vec![12, 200, 255];
    v.extend_from_slice(&b32(0.1));
    v.extend_from_slice(&b32(1.0 / 3.0));
    v.extend_from_slice(&[1, 0, 7, 128]);
    v.extend_from_slice(&b32(0.7));
    v
}

/// The bytes of a point at (`x`, `y`).
fn bytes_pt(x: f64, y: f64) -> Vec<u8> {
    let mut v = b32(x).to_vec();
    v.extend_from_slice(&b32(y));
    v
}

/// A one-record list: its kind byte, [`bytes_trazo`], then `resto`.
fn un_registro(tipo: u8, resto: &[u8]) -> Vec<u8> {
    let mut v = cabecera(1);
    v.push(tipo);
    v.extend(bytes_trazo());
    v.extend_from_slice(resto);
    v
}

/// The bytes after the style of a text record at (0, 0), size 1, with
/// `align`, face 0 and the text bytes `texto`.
fn resto_texto(align: u8, texto: &[u8]) -> Vec<u8> {
    let mut v = bytes_pt(0.0, 0.0);
    v.extend_from_slice(&b32(1.0));
    v.push(align);
    v.extend_from_slice(&u32le(0));
    v.extend_from_slice(&u32le(u32::try_from(texto.len()).expect("a short text")));
    v.extend_from_slice(texto);
    v
}

// ----------------------------------------------------------- round trip --

#[test]
fn a_point_round_trips_to_its_f32_cast() {
    assert_ida_y_vuelta(&[Prim2::Point {
        at: pt(0.1, -0.2),
        style: trazo(),
    }]);
}

#[test]
fn a_segment_round_trips_to_its_f32_cast() {
    assert_ida_y_vuelta(&[Prim2::Segment {
        a: pt(1.0 / 3.0, 2.0 / 3.0),
        b: pt(-1.9, 1.95),
        style: trazo(),
    }]);
}

#[test]
fn a_polyline_of_zero_one_or_many_points_round_trips() {
    let tramos = [
        vec![],
        vec![pt(0.7, 0.8)],
        (0..50u32)
            .map(|i| pt(f64::from(i) * 0.01, -f64::from(i) * 0.03))
            .collect(),
    ];
    for points in tramos {
        assert_ida_y_vuelta(&[Prim2::Polyline {
            points,
            style: trazo(),
        }]);
    }
}

#[test]
fn edges_none_one_or_many_round_trip() {
    let grupos = [
        vec![],
        vec![(pt(0.1, 0.1), pt(0.2, 0.3))],
        (0..20u32)
            .map(|i| {
                let x = f64::from(i) * 0.1;
                (pt(x, 0.1), pt(x + 0.05, -0.1))
            })
            .collect(),
    ];
    for segments in grupos {
        assert_ida_y_vuelta(&[Prim2::Edges {
            segments,
            style: trazo(),
        }]);
    }
}

#[test]
fn text_round_trips_with_accented_utf8_in_every_alignment() {
    for align in ALINEACIONES {
        for t in [
            "",
            "ascii",
            "¿Cuánto pesa? Rodilla · cadera",
            "850\u{202F}N·m — ñ",
        ] {
            assert_ida_y_vuelta(&[texto(t, align, 0)]);
        }
    }
}

#[test]
fn text_keeps_its_face_and_size() {
    assert_ida_y_vuelta(&[
        texto("Mono", Align::Left, 0),
        texto("Sans", Align::Right, 7),
    ]);
}

#[test]
fn a_path_of_line_and_cubic_subpaths_closed_and_open_round_trips_with_no_fill() {
    assert_ida_y_vuelta(&[camino(&trazo())]);
}

#[test]
fn a_path_round_trips_with_a_flat_fill() {
    assert_ida_y_vuelta(&[camino(&relleno())]);
}

#[test]
fn a_fill_only_path_round_trips() {
    let solo = Style {
        width: 0.0,
        ..relleno()
    };
    assert_ida_y_vuelta(&[camino(&solo)]);
}

#[test]
fn a_style_s_fill_is_carried_on_every_kind_verbatim() {
    let prims: Vec<Prim2> = de_todo()
        .into_iter()
        .map(|mut p| {
            match &mut p {
                Prim2::Point { style, .. }
                | Prim2::Segment { style, .. }
                | Prim2::Polyline { style, .. }
                | Prim2::Edges { style, .. }
                | Prim2::Text { style, .. }
                | Prim2::Path { style, .. } => *style = relleno(),
            }
            p
        })
        .collect();
    assert_ida_y_vuelta(&prims);
}

#[test]
fn one_of_every_kind_round_trips_in_order() {
    assert_ida_y_vuelta(&de_todo());
}

#[test]
fn the_round_trip_is_the_f32_cast_not_the_input() {
    // 0.1 is not an f32: the list gives back the cast, which differs.
    let vuelta = ida_y_vuelta(&[Prim2::Point {
        at: pt(0.1, 0.0),
        style: trazo(),
    }]);
    let Prim2::Point { at, .. } = vuelta[0] else {
        panic!("a point comes back a point: {vuelta:?}");
    };
    assert_eq!(at.x.to_bits(), f(0.1).to_bits());
    assert_ne!(at.x.to_bits(), 0.1_f64.to_bits());
}

#[test]
fn a_real_estudio_frame_round_trips_the_100_kg_squat_at_depth_1() {
    let servido = servir(&abrir(), completa(100.0), 0.0);
    for capa in [Capa::Musculo, Capa::Piel, Capa::RayosX] {
        let e = hacer(&servido, Accion::Capa(capa), 0.0);
        let e = hacer(&e, Accion::Profundidad(1.0), 0.0);
        let prims = cuadro(&e, T);
        assert!(
            prims.iter().any(|p| matches!(p, Prim2::Path { .. })),
            "premise, {capa:?}: the figure and the board's glyphs are paths"
        );
        assert!(
            prims
                .iter()
                .any(|p| matches!(p, Prim2::Path { style, .. } if style.fill.is_some())),
            "premise, {capa:?}: some paths are filled"
        );
        assert_ida_y_vuelta(&prims);
    }
}

// ---------------------------------------------------------------- bytes --

#[test]
fn version_is_1() {
    assert_eq!(VERSION, 1);
}

#[test]
fn an_empty_list_is_the_5_byte_header_and_decodes_to_nothing() {
    let bytes = codificar(&[]).expect("an empty list encodes");
    assert_eq!(bytes, vec![VERSION, 0, 0, 0, 0]);
    assert_eq!(decodificar(&bytes), Ok(vec![]));
}

#[test]
fn the_header_is_the_version_then_the_count_as_a_little_endian_u32() {
    let prims: Vec<Prim2> = (0..258u32)
        .map(|i| Prim2::Point {
            at: pt(f64::from(i), 0.0),
            style: trazo(),
        })
        .collect();
    let bytes = codificar(&prims).expect("points encode");
    assert_eq!(bytes[0], VERSION);
    assert_eq!(bytes[1..CABECERA], [2, 1, 0, 0]);
}

#[test]
fn a_point_record_is_kind_0_style_then_its_point() {
    let bytes = codificar(&[Prim2::Point {
        at: pt(0.5, -1.25),
        style: trazo(),
    }])
    .expect("a point encodes");
    let mut esperado = un_registro(0, &[]);
    esperado.extend(bytes_pt(0.5, -1.25));
    assert_eq!(bytes, esperado);
}

#[test]
fn a_flat_fill_is_tag_1_then_r_g_b_and_alpha() {
    let bytes = codificar(&[Prim2::Point {
        at: pt(0.5, -1.25),
        style: relleno(),
    }])
    .expect("a point encodes");
    let mut esperado = cabecera(1);
    esperado.push(0);
    esperado.extend(bytes_relleno());
    esperado.extend(bytes_pt(0.5, -1.25));
    assert_eq!(bytes, esperado);
}

#[test]
fn a_segment_record_is_kind_1_style_then_a_and_b() {
    let bytes = codificar(&[Prim2::Segment {
        a: pt(0.25, 0.5),
        b: pt(-0.75, 2.0),
        style: trazo(),
    }])
    .expect("a segment encodes");
    let mut resto = bytes_pt(0.25, 0.5);
    resto.extend(bytes_pt(-0.75, 2.0));
    assert_eq!(bytes, un_registro(1, &resto));
}

#[test]
fn a_polyline_record_is_kind_2_style_a_u32_count_then_its_points() {
    let bytes = codificar(&[Prim2::Polyline {
        points: vec![pt(0.0, 1.0), pt(2.0, 3.0), pt(4.0, 5.0)],
        style: trazo(),
    }])
    .expect("a polyline encodes");
    let mut resto = u32le(3).to_vec();
    resto.extend(bytes_pt(0.0, 1.0));
    resto.extend(bytes_pt(2.0, 3.0));
    resto.extend(bytes_pt(4.0, 5.0));
    assert_eq!(bytes, un_registro(2, &resto));
}

#[test]
fn an_edges_record_is_kind_3_style_a_u32_count_of_segments_then_their_ends() {
    let bytes = codificar(&[Prim2::Edges {
        segments: vec![(pt(0.0, 1.0), pt(2.0, 3.0)), (pt(4.0, 5.0), pt(6.0, 7.0))],
        style: trazo(),
    }])
    .expect("edges encode");
    let mut resto = u32le(2).to_vec();
    for (x, y) in [(0.0, 1.0), (2.0, 3.0), (4.0, 5.0), (6.0, 7.0)] {
        resto.extend(bytes_pt(x, y));
    }
    assert_eq!(bytes, un_registro(3, &resto));
}

#[test]
fn a_text_record_is_kind_4_style_at_size_align_face_then_its_utf8_after_a_u32_length() {
    for (align, byte) in [(Align::Left, 0), (Align::Center, 1), (Align::Right, 2)] {
        let bytes = codificar(&[Prim2::Text {
            at: pt(1.0, 2.0),
            text: "é".to_owned(),
            size: 0.125,
            align,
            face: 3,
            style: trazo(),
        }])
        .expect("a text encodes");
        let mut resto = bytes_pt(1.0, 2.0);
        resto.extend_from_slice(&b32(0.125));
        resto.push(byte);
        resto.extend_from_slice(&u32le(3));
        resto.extend_from_slice(&u32le(2));
        resto.extend_from_slice(&[0xC3, 0xA9]);
        assert_eq!(bytes, un_registro(4, &resto), "{align:?}");
    }
}

#[test]
fn a_path_record_is_kind_5_style_then_subpaths_each_start_closed_and_tagged_segments() {
    let cerrado = Subpath::new(pt(0.0, 0.0))
        .line_to(pt(1.0, 0.0))
        .cubic_to(pt(1.0, 1.0), pt(0.0, 1.0), pt(0.0, 0.5))
        .close();
    let abierto = Subpath::new(pt(2.0, 2.0)).line_to(pt(3.0, 2.0));
    let bytes = codificar(&[Prim2::Path {
        subpaths: vec![cerrado, abierto],
        style: trazo(),
    }])
    .expect("a path encodes");
    let mut resto = u32le(2).to_vec();
    resto.extend(bytes_pt(0.0, 0.0));
    resto.push(1);
    resto.extend_from_slice(&u32le(2));
    resto.push(0);
    resto.extend(bytes_pt(1.0, 0.0));
    resto.push(1);
    resto.extend(bytes_pt(1.0, 1.0));
    resto.extend(bytes_pt(0.0, 1.0));
    resto.extend(bytes_pt(0.0, 0.5));
    resto.extend(bytes_pt(2.0, 2.0));
    resto.push(0);
    resto.extend_from_slice(&u32le(1));
    resto.push(0);
    resto.extend(bytes_pt(3.0, 2.0));
    assert_eq!(bytes, un_registro(5, &resto));
}

#[test]
fn hand_written_bytes_decode_to_their_primitives() {
    // The decoder reads §2.13a's bytes, not only its own encoder's.
    let mut bytes = cabecera(2);
    bytes.push(1);
    bytes.extend(bytes_relleno());
    bytes.extend(bytes_pt(0.25, 0.5));
    bytes.extend(bytes_pt(-0.75, 2.0));
    bytes.push(4);
    bytes.extend(bytes_trazo());
    bytes.extend(resto_texto(1, "ñ".as_bytes()));
    let esperado = vec![
        a_f32(&Prim2::Segment {
            a: pt(0.25, 0.5),
            b: pt(-0.75, 2.0),
            style: relleno(),
        }),
        a_f32(&Prim2::Text {
            at: pt(0.0, 0.0),
            text: "ñ".to_owned(),
            size: 1.0,
            align: Align::Center,
            face: 0,
            style: trazo(),
        }),
    ];
    assert_eq!(decodificar(&bytes), Ok(esperado));
}

// --------------------------------------------------------------- errors --

#[test]
fn a_gradient_fill_is_refused_naming_its_primitive() {
    let mut prims = de_todo();
    prims.insert(
        3,
        camino(&Style {
            fill: Some(degradado()),
            ..trazo()
        }),
    );
    assert_eq!(
        codificar(&prims),
        Err(ErrorPrimlist::Degradado { indice: 3 })
    );
}

#[test]
fn a_gradient_fill_is_refused_on_any_kind_even_where_motoreel_ignores_it() {
    let g = Style {
        fill: Some(degradado()),
        ..trazo()
    };
    assert!(matches!(g.fill.map(|r| r.paint), Some(Paint::Gradient(_))));
    let prims = [
        Prim2::Point {
            at: pt(0.0, 0.0),
            style: trazo(),
        },
        Prim2::Point {
            at: pt(0.0, 0.0),
            style: g,
        },
    ];
    assert_eq!(
        codificar(&prims),
        Err(ErrorPrimlist::Degradado { indice: 1 })
    );
}

#[test]
fn the_first_gradient_is_the_one_named() {
    let g = camino(&Style {
        fill: Some(degradado()),
        ..trazo()
    });
    let prims = [camino(&relleno()), g.clone(), g];
    assert_eq!(
        codificar(&prims),
        Err(ErrorPrimlist::Degradado { indice: 1 })
    );
}

#[test]
fn empty_input_is_short() {
    assert_eq!(decodificar(&[]), Err(ErrorPrimlist::Corta));
}

#[test]
fn a_header_cut_short_is_short() {
    for n in 1..CABECERA {
        assert_eq!(
            decodificar(&cabecera(0)[..n]),
            Err(ErrorPrimlist::Corta),
            "{n} bytes"
        );
    }
}

#[test]
fn a_count_larger_than_the_records_is_short() {
    assert_eq!(decodificar(&cabecera(1)), Err(ErrorPrimlist::Corta));
}

#[test]
fn a_huge_count_with_no_bytes_behind_it_is_short_not_an_allocation() {
    // A host's bytes are not trusted: `u32::MAX` records must not be
    // reserved up front.
    assert_eq!(decodificar(&cabecera(u32::MAX)), Err(ErrorPrimlist::Corta));
    for tipo in [2, 3, 5] {
        assert_eq!(
            decodificar(&un_registro(tipo, &u32le(u32::MAX))),
            Err(ErrorPrimlist::Corta),
            "kind {tipo}"
        );
    }
    let mut texto_enorme = bytes_pt(0.0, 0.0);
    texto_enorme.extend_from_slice(&b32(1.0));
    texto_enorme.push(0);
    texto_enorme.extend_from_slice(&u32le(0));
    texto_enorme.extend_from_slice(&u32le(u32::MAX));
    assert_eq!(
        decodificar(&un_registro(4, &texto_enorme)),
        Err(ErrorPrimlist::Corta),
        "a text length of u32::MAX"
    );
    let mut camino_enorme = u32le(1).to_vec();
    camino_enorme.extend(bytes_pt(0.0, 0.0));
    camino_enorme.push(0);
    camino_enorme.extend_from_slice(&u32le(u32::MAX));
    assert_eq!(
        decodificar(&un_registro(5, &camino_enorme)),
        Err(ErrorPrimlist::Corta),
        "a segment count of u32::MAX"
    );
}

#[test]
fn an_unknown_version_is_refused_naming_it() {
    for v in [0, 2, 255] {
        let mut bytes = codificar(&de_todo()).expect("encodes");
        bytes[0] = v;
        assert_eq!(decodificar(&bytes), Err(ErrorPrimlist::Version(v)), "{v}");
    }
}

#[test]
fn an_unknown_kind_is_refused_naming_it() {
    for tipo in [6, 7, 255] {
        assert_eq!(
            decodificar(&un_registro(tipo, &[])),
            Err(ErrorPrimlist::Tipo(tipo)),
            "{tipo}"
        );
    }
}

#[test]
fn an_unknown_fill_tag_is_refused_naming_it() {
    for tag in [2, 255] {
        let mut bytes = cabecera(1);
        bytes.push(0);
        bytes.extend_from_slice(&[12, 200, 255]);
        bytes.extend_from_slice(&b32(0.1));
        bytes.extend_from_slice(&b32(1.0));
        bytes.push(tag);
        bytes.extend(bytes_pt(0.0, 0.0));
        assert_eq!(
            decodificar(&bytes),
            Err(ErrorPrimlist::Relleno(tag)),
            "{tag}"
        );
    }
}

#[test]
fn an_unknown_align_is_refused_naming_it() {
    for align in [3, 255] {
        assert_eq!(
            decodificar(&un_registro(4, &resto_texto(align, b"x"))),
            Err(ErrorPrimlist::Alineacion(align)),
            "{align}"
        );
    }
}

#[test]
fn every_known_align_byte_decodes() {
    for (byte, align) in [(0, Align::Left), (1, Align::Center), (2, Align::Right)] {
        let esperado = a_f32(&Prim2::Text {
            at: pt(0.0, 0.0),
            text: "x".to_owned(),
            size: 1.0,
            align,
            face: 0,
            style: trazo(),
        });
        assert_eq!(
            decodificar(&un_registro(4, &resto_texto(byte, b"x"))),
            Ok(vec![esperado]),
            "{byte}"
        );
    }
}

#[test]
fn an_unknown_segment_tag_is_refused_naming_it() {
    for tag in [2, 255] {
        let mut resto = u32le(1).to_vec();
        resto.extend(bytes_pt(0.0, 0.0));
        resto.push(0);
        resto.extend_from_slice(&u32le(1));
        resto.push(tag);
        resto.extend(bytes_pt(1.0, 1.0));
        resto.extend(bytes_pt(1.0, 1.0));
        resto.extend(bytes_pt(1.0, 1.0));
        assert_eq!(
            decodificar(&un_registro(5, &resto)),
            Err(ErrorPrimlist::Segmento(tag)),
            "{tag}"
        );
    }
}

#[test]
fn text_bytes_that_are_not_utf8_are_refused() {
    for malos in [&[0xFF][..], &[0xC3, 0x28], &[b'a', 0xE2, 0x82]] {
        assert_eq!(
            decodificar(&un_registro(4, &resto_texto(0, malos))),
            Err(ErrorPrimlist::Utf8),
            "{malos:?}"
        );
    }
}

#[test]
fn bytes_after_the_last_record_are_refused() {
    let mut vacia = cabecera(0);
    vacia.push(0);
    assert_eq!(decodificar(&vacia), Err(ErrorPrimlist::Sobrante));
    let mut llena = codificar(&de_todo()).expect("encodes");
    llena.extend_from_slice(&[0, 0, 0, 0]);
    assert_eq!(decodificar(&llena), Err(ErrorPrimlist::Sobrante));
}

#[test]
fn every_truncation_of_a_valid_list_is_short_never_a_panic() {
    let mut prims = de_todo();
    prims.push(Prim2::Polyline {
        points: vec![],
        style: relleno(),
    });
    prims.push(texto("", Align::Right, 0));
    let bytes = codificar(&prims).expect("encodes");
    assert!(decodificar(&bytes).is_ok(), "premise: the whole decodes");
    for n in 0..bytes.len() {
        assert_eq!(
            decodificar(&bytes[..n]),
            Err(ErrorPrimlist::Corta),
            "the first {n} of {} bytes",
            bytes.len()
        );
    }
}

#[test]
fn a_closed_byte_other_than_0_or_1_is_refused_naming_it() {
    for closed in [2, 255] {
        let mut resto = u32le(1).to_vec();
        resto.extend(bytes_pt(0.0, 0.0));
        resto.push(closed);
        resto.extend_from_slice(&u32le(1));
        resto.push(0);
        resto.extend(bytes_pt(1.0, 1.0));
        assert_eq!(
            decodificar(&un_registro(5, &resto)),
            Err(ErrorPrimlist::Cerrado(closed)),
            "{closed}"
        );
    }
}

#[test]
fn a_face_beyond_u32_is_refused_naming_its_primitive() {
    let prims = [
        texto("a", Align::Left, 0),
        texto("b", Align::Left, usize::MAX),
    ];
    assert_eq!(codificar(&prims), Err(ErrorPrimlist::Grande { indice: 1 }));
}
