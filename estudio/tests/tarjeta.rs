//! SPEC-0069 §2.4, §2.11b, slice 69-f2b1 — the muscle card: its state and
//! action, its texts, and the mockup's bottom sheet it is drawn as
//! (`fbf/docs/estudio/maqueta.html`, panel 4).
//!
//! - `Accion::Elegir(Some(g))` opens `g`'s card only in the app's `Musculo`;
//!   elsewhere it changes nothing; `Elegir(None)` closes it, and so does a
//!   layer change. It asks the host for nothing.
//! - Every one of the figure's groups has a card; it is coloured exactly
//!   when §2.7's table colours the group, on the joint whose extensors it is
//!   (AC14). The texts are `fisico`'s, the calf's and the upper body's
//!   corrected to what the squat serves, the rectus femoris line left out.
//! - A coloured card's number is its board row's at the drawn frame, at
//!   every depth and load; its qualifier follows the frame's
//!   `SinglePosture { at }`.
//! - Every card string is in `textos::todos()`, so AC20's scans cover it.
//! - The sheet from 578 pt to the canvas's foot, its handle, its close
//!   button and cross; every text inside the sheet and its 34 pt margins,
//!   at every load and depth; the read text wrapped on spaces only, its key
//!   phrase in `bone`.
//! - No card closed, outside `Musculo`, in a reel or before an answer;
//!   `cuadro` draws it last, over the board.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;
#[allow(dead_code)]
mod servido;

use std::sync::OnceLock;

use estudio::letras::{ancho, Cara};
use estudio::reparto::{tam_px, y_px, ESCALA, LIENZO_APP};
use estudio::tablero::{self, dibujar, Pieza};
use estudio::textos::{self, Tarjeta};
use estudio::{
    aplicar, cuadro, tarjeta, tempo, tokens, Accion, Articulacion, Capa, Estado, Grupo,
    GrupoResistente, Modo, Posicion, Respuesta, Supuesto,
};
use motoreel::{Align, Rgb};

use servido::{hacer, servir};

/// The instant every card is drawn at: past every layer's animation.
const T: f64 = 10.0;
/// The loads the sweeps serve, kg: 200 is the screen's limit.
const CARGAS: [f64; 4] = [60.0, 100.0, 140.0, 200.0];
/// The depths the sweeps draw.
const PROFUNDIDADES: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// The sheet's top, pt (the mockup's `.hoja`).
const HOJA_PT: f64 = 578.0;
/// The sheet's side margins, pt.
const MARGEN_PT: f64 = 34.0;
/// The sheet's top corners, pt.
const RADIO_PT: f64 = 22.0;
/// The handle: its top, width, height, pt.
const ASA_PT: (f64, f64, f64) = (588.0, 40.0, 4.0);
/// The header band holding the title and the close button, pt.
const CABECERA_PT: (f64, f64) = (600.0, 644.0);
/// The close button's side, pt.
const BOTON_PT: f64 = 44.0;
/// The cross's stroke, pt.
const CRUZ_PT: f64 = 2.0;
/// No text's baseline below this, pt: the canvas's foot less a margin.
const PIE_PT: f64 = 810.0;
/// The read text's lines, pt (16 pt at 1.3).
const LINEA_PT: f64 = 20.8;

/// Every group of the figure.
const GRUPOS: [Grupo; 12] = Grupo::TODOS;

/// Every resisting group the library serves.
const RESISTENTES: [GrupoResistente; 12] = [
    GrupoResistente::HipExtensors,
    GrupoResistente::HipFlexors,
    GrupoResistente::KneeExtensors,
    GrupoResistente::KneeFlexors,
    GrupoResistente::PlantarFlexors,
    GrupoResistente::Dorsiflexors,
    GrupoResistente::SpinalErectors,
    GrupoResistente::Abdominals,
    GrupoResistente::ElbowFlexors,
    GrupoResistente::ElbowExtensors,
    GrupoResistente::ShoulderFlexors,
    GrupoResistente::ShoulderExtensors,
];

/// A palette token by name (the crate's own constants are private).
fn token(nombre: &str) -> Rgb {
    tokens::TODOS
        .iter()
        .find(|(n, _)| *n == nombre)
        .map_or_else(|| panic!("«{nombre}» is a palette token"), |&(_, c)| c)
}

fn hueso() -> Rgb {
    token("bone")
}

fn gris() -> Rgb {
    token("monito-gris")
}

fn dial() -> Rgb {
    token("monito-dial-apagado")
}

fn marino() -> Rgb {
    token("monito-marino")
}

// --------------------------------------------------------------- states --

