//! SPEC-0069 §2.4, §2.9, §2.11c, slice 69-f2b2 — the «Cómo se calcula»
//! sheet: its state and action, its text built from the served answer
//! (R-0069 AC17), the reel's caption, and the sheet drawn from under the app
//! bar to the canvas's foot.
//!
//! - `Accion::Hoja(true)` opens it in any layer, in the app only; one sheet
//!   at a time (it closes the card, a card closes it); a layer change keeps
//!   it; it asks the host for nothing.
//! - Every assumption has its sentence; the squat's twelve are the owner's
//!   (2026-12-16); each served one appears once, frames first, after the
//!   full label in `bone`.
//! - The text follows the served answer: the measures and their sources,
//!   the served dorsiflexion, the load.
//! - The caption is the sheet's text; every string is in `textos::todos()`
//!   (AC20's scans).
//! - It fits from 134 pt to 810 pt within the margins at every load and
//!   AC11 body; a number never leaves its unit.
//! - No sheet closed, in a reel or before an answer; `cuadro` draws it last.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;
#[allow(dead_code)]
mod servido;

use estudio::hoja;
use estudio::letras::{ancho, Cara};
use estudio::reparto::{tam_px, y_px, ESCALA, LIENZO_APP};
use estudio::tablero::{dibujar, Pieza};
use estudio::textos::{self, supuesto};
use estudio::{
    aplicar, cuadro, tarjeta, tokens, Accion, Capa, Estado, Fuente, Grupo, Medida, MedidaUsada,
    Modo, Posicion, Raiz, Respuesta, Supuesto,
};
use motoreel::{Align, Rgb};

use comun::{a_json, clinica, sentadilla, sentadilla_a};
use servido::{hacer, servir};

/// The instant every sheet is drawn at.
const T: f64 = 10.0;
/// The sheet's top, pt: under the app bar.
const HOJA_PT: f64 = 134.0;
/// The margins, pt.
const MARGEN_PT: f64 = 34.0;
/// No baseline below this, pt.
const PIE_PT: f64 = 810.0;

/// The squat's twelve sentences, approved by the owner (2026-12-16), in
/// their served order.
const DE_LA_SENTADILLA: [&str; 12] = [
    "Modelo 2D, de lado: lo que pasa de frente no se calcula.",
    "Cada postura, quieta: sin aceleraciones. Donde la barra acelera, el momento real puede ser mayor.",
    "Segmentos rígidos: el tronco no se curva.",
    "Cada número es de una postura, no de una repetición.",
    "Las posturas se calculan con las medidas del cuerpo; no se filmaron.",
    "Arriba, el cuerpo recto se inclina desde el tobillo hasta tener el centro de masa sobre el medio pie.",
    "El tronco es un solo segmento que gira en L5/S1.",
    "Las masas de los segmentos son fracciones del peso corporal, de la tabla de Winter.",
    "Las longitudes que no se midieron salen de la misma tabla.",
    "La grasa corporal no entra en el modelo.",
    "De arriba al fondo, la pierna y el muslo giran juntos por convención; dónde pica cada momento depende de ella.",
    "El tobillo dobla lo del cuerpo estándar: 38.8°.",
];

/// Every assumption the library can serve.
fn todos_los_supuestos() -> Vec<Supuesto> {
    vec![
        Supuesto::SagittalPlane,
        Supuesto::QuasiStatic,
        Supuesto::RigidSegments,
        Supuesto::SinglePosture {
            at: Posicion::Parallel,
        },
        Supuesto::SinglePosture {
            at: Posicion::Upright,
        },
        Supuesto::SinglePosture {
            at: Posicion::Partial,
        },
        Supuesto::SolvedBaseline,
        Supuesto::RigidTrunkLumbar,
        Supuesto::TableDerivedMasses,
        Supuesto::TableDerivedLengths,
        Supuesto::KneesTrackFeet,
        Supuesto::BodyFatIgnored,
        Supuesto::StraightBodyUpright,
        Supuesto::JointsAdvanceTogether,
        Supuesto::StandardDorsiflexion,
        Supuesto::FixedRoot { at: Raiz::Shoulder },
        Supuesto::BalanceNotModelled,
        Supuesto::OneArm,
        Supuesto::GripAtHandCom,
        Supuesto::InterpolatedMotion,
        Supuesto::GenericCableStation,
    ]
}

// ---------------------------------------------------------------- helpers --