/// The complete standard-body squat at `kg`, computed once per load.
fn completa(kg: f64) -> Respuesta {
    static RESPUESTAS: OnceLock<Vec<Respuesta>> = OnceLock::new();
    let todas = RESPUESTAS.get_or_init(|| CARGAS.iter().map(|&kg| servido::completa(kg)).collect());
    let i = CARGAS
        .iter()
        .position(|&c| c.to_bits() == kg.to_bits())
        .expect("premise: one of CARGAS");
    todas[i].clone()
}

/// The squat served at `kg` in `modo` and `capa`, at depth `k`.
fn estado(modo: Modo, kg: f64, capa: Capa, k: f64) -> Estado {
    let abierto = Estado::nuevo("back_squat", kg, modo)
        .expect("the squat opens")
        .0;
    let e = servir(&abierto, completa(kg), 0.0);
    let e = hacer(&e, Accion::Capa(capa), 0.0);
    hacer(&e, Accion::Profundidad(k), 0.0)
}

/// The app's muscle layer at 100 kg and depth `k`, `g`'s card open.
fn abierta(g: Grupo, kg: f64, k: f64) -> Estado {
    hacer(
        &estado(Modo::App, kg, Capa::Musculo, k),
        Accion::Elegir(Some(g)),
        0.0,
    )
}

/// `accion` applied; its effects, which must be none.
fn sin_efectos(e: &Estado, accion: Accion) -> Estado {
    let (nuevo, efectos) = aplicar(e, accion, 0.0).expect("accepted");
    assert!(efectos.is_empty(), "the card asks the host for nothing");
    nuevo
}

// --------------------------------------------------------------- pieces --

/// A text piece, read.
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

/// The texts in `cara` at `pt`.
fn en(ps: &[Pieza], cara: Cara, pt: f64) -> Vec<Txt<'_>> {
    textos_de(ps)
        .into_iter()
        .filter(|t| t.cara == cara && casi(t.pt, pt))
        .collect()
}

/// The one text in `cara` at `pt`.
fn el(ps: &[Pieza], cara: Cara, pt: f64) -> Txt<'_> {
    let mut v = en(ps, cara, pt);
    assert_eq!(v.len(), 1, "one text in {cara:?} {pt} pt: {v:?}");
    v.remove(0)
}

/// The lines of the read text (Saira 16 pt) in reading order: each line's
/// runs joined left to right; and the texts in `bone` among them.
fn lineas(ps: &[Pieza]) -> (Vec<String>, Vec<String>) {
    let mut ts = en(ps, Cara::Saira, 16.0);
    ts.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let mut lineas: Vec<(f64, String)> = Vec::new();
    for t in &ts {
        match lineas.last_mut() {
            Some((y, s)) if casi(*y, t.y) => s.push_str(t.texto),
            _ => lineas.push((t.y, t.texto.to_owned())),
        }
    }
    let resaltadas = ts
        .iter()
        .filter(|t| t.color == hueso())
        .map(|t| t.texto.to_owned())
        .collect();
    (lineas.into_iter().map(|(_, s)| s).collect(), resaltadas)
}

/// A text's right edge, px (every card text aligns left).
fn derecha_de(t: &Txt<'_>) -> f64 {
    t.x + ancho(t.texto, t.cara, t.pt) * ESCALA
}

fn casi(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// The card's number and unit as the board writes them: the board row's
/// text for `art` in `ps_tablero`.
fn fila_del_tablero(e: &Estado, art: Articulacion) -> String {
    let ps = tablero::piezas(e, T);
    let etiqueta = textos::fila(art, Capa::Musculo);
    let fila = textos_de(&ps)
        .into_iter()
        .find(|t| t.texto == etiqueta)
        .unwrap_or_else(|| panic!("premise: the board has the {art:?} row"))
        .y;
    textos_de(&ps)
        .into_iter()
        .find(|t| casi(t.y, fila) && t.cara == Cara::Mono && t.alinea == Align::Left)
        .expect("the row's number")
        .texto
        .to_owned()
}

/// The posture the frame drawn at `T` is served at.
fn postura(e: &Estado) -> Option<Posicion> {
    let r = e.lugar.vigente.as_deref().expect("premise: an answer");
    let i = tempo::cuadro_en(e, T).expect("premise: a drawn frame");
    r.rango.frames[i].assumptions.iter().find_map(|s| match s {
        Supuesto::SinglePosture { at } => Some(*at),
        _ => None,
    })
}

// ---------------------------------------------------------------- state --

#[test]
fn elegir_opens_a_group_s_card_in_the_app_s_muscle_layer() {
    let e = estado(Modo::App, 100.0, Capa::Musculo, 1.0);
    assert_eq!(e.tarjeta, None, "it opens closed");
    for g in GRUPOS {
        assert_eq!(sin_efectos(&e, Accion::Elegir(Some(g))).tarjeta, Some(g));
    }
}

#[test]
fn elegir_another_group_replaces_the_card_and_none_closes_it() {
    let e = abierta(Grupo::Gluteo, 100.0, 1.0);
    let e = sin_efectos(&e, Accion::Elegir(Some(Grupo::Cuadriceps)));
    assert_eq!(e.tarjeta, Some(Grupo::Cuadriceps));
    assert_eq!(sin_efectos(&e, Accion::Elegir(None)).tarjeta, None);
}

#[test]
fn elegir_outside_the_muscle_layer_or_in_a_reel_changes_nothing() {
    for (modo, capa) in [
        (Modo::App, Capa::Piel),
        (Modo::App, Capa::RayosX),
        (Modo::Reel, Capa::Musculo),
        (Modo::Reel, Capa::Piel),
    ] {
        let e = estado(modo, 100.0, capa, 1.0);
        assert_eq!(
            sin_efectos(&e, Accion::Elegir(Some(Grupo::Gluteo))),
            e,
            "{modo:?} {capa:?}: no card"
        );
    }
}

#[test]
fn a_layer_change_closes_the_card_and_the_same_layer_keeps_it() {
    let e = abierta(Grupo::Gluteo, 100.0, 1.0);
    assert_eq!(
        sin_efectos(&e, Accion::Capa(Capa::Musculo)).tarjeta,
        Some(Grupo::Gluteo)
    );
    for capa in [Capa::Piel, Capa::RayosX] {
        let fuera = sin_efectos(&e, Accion::Capa(capa));
        assert_eq!(fuera.tarjeta, None, "{capa:?} closes it");
        let vuelta = sin_efectos(&fuera, Accion::Capa(Capa::Musculo));
        assert_eq!(vuelta.tarjeta, None, "coming back does not reopen it");
    }
}

#[test]
fn a_new_load_keeps_the_card_open() {
    let e = abierta(Grupo::Cuadriceps, 100.0, 1.0);
    let (e, _) = aplicar(&e, Accion::Carga(140.0), 0.0).expect("accepted");
    assert_eq!(e.tarjeta, Some(Grupo::Cuadriceps));
}

// ---------------------------------------------------------------- texts --

#[test]
fn every_group_s_card_is_coloured_exactly_as_the_two_joint_table_colours_it() {
    let coloreado = |g: Grupo| {
        RESISTENTES
            .iter()
            .any(|&r| estudio::grupos::fila(r).color == Some(g))
    };
    for g in GRUPOS {
        match textos::tarjeta(g) {
            Tarjeta::Color { articulacion, .. } => {
                let extensores = match articulacion {
                    Articulacion::Hip => GrupoResistente::HipExtensors,
                    Articulacion::Knee => GrupoResistente::KneeExtensors,
                    otra => panic!("{g:?}: no leg extensor at {otra:?}"),
                };
                assert_eq!(
                    estudio::grupos::fila(extensores).color,
                    Some(g),
                    "{g:?} takes {articulacion:?}'s colour"
                );
            }
            Tarjeta::SinColor(_) => assert!(!coloreado(g), "{g:?} is coloured by §2.7"),
        }
    }
}

#[test]
fn the_coloured_cards_say_fisico_s_texts_without_the_rectus_femoris() {
    let Tarjeta::Color {
        articulacion,
        donde,
        momento,
        nota,
    } = textos::tarjeta(Grupo::Gluteo)
    else {
        panic!("the glúteo is coloured")
    };
    assert_eq!(articulacion, Articulacion::Hip);
    assert_eq!(donde, "Atrás de la cadera. Extiende la cadera.");
    assert_eq!(momento, "MOMENTO EN LAS DOS CADERAS");
    assert_eq!(
        nota,
        [
            ("Es lo que ", false),
            ("piden las caderas", true),
            (
                ", no lo que trabaja el glúteo. También las extienden los isquiotibiales y el aductor mayor.",
                false
            ),
        ]
    );
    let Tarjeta::Color {
        articulacion,
        donde,
        momento,
        nota,
    } = textos::tarjeta(Grupo::Cuadriceps)
    else {
        panic!("the cuádriceps is coloured")
    };
    assert_eq!(articulacion, Articulacion::Knee);
    assert_eq!(
        donde, "Extiende la rodilla.",
        "no rectus femoris line (§2.7)"
    );
    assert_eq!(momento, "MOMENTO EN LAS DOS RODILLAS");
    assert_eq!(
        nota,
        [
            ("Es lo que ", false),
            ("piden las rodillas", true),
            (", no lo que trabaja el cuádriceps.", false),
        ]
    );
}

#[test]
fn the_uncoloured_cards_say_why_as_the_squat_is_served() {
    let sin = |g: Grupo| match textos::tarjeta(g) {
        Tarjeta::SinColor(s) => s,
        Tarjeta::Color { .. } => panic!("{g:?} has no colour"),
    };
    assert_eq!(
        sin(Grupo::Isquiotibiales),
        "Sin color: cruzan la cadera y la rodilla, y el modelo no reparte el momento entre músculos."
    );
    assert_eq!(
        sin(Grupo::Pantorrilla),
        "Sin color por ahora: el tobillo sí se calcula, pero el gemelo también cruza la rodilla."
    );
    for g in [
        Grupo::Biceps,
        Grupo::Triceps,
        Grupo::Deltoides,
        Grupo::Dorsal,
        Grupo::Pectoral,
        Grupo::Trapecio,
        Grupo::Antebrazo,
    ] {
        assert_eq!(
            sin(g),
            "Sin color: la sentadilla no calcula hombro ni codo."
        );
    }
    assert_eq!(
        sin(Grupo::Abdomen),
        "Sin color: el modelo no reparte el momento lumbar entre músculos."
    );
}

#[test]
fn the_squat_serves_the_ankle_and_the_lumbar_the_corrected_texts_rely_on() {
    let e = estado(Modo::App, 100.0, Capa::Musculo, 1.0);
    let r = e.lugar.vigente.as_deref().expect("served");
    for f in &r.rango.frames {
        let juntas: Vec<_> = f.moments.iter().map(|m| m.joint).collect();
        for art in [Articulacion::Ankle, Articulacion::Lumbar] {
            assert!(juntas.contains(&art), "{art:?} is served");
        }
        for art in [Articulacion::Shoulder, Articulacion::Elbow] {
            assert!(!juntas.contains(&art), "{art:?} is not served");
        }
    }
}

#[test]
fn every_group_has_a_name_in_capitals() {
    let nombres: Vec<&str> = GRUPOS.iter().map(|&g| textos::nombre(g)).collect();
    assert_eq!(
        nombres,
        [
            "DELTOIDES",
            "PECTORAL",
            "DORSAL",
            "TRAPECIO",
            "BÍCEPS",
            "TRÍCEPS",
            "ANTEBRAZO",
            "ABDOMEN",
            "GLÚTEO",
            "CUÁDRICEPS",
            "ISQUIOTIBIALES",
            "PANTORRILLA",
        ]
    );
}

#[test]
fn the_qualifier_names_the_served_posture_and_its_provenance() {
    assert_eq!(
        textos::postura(Some(Posicion::Parallel)),
        "en el fondo · calculado"
    );
    assert_eq!(
        textos::postura(Some(Posicion::Upright)),
        "arriba · calculado"
    );
    assert_eq!(
        textos::postura(Some(Posicion::Partial)),
        "en esta postura · calculado"
    );
    assert_eq!(textos::postura(None), "calculado");
}

#[test]
fn every_text_a_card_draws_comes_from_todos_so_ac20_s_scans_cover_it() {
    // A drawn text is a whole fixed string, a wrapped line or a coloured run
    // of one, or the served number and its unit.
    let lista = textos::todos();
    let es_numero = |s: &str| s.chars().all(|c| c.is_ascii_digit() || c == '\u{202F}');
    for g in GRUPOS {
        for k in [0.0, 0.5, 1.0] {
            for t in textos_de(&tarjeta::piezas(&abierta(g, 100.0, k), T)) {
                let s = t.texto.trim();
                assert!(
                    es_numero(s) || s == "N·m" || lista.iter().any(|l| l.contains(s)),
                    "{g:?} k = {k}: «{s}» is not from textos::todos()"
                );
            }
        }
    }
}

#[test]
fn no_card_text_names_the_rectus_femoris() {
    for s in textos::todos() {
        assert!(!s.to_lowercase().contains("recto femoral"), "«{s}»");
    }
}

// --------------------------------------------------------------- number --

#[test]
fn a_coloured_card_s_number_is_its_board_row_at_every_depth_and_load() {
    for (g, art) in [
        (Grupo::Gluteo, Articulacion::Hip),
        (Grupo::Cuadriceps, Articulacion::Knee),
    ] {
        for kg in CARGAS {
            for k in PROFUNDIDADES {
                let e = abierta(g, kg, k);
                let ps = tarjeta::piezas(&e, T);
                let numero = el(&ps, Cara::Mono, 40.0);
                let unidad = el(&ps, Cara::Mono, 22.0);
                assert_eq!(unidad.texto, "N·m");
                assert_eq!(
                    format!("{}\u{202F}{}", numero.texto, unidad.texto),
                    fila_del_tablero(&e, art),
                    "{g:?} at {kg} kg, k = {k}"
                );
                assert!(numero
                    .texto
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_digit()));
                assert_eq!(numero.color, hueso());
            }
        }
    }
}