fn token(nombre: &str) -> Rgb {
    tokens::TODOS
        .iter()
        .find(|(n, _)| *n == nombre)
        .map_or_else(|| panic!("«{nombre}» is a palette token"), |&(_, c)| c)
}

fn respuesta(
    par: &(
        fitai_core::exercise::Description,
        fitai_core::exercise::ExerciseRange,
    ),
) -> Respuesta {
    Respuesta::de_json(&a_json(&par.0), &a_json(&par.1)).expect("the core's squat parses")
}

/// `r` served to the squat at `kg` in `modo` and `capa`.
fn estado_con(r: Respuesta, kg: f64, modo: Modo, capa: Capa) -> Estado {
    let abierto = Estado::nuevo("back_squat", kg, modo)
        .expect("the squat opens")
        .0;
    let e = servir(&abierto, r, 0.0);
    hacer(&e, Accion::Capa(capa), 0.0)
}

/// The standard squat at `kg` in the app's `capa`.
fn estado(kg: f64, capa: Capa) -> Estado {
    estado_con(respuesta(&sentadilla(kg, &[])), kg, Modo::App, capa)
}

/// `accion` applied; its effects, which must be none.
fn sin_efectos(e: &Estado, accion: Accion) -> Estado {
    let (nuevo, efectos) = aplicar(e, accion, 0.0).expect("accepted");
    assert!(efectos.is_empty(), "the sheet asks the host for nothing");
    nuevo
}

#[derive(Debug)]
struct Txt<'a> {
    texto: &'a str,
    cara: Cara,
    pt: f64,
    x: f64,
    y: f64,
    alinea: Align,
    color: Rgb,
}

fn textos_de(ps: &[Pieza]) -> Vec<Txt<'_>> {
    ps.iter()
        .filter_map(|p| match p {
            Pieza::Texto {
                texto,
                cara,
                pt,
                x_px,
                y_px,
                alinea,
                color,
            } => Some(Txt {
                texto,
                cara: *cara,
                pt: *pt,
                x: *x_px,
                y: *y_px,
                alinea: *alinea,
                color: *color,
            }),
            _ => None,
        })
        .collect()
}