#[test]
fn the_qualifier_follows_the_drawn_frame_s_posture() {
    let mut vistas = Vec::new();
    for k in PROFUNDIDADES {
        let e = abierta(Grupo::Cuadriceps, 100.0, k);
        let at = postura(&e);
        vistas.push(at);
        let ps = tarjeta::piezas(&e, T);
        let (lineas, _) = lineas(&ps);
        assert!(
            lineas.contains(&textos::postura(at)),
            "k = {k}: «{}» in {lineas:?}",
            textos::postura(at)
        );
    }
    assert!(
        vistas.contains(&Some(Posicion::Upright)),
        "premise: k = 0 is upright"
    );
    assert!(
        vistas.contains(&Some(Posicion::Parallel)),
        "premise: k = 1 is parallel"
    );
}

// ----------------------------------------------------------- the sheet --

#[test]
fn the_sheet_spans_the_width_from_578_pt_past_the_canvas_foot() {
    let ps = tarjeta::piezas(&abierta(Grupo::Isquiotibiales, 100.0, 1.0), T);
    let Some(Pieza::Fondo {
        x_px,
        y_px: y,
        ancho_px,
        alto_px,
        radio_px,
        relleno,
        borde,
    }) = ps.first()
    else {
        panic!("the sheet comes first: {:?}", ps.first())
    };
    assert!(casi(*x_px, 0.0) && casi(*ancho_px, LIENZO_APP.0));
    assert!(casi(*y, y_px(HOJA_PT)));
    assert!(casi(*radio_px, tam_px(RADIO_PT)));
    assert!(
        y + alto_px >= LIENZO_APP.1 + radio_px - 1e-6,
        "its bottom corners fall below the canvas"
    );
    assert_eq!(*relleno, Some(dial()));
    assert_eq!(*borde, None);
}

#[test]
fn the_handle_is_centred_half_grey_over_the_sheet() {
    let ps = tarjeta::piezas(&abierta(Grupo::Gluteo, 100.0, 1.0), T);
    let (arriba, w, h) = ASA_PT;
    let mezcla = |a: u8, b: u8| f64::midpoint(f64::from(a), f64::from(b)).round();
    let asa = ps
        .iter()
        .find_map(|p| match p {
            Pieza::Fondo {
                x_px,
                y_px: y,
                ancho_px,
                alto_px,
                relleno: Some(c),
                ..
            } if casi(*alto_px, tam_px(h)) => Some((*x_px, *y, *ancho_px, *c)),
            _ => None,
        })
        .expect("the handle");
    assert!(casi(asa.0, (LIENZO_APP.0 - tam_px(w)) / 2.0));
    assert!(casi(asa.1, y_px(arriba)));
    assert!(casi(asa.2, tam_px(w)));
    let (d, g) = (dial(), gris());
    assert_eq!(
        (f64::from(asa.3.r), f64::from(asa.3.g), f64::from(asa.3.b)),
        (mezcla(d.r, g.r), mezcla(d.g, g.g), mezcla(d.b, g.b))
    );
}

#[test]
fn the_close_button_is_a_navy_circle_at_the_right_margin_with_a_bone_cross() {
    let ps = tarjeta::piezas(&abierta(Grupo::Gluteo, 100.0, 1.0), T);
    let lado = tam_px(BOTON_PT);
    let (x, y) = ps
        .iter()
        .find_map(|p| match p {
            Pieza::Fondo {
                x_px,
                y_px,
                ancho_px,
                alto_px,
                radio_px,
                relleno: Some(c),
                ..
            } if casi(*ancho_px, lado) && casi(*alto_px, lado) && *c == marino() => {
                assert!(casi(*radio_px, lado / 2.0), "round");
                Some((*x_px, *y_px))
            }
            _ => None,
        })
        .expect("the close button");
    assert!(casi(x + lado, LIENZO_APP.0 - tam_px(MARGEN_PT)));
    assert!(casi(y, y_px(CABECERA_PT.0)) && casi(y + lado, y_px(CABECERA_PT.1)));
    let centro = (x + lado / 2.0, y + lado / 2.0);
    let trazos: Vec<_> = ps
        .iter()
        .filter_map(|p| match p {
            Pieza::Trazo {
                desde_px,
                hasta_px,
                ancho_px,
                color,
            } => Some((*desde_px, *hasta_px, *ancho_px, *color)),
            _ => None,
        })
        .collect();
    assert_eq!(trazos.len(), 2, "a cross is two strokes");
    for (a, b, w, c) in trazos {
        assert_eq!(c, hueso());
        assert!(casi(w, tam_px(CRUZ_PT)));
        assert!(casi(f64::midpoint(a.0, b.0), centro.0) && casi(f64::midpoint(a.1, b.1), centro.1));
        for p in [a, b] {
            assert!(
                (p.0 - centro.0).hypot(p.1 - centro.1) < lado / 2.0,
                "inside the button"
            );
        }
        assert!(casi((b.0 - a.0).abs(), (b.1 - a.1).abs()), "a diagonal");
    }
}