fn casi(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// The drawn read text as lines, top down, each line's runs joined.
fn lineas(ps: &[Pieza]) -> Vec<(f64, String)> {
    let mut ts: Vec<Txt<'_>> = textos_de(ps)
        .into_iter()
        .filter(|t| t.cara == Cara::Saira)
        .collect();
    ts.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let mut v: Vec<(f64, String)> = Vec::new();
    for t in ts {
        match v.last_mut() {
            Some((y, s)) if casi(*y, t.y) => s.push_str(t.texto),
            _ => v.push((t.y, t.texto.to_owned())),
        }
    }
    v
}

/// The drawn paragraphs: lines one line-height apart are one paragraph.
fn parrafos_dibujados(ps: &[Pieza]) -> Vec<String> {
    let mut v: Vec<(f64, String)> = Vec::new();
    for (y, l) in lineas(ps) {
        match v.last_mut() {
            Some((ultima, s)) if casi(y - *ultima, tam_px(19.2)) => {
                s.push(' ');
                s.push_str(&l);
                *ultima = y;
            }
            _ => v.push((y, l)),
        }
    }
    v.into_iter().map(|(_, s)| s).collect()
}

/// The squat at every load and AC11 body: what, the answer, its load.
fn barrido() -> Vec<(String, Respuesta, f64)> {
    let mut cuerpos: Vec<(String, Respuesta, f64)> = Vec::new();
    for kg in [0.0, 60.0, 100.0, 140.0, 200.0] {
        cuerpos.push((format!("{kg} kg"), respuesta(&sentadilla(kg, &[])), kg));
    }
    for (clave, estandar) in [("thigh", 0.428_75), ("shank", 0.4305), ("trunk", 0.504)] {
        for f in [0.8, 1.2] {
            let v = (estandar * f * 200.0_f64).round() / 200.0;
            cuerpos.push((
                format!("{clave} {v}"),
                respuesta(&sentadilla(100.0, &[(clave, v)])),
                100.0,
            ));
        }
    }
    for altura in [1.40, 2.10] {
        cuerpos.push((
            format!("{altura} m"),
            respuesta(&sentadilla_a(altura, 100.0)),
            100.0,
        ));
    }
    cuerpos
}

// ---------------------------------------------------------------- state --

#[test]
fn hoja_opens_in_every_layer_of_the_app_and_closes() {
    for capa in [Capa::Piel, Capa::Musculo, Capa::RayosX] {
        let e = estado(100.0, capa);
        assert!(!e.hoja, "it opens closed");
        let abierta = sin_efectos(&e, Accion::Hoja(true));
        assert!(abierta.hoja, "{capa:?}");
        assert!(!sin_efectos(&abierta, Accion::Hoja(false)).hoja);
    }
}

#[test]
fn hoja_in_a_reel_changes_nothing() {
    let e = estado_con(
        respuesta(&sentadilla(100.0, &[])),
        100.0,
        Modo::Reel,
        Capa::Musculo,
    );
    assert_eq!(sin_efectos(&e, Accion::Hoja(true)), e);
}

#[test]
fn one_sheet_at_a_time() {
    let e = estado(100.0, Capa::Musculo);
    let con_tarjeta = sin_efectos(&e, Accion::Elegir(Some(Grupo::Gluteo)));
    let con_hoja = sin_efectos(&con_tarjeta, Accion::Hoja(true));
    assert!(con_hoja.hoja);
    assert_eq!(con_hoja.tarjeta, None, "the sheet closes the card");
    let de_vuelta = sin_efectos(&con_hoja, Accion::Elegir(Some(Grupo::Cuadriceps)));
    assert_eq!(de_vuelta.tarjeta, Some(Grupo::Cuadriceps));
    assert!(!de_vuelta.hoja, "a card closes the sheet");
}

#[test]
fn a_layer_change_keeps_the_sheet_open() {
    let e = sin_efectos(&estado(100.0, Capa::Musculo), Accion::Hoja(true));
    for capa in [Capa::Piel, Capa::RayosX, Capa::Musculo] {
        assert!(sin_efectos(&e, Accion::Capa(capa)).hoja, "{capa:?}");
    }
}

// ---------------------------------------------------------------- texts --

#[test]
fn every_assumption_has_one_sentence_and_only_single_posture_shares_one() {
    let mut vistas: Vec<String> = Vec::new();
    for s in todos_los_supuestos() {
        let frase = supuesto(s, Some(38.8));
        assert!(frase.ends_with('.'), "{s:?}: «{frase}»");
        assert!(
            frase.chars().next().is_some_and(char::is_uppercase),
            "{s:?}"
        );
        let es_postura = matches!(s, Supuesto::SinglePosture { .. });
        if !(es_postura && vistas.contains(&frase)) {
            assert!(!vistas.contains(&frase), "{s:?} repeats «{frase}»");
        }
        vistas.push(frase);
    }
}

#[test]
fn the_squat_serves_the_twelve_approved_sentences_once_each_frames_first() {
    let r = respuesta(&sentadilla(100.0, &[]));
    let ps = hoja::parrafos(&r);
    assert_eq!(
        ps[0],
        format!(
            "{} {}",
            textos::PROCEDENCIA_COMPLETA,
            DE_LA_SENTADILLA.join(" ")
        )
    );
}

#[test]
fn the_sheet_s_paragraphs_for_the_standard_squat_at_100_kg() {
    let r = respuesta(&sentadilla(100.0, &[]));
    assert_eq!(
        hoja::parrafos(&r),
        [
            format!(
                "Calculado con un modelo de cuerpos rígidos, no medido. {}",
                DE_LA_SENTADILLA.join(" ")
            ),
            "Medidas: muslo 43\u{202F}cm (tabla) · pierna 43\u{202F}cm (tabla) · tronco 50\u{202F}cm (tabla) · tobillo 38.8° (estándar)".to_owned(),
            "Carga: 100\u{202F}kg en la barra. Cadera y rodilla: las dos piernas juntas.".to_owned(),
            "Dibujo: el modelo es 2D y se viste en 3D; los dos lados se dibujan iguales; los anchos no se ajustan al cuerpo.".to_owned(),
        ]
    );
}

#[test]
fn the_text_follows_the_served_measures_sources_and_load() {
    let r = respuesta(&sentadilla(
        62.5,
        &[("thigh", 0.5), ("dorsiflexion_deg", 30.0)],
    ));
    let ps = hoja::parrafos(&r);
    assert!(ps[1].contains("muslo 50\u{202F}cm (medido)"), "{}", ps[1]);
    assert!(ps[1].contains("tobillo 30.0° (medido)"), "{}", ps[1]);
    assert!(
        ps[2].starts_with("Carga: 62.5\u{202F}kg en la barra."),
        "{}",
        ps[2]
    );
    assert!(
        !ps[0].contains("cuerpo estándar"),
        "a measured dorsiflexion is not the standard's: {}",
        ps[0]
    );
}

#[test]
fn the_standard_dorsiflexion_sentence_carries_the_served_value() {
    assert_eq!(
        supuesto(Supuesto::StandardDorsiflexion, Some(41.0)),
        "El tobillo dobla lo del cuerpo estándar: 41.0°."
    );
    assert_eq!(
        supuesto(Supuesto::StandardDorsiflexion, None),
        "El tobillo dobla lo del cuerpo estándar."
    );
}

#[test]
fn the_caption_is_the_sheet_s_paragraphs_one_per_line() {
    let r = respuesta(&sentadilla(100.0, &[]));
    assert_eq!(hoja::texto(&r), hoja::parrafos(&r).join("\n"));
}

#[test]
fn every_sheet_string_is_in_todos_so_ac20_s_scans_cover_it() {
    let lista = textos::todos();
    for s in todos_los_supuestos() {
        let frase = supuesto(s, None);
        assert!(lista.contains(&frase), "«{frase}»");
    }
    for s in [
        textos::COMO_SE_CALCULA,
        textos::PROCEDENCIA_COMPLETA,
        textos::DIBUJO,
        textos::PIERNAS_JUNTAS,
    ] {
        assert!(lista.contains(&s.to_owned()), "«{s}»");
    }
}

#[test]
fn no_sheet_text_says_anything_clinical() {
    for (que, r, _) in barrido() {
        for p in hoja::parrafos(&r) {
            assert_eq!(clinica(&p), None, "{que}: «{p}»");
        }
    }
}

#[test]
fn a_measure_shows_in_the_unit_its_description_serves() {
    let mut r = respuesta(&sentadilla(100.0, &[]));
    for (key, value, unit) in [
        ("wrist_to_grip", 0.08, Some("m")),
        ("forearm", 0.27, Some("m")),
        ("stack_kg", 12.5, Some("kg")),
        ("cop", 0.5, None),
    ] {
        r.rango.body.push(MedidaUsada {
            key: key.to_owned(),
            value,
            source: Fuente::Measured,
        });
        if let Some(unit) = unit {
            r.descripcion.body.push(Medida {
                key: key.to_owned(),
                unit: unit.to_owned(),
                min: 0.0,
                max: 100.0,
                step: 0.01,
                standard: None,
            });
        }
    }
    let medidas = &hoja::parrafos(&r)[1];
    for esperada in [
        "wrist_to_grip 8\u{202F}cm (medido)",
        "antebrazo 27\u{202F}cm (medido)",
        "stack_kg 12.5\u{202F}kg (medido)",
        "cop 0.5 (medido)",
    ] {
        assert!(medidas.contains(esperada), "«{esperada}» in «{medidas}»");
    }
}

#[test]
fn without_measures_load_or_leg_joints_their_paragraphs_drop() {
    let mut r = respuesta(&sentadilla(100.0, &[]));
    r.rango.body.clear();
    r.rango.settings.clear();
    for f in &mut r.rango.frames {
        f.moments.clear();
    }
    let ps = hoja::parrafos(&r);
    assert_eq!(ps.len(), 2, "{ps:#?}");
    assert!(ps[0].starts_with(textos::PROCEDENCIA_COMPLETA));
    assert!(
        ps[0].ends_with("El tobillo dobla lo del cuerpo estándar."),
        "no served dorsiflexion, no number: {}",
        ps[0]
    );
    assert_eq!(ps[1], textos::DIBUJO);
}

#[test]
fn a_load_reads_whole_or_to_a_tenth() {
    assert_eq!(textos::carga(100.0), "Carga: 100\u{202F}kg en la barra.");
    assert_eq!(textos::carga(62.5), "Carga: 62.5\u{202F}kg en la barra.");
    assert_eq!(textos::carga(0.0), "Carga: 0\u{202F}kg en la barra.");
}

// ----------------------------------------------------------- the drawing --

#[test]
fn the_sheet_draws_its_title_and_paragraphs_as_the_caption_says() {
    let e = sin_efectos(&estado(100.0, Capa::Piel), Accion::Hoja(true));
    let ps = hoja::piezas(&e);
    let titulo: Vec<_> = textos_de(&ps)
        .into_iter()
        .filter(|t| t.cara == Cara::SairaCondensada)
        .collect();
    assert_eq!(titulo.len(), 1);
    assert_eq!(titulo[0].texto, "CÓMO SE CALCULA");
    assert!(casi(titulo[0].pt, 32.0));
    assert_eq!(titulo[0].color, token("bone"));
    let r = e.lugar.vigente.as_deref().expect("served");
    assert_eq!(parrafos_dibujados(&ps), hoja::parrafos(r));
    let hueso: Vec<&str> = textos_de(&ps)
        .into_iter()
        .filter(|t| t.cara == Cara::Saira && t.color == token("bone"))
        .map(|t| t.texto)
        .collect();
    assert_eq!(
        hueso.join(" ").trim_end(),
        textos::PROCEDENCIA_COMPLETA,
        "the label in bone"
    );
    for t in textos_de(&ps) {
        if t.cara == Cara::Saira && t.color != token("bone") {
            assert_eq!(t.color, token("monito-gris"), "«{}»", t.texto);
        }
    }
}

#[test]
fn the_sheet_lies_on_the_dial_from_134_pt_past_the_foot() {
    let e = sin_efectos(&estado(100.0, Capa::Musculo), Accion::Hoja(true));
    let ps = hoja::piezas(&e);
    let Some(Pieza::Fondo {
        x_px,
        y_px: y,
        ancho_px,
        alto_px,
        radio_px,
        relleno,
        ..
    }) = ps.first()
    else {
        panic!("the sheet comes first")
    };
    assert!(casi(*x_px, 0.0) && casi(*ancho_px, LIENZO_APP.0));
    assert!(casi(*y, y_px(HOJA_PT)));
    assert!(y + alto_px >= LIENZO_APP.1 + radio_px - 1e-6);
    assert_eq!(*relleno, Some(token("monito-dial-apagado")));
    assert_eq!(
        ps.iter()
            .filter(|p| matches!(p, Pieza::Trazo { .. }))
            .count(),
        2,
        "the close button's cross"
    );
}

#[test]
fn the_squat_s_sheet_fits_within_the_margins_at_every_load_and_ac11_body() {
    for (que, r, kg) in barrido() {
        let e = sin_efectos(
            &estado_con(r, kg, Modo::App, Capa::Piel),
            Accion::Hoja(true),
        );
        let ps = hoja::piezas(&e);
        assert!(!ps.is_empty(), "{que}");
        for t in textos_de(&ps) {
            let derecha = t.x + ancho(t.texto, t.cara, t.pt) * ESCALA;
            assert_eq!(t.alinea, Align::Left, "{que}");
            assert!(t.x >= tam_px(MARGEN_PT) - 1e-6, "{que}: «{}»", t.texto);
            assert!(
                derecha <= LIENZO_APP.0 - tam_px(MARGEN_PT) + 1e-6,
                "{que}: «{}» past the right margin",
                t.texto
            );
            assert!(t.y - tam_px(t.pt) > y_px(HOJA_PT), "{que}: «{}»", t.texto);
            assert!(t.y <= y_px(PIE_PT), "{que}: «{}» below the foot", t.texto);
        }
    }
}

#[test]
fn a_number_never_leaves_its_unit() {
    let e = sin_efectos(&estado(100.0, Capa::Piel), Accion::Hoja(true));
    for (_, l) in lineas(&hoja::piezas(&e)) {
        for unidad in ["cm", "kg", "N·m"] {
            assert!(!l.starts_with(unidad), "«{l}» opens with its unit");
            assert!(
                !l.contains(&format!(" {unidad}")),
                "«{l}»: a plain space before {unidad}"
            );
        }
    }
}

#[test]
fn no_sheet_closed_in_a_reel_or_before_an_answer() {
    assert!(hoja::piezas(&estado(100.0, Capa::Piel)).is_empty());
    let mut reel = estado_con(
        respuesta(&sentadilla(100.0, &[])),
        100.0,
        Modo::Reel,
        Capa::Piel,
    );
    reel.hoja = true;
    assert!(hoja::piezas(&reel).is_empty(), "the field set by hand");
    let sin = Estado::nuevo("back_squat", 100.0, Modo::App)
        .expect("opens")
        .0;
    let sin = sin_efectos(&sin, Accion::Hoja(true));
    assert!(hoja::piezas(&sin).is_empty());
}

#[test]
fn cuadro_draws_the_sheet_last() {
    let cerrada = estado(100.0, Capa::Musculo);
    let abierta = sin_efectos(&cerrada, Accion::Hoja(true));
    let mut esperado = cuadro(&cerrada, T);
    esperado.extend(dibujar(&hoja::piezas(&abierta)));
    assert_eq!(cuadro(&abierta, T), esperado);
    assert!(tarjeta::piezas(&abierta, T).is_empty());
}