#[test]
fn the_title_is_the_group_s_name_in_the_header_clear_of_the_button() {
    for g in GRUPOS {
        let ps = tarjeta::piezas(&abierta(g, 100.0, 1.0), T);
        let t = el(&ps, Cara::SairaCondensada, 32.0);
        assert_eq!(t.texto, textos::nombre(g));
        assert_eq!(t.color, hueso());
        assert!(casi(t.x, tam_px(MARGEN_PT)));
        assert!(t.y > y_px(CABECERA_PT.0) && t.y < y_px(CABECERA_PT.1));
        assert!(
            derecha_de(&t) < LIENZO_APP.0 - tam_px(MARGEN_PT + BOTON_PT),
            "{g:?}: the title meets the button"
        );
    }
}

#[test]
fn a_coloured_card_reads_where_the_joint_the_number_and_the_note_in_order() {
    let e = abierta(Grupo::Gluteo, 100.0, 1.0);
    let ps = tarjeta::piezas(&e, T);
    let (lineas, resaltadas) = lineas(&ps);
    let leido = lineas.join(" ");
    let nota = "Es lo que piden las caderas, no lo que trabaja el glúteo. \
                También las extienden los isquiotibiales y el aductor mayor.";
    let calificador = textos::postura(postura(&e));
    assert_eq!(
        leido,
        format!("Atrás de la cadera. Extiende la cadera. {calificador} {nota}")
    );
    assert_eq!(resaltadas.join(" "), "piden las caderas");
    let art = el(&ps, Cara::Mono, 16.0);
    assert_eq!(art.texto, "MOMENTO EN LAS DOS CADERAS");
    assert_eq!(art.color, hueso());
    let numero = el(&ps, Cara::Mono, 40.0);
    let unidad = el(&ps, Cara::Mono, 22.0);
    let q = textos_de(&ps)
        .into_iter()
        .find(|t| t.texto == calificador)
        .expect("the qualifier");
    let donde = textos_de(&ps)
        .into_iter()
        .find(|t| t.texto.starts_with("Atrás"))
        .expect("where");
    let nota1 = textos_de(&ps)
        .into_iter()
        .find(|t| t.texto.starts_with("Es lo que"))
        .expect("the note");
    assert!(
        donde.y < art.y && art.y < numero.y && numero.y < nota1.y,
        "top down"
    );
    assert!(
        casi(unidad.y, numero.y) && casi(q.y, numero.y),
        "one baseline"
    );
    assert!(
        derecha_de(&numero) < unidad.x && derecha_de(&unidad) < q.x,
        "left to right"
    );
    assert_eq!(q.color, gris());
    assert_eq!(donde.color, gris());
}

#[test]
fn an_uncoloured_card_is_its_title_and_why() {
    for g in GRUPOS {
        let Tarjeta::SinColor(por_que) = textos::tarjeta(g) else {
            continue;
        };
        let ps = tarjeta::piezas(&abierta(g, 100.0, 1.0), T);
        assert_eq!(lineas(&ps).0.join(" "), por_que, "{g:?}");
        assert!(en(&ps, Cara::Mono, 40.0).is_empty(), "{g:?}: no number");
        assert!(en(&ps, Cara::Mono, 16.0).is_empty(), "{g:?}: no joint");
    }
}

#[test]
fn every_text_lies_inside_the_sheet_and_its_margins_at_every_load_and_depth() {
    for g in GRUPOS {
        for kg in CARGAS {
            for k in [0.0, 0.5, 1.0] {
                let ps = tarjeta::piezas(&abierta(g, kg, k), T);
                assert!(!ps.is_empty(), "{g:?} {kg} {k}: a card");
                for t in textos_de(&ps) {
                    let que = format!("{g:?} {kg} kg k = {k}: «{}»", t.texto);
                    assert_eq!(t.alinea, Align::Left, "{que}");
                    assert!(t.x >= tam_px(MARGEN_PT) - 1e-6, "{que}: left margin");
                    assert!(
                        derecha_de(&t) <= LIENZO_APP.0 - tam_px(MARGEN_PT) + 1e-6,
                        "{que}: right margin"
                    );
                    assert!(
                        t.y - tam_px(t.pt) > y_px(HOJA_PT),
                        "{que}: under the sheet's top"
                    );
                    assert!(t.y <= y_px(PIE_PT), "{que}: above the foot");
                }
            }
        }
    }
}

#[test]
fn the_read_text_wraps_on_spaces_at_its_line_height() {
    for g in GRUPOS {
        let ps = tarjeta::piezas(&abierta(g, 100.0, 1.0), T);
        let mut ys: Vec<f64> = en(&ps, Cara::Saira, 16.0).iter().map(|t| t.y).collect();
        ys.sort_by(f64::total_cmp);
        ys.dedup_by(|a, b| casi(*a, *b));
        let (lineas, _) = lineas(&ps);
        let por_que = match textos::tarjeta(g) {
            Tarjeta::SinColor(s) => s,
            Tarjeta::Color { .. } => continue,
        };
        assert!(lineas.len() > 1, "{g:?}: premise, it wraps");
        for l in &lineas {
            assert!(
                !l.starts_with(' ') && !l.ends_with(' '),
                "{g:?}: «{l}» trimmed"
            );
        }
        assert_eq!(lineas.join(" "), por_que, "{g:?}: no word split");
        for w in ys.windows(2) {
            assert!(casi(w[1] - w[0], tam_px(LINEA_PT)), "{g:?}: {ys:?}");
        }
    }
}

// ------------------------------------------------------ when it is drawn --

#[test]
fn no_card_when_closed_outside_the_muscle_layer_in_a_reel_or_before_an_answer() {
    assert!(tarjeta::piezas(&estado(Modo::App, 100.0, Capa::Musculo, 1.0), T).is_empty());
    for (modo, capa) in [
        (Modo::App, Capa::Piel),
        (Modo::App, Capa::RayosX),
        (Modo::Reel, Capa::Musculo),
    ] {
        // The fields are readable: set one by hand to check the drawing's
        // own guard, not only the action's.
        let mut e = estado(modo, 100.0, capa, 1.0);
        e.tarjeta = Some(Grupo::Gluteo);
        assert!(tarjeta::piezas(&e, T).is_empty(), "{modo:?} {capa:?}");
    }
    let mut sin_respuesta = Estado::nuevo("back_squat", 100.0, Modo::App)
        .expect("opens")
        .0;
    sin_respuesta = hacer(&sin_respuesta, Accion::Capa(Capa::Musculo), 0.0);
    sin_respuesta = hacer(&sin_respuesta, Accion::Elegir(Some(Grupo::Gluteo)), 0.0);
    assert!(tarjeta::piezas(&sin_respuesta, T).is_empty());
}

#[test]
fn cuadro_draws_the_card_last_over_the_board() {
    let cerrada = estado(Modo::App, 100.0, Capa::Musculo, 1.0);
    let abierta = hacer(&cerrada, Accion::Elegir(Some(Grupo::Cuadriceps)), 0.0);
    // Opening a card changes the pill (69-g2a): compare with it changed.
    let mut cerrada = cerrada;
    cerrada.tocado = true;
    let mut esperado = cuadro(&cerrada, T);
    esperado.extend(dibujar(&tarjeta::piezas(&abierta, T)));
    assert_eq!(cuadro(&abierta, T), esperado);
}

#[test]
fn equal_states_give_equal_cards() {
    let a = abierta(Grupo::Gluteo, 100.0, 0.5);
    let b = abierta(Grupo::Gluteo, 100.0, 0.5);
    assert_eq!(tarjeta::piezas(&a, T), tarjeta::piezas(&b, T));
}

#[test]
fn a_stroke_is_drawn_as_one_open_path_of_its_width_and_colour() {
    let prims = dibujar(&[Pieza::Trazo {
        desde_px: (100.0, 200.0),
        hasta_px: (130.0, 230.0),
        ancho_px: 6.0,
        color: hueso(),
    }]);
    let [motoreel::Prim2::Path { subpaths, style }] = prims.as_slice() else {
        panic!("one path: {prims:?}")
    };
    assert_eq!(subpaths.len(), 1);
    assert!(!subpaths[0].closed);
    assert_eq!(subpaths[0].segs.len(), 1);
    assert_eq!(style.stroke, hueso());
    assert!(casi(style.width * ESCALA, 6.0));
    assert!(style.fill.is_none());
}

#[test]
fn a_degenerate_stroke_draws_without_panicking() {
    for p in [
        Pieza::Trazo {
            desde_px: (10.0, 10.0),
            hasta_px: (10.0, 10.0),
            ancho_px: 0.0,
            color: gris(),
        },
        Pieza::Trazo {
            desde_px: (-1e9, 1e9),
            hasta_px: (1e9, -1e9),
            ancho_px: -3.0,
            color: gris(),
        },
    ] {
        assert_eq!(dibujar(&[p]).len(), 1);
    }
}

// ------------------------------------------------- beyond the squat's own --

/// The standard squat at 100 kg with its served range changed by `cambio`,
/// in the app's `Musculo` at depth `k`, `g`'s card open.
fn mutada(grupo: Grupo, k: f64, cambio: impl FnOnce(&mut serde_json::Value)) -> Estado {
    let (descripcion, rango_core) = comun::sentadilla(100.0, &[]);
    let mut rango: serde_json::Value =
        serde_json::from_str(&comun::a_json(&rango_core)).expect("the core's JSON");
    cambio(&mut rango);
    let respuesta = Respuesta::de_json(&comun::a_json(&descripcion), &rango.to_string())
        .expect("the changed squat still parses");
    let abierto = Estado::nuevo("back_squat", 100.0, Modo::App)
        .expect("the squat opens")
        .0;
    let e = servir(&abierto, respuesta, 0.0);
    let e = hacer(&e, Accion::Capa(Capa::Musculo), 0.0);
    let e = hacer(&e, Accion::Profundidad(k), 0.0);
    hacer(&e, Accion::Elegir(Some(grupo)), 0.0)
}

/// Every frame's `joint` moment set to `nm`, resisted by its extensors.
fn fijar(rango: &mut serde_json::Value, joint: &str, resisting: &str, nm: f64) {
    for cuadro in rango["frames"].as_array_mut().expect("frames") {
        for m in cuadro["moments"].as_array_mut().expect("moments") {
            if m["joint"] == joint {
                m["moment"] = nm.into();
                m["resisting"] = resisting.into();
            }
        }
    }
}

#[test]
fn a_four_digit_number_moves_the_qualifier_to_its_own_line_within_the_margins() {
    // A heavy lifter's own body may pass 1 000 N·m (AC16 shows the real
    // number); Mono's digits are all one width, so 8 888 is the widest.
    for (g, joint, resisting) in [
        (Grupo::Cuadriceps, "knee", "knee_extensors"),
        (Grupo::Gluteo, "hip", "hip_extensors"),
    ] {
        let e = mutada(g, 0.5, |r| fijar(r, joint, resisting, 8888.0));
        assert_eq!(
            postura(&e),
            Some(Posicion::Partial),
            "premise: the longest qualifier"
        );
        let ps = tarjeta::piezas(&e, T);
        let numero = el(&ps, Cara::Mono, 40.0);
        assert_eq!(numero.texto, "8\u{202F}888");
        let q = textos_de(&ps)
            .into_iter()
            .find(|t| t.texto == textos::postura(Some(Posicion::Partial)))
            .expect("the qualifier");
        assert!(casi(q.x, tam_px(MARGEN_PT)), "{g:?}: at the left margin");
        assert!(
            casi(q.y - numero.y, tam_px(LINEA_PT)),
            "{g:?}: one line under the number"
        );
        for t in textos_de(&ps) {
            assert!(
                derecha_de(&t) <= LIENZO_APP.0 - tam_px(MARGEN_PT) + 1e-6,
                "{g:?}: «{}» past the right margin",
                t.texto
            );
            // Under the standard body the text ends above 810 pt; here the
            // glúteo's note may reach into the foot's margin, on the canvas.
            assert!(
                t.y + tam_px(0.25 * t.pt) <= LIENZO_APP.1,
                "{g:?}: «{}» off the canvas",
                t.texto
            );
        }
    }
}

#[test]
fn a_coloured_group_whose_joint_is_not_served_draws_no_card() {
    let e = mutada(Grupo::Cuadriceps, 1.0, |r| {
        for cuadro in r["frames"].as_array_mut().expect("frames") {
            cuadro["moments"]
                .as_array_mut()
                .expect("moments")
                .retain(|m| m["joint"] != "knee");
        }
    });
    assert_eq!(e.tarjeta, Some(Grupo::Cuadriceps), "premise: open");
    assert!(tarjeta::piezas(&e, T).is_empty());
    let gluteo = hacer(&e, Accion::Elegir(Some(Grupo::Gluteo)), 0.0);
    assert!(
        !tarjeta::piezas(&gluteo, T).is_empty(),
        "the hip is still served"
    );
}
