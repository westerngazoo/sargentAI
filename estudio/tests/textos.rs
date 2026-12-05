//! SPEC-0069 §2.7, §2.9, §2.11a, slice 69-f2a — `textos` holds every
//! Spanish string the board shows, written once: the header by layer
//! (R-0069 AC13); the pill, «arrastra para girar» in `Piel` and `RayosX` and
//! «toca un músculo · no es activación» in `Musculo`, which becomes «el color
//! no es activación» after the first touch (69-g2) (AC13); the rows that say
//! both legs (AC15); «fuera de escala» (AC16); the provenance label, which
//! heads the sheet (69-f2b), and its short form «calculado» in the board's
//! legend (AC17, §2.9); the work card's title and note (AC19); the joints'
//! short names for the compact line of the uncoloured moments (§2.7); and the
//! scale and the legend with U+2013 and U+202F (AC21). `todos` lists every
//! fixed one, so AC20's scan (`tests/tablero.rs`) covers them all.

use estudio::textos::{
    corto, escala, fila, leyenda, todos, ARRASTRA, CALCULADO, ENCABEZADO, ENCABEZADO_COLOR,
    FUERA_DE_ESCALA, PASTILLA, PASTILLA_COLOR, PROCEDENCIA, TRABAJO, TRABAJO_NOTA,
};
use estudio::{Articulacion, Capa};

/// The three layers.
const CAPAS: [Capa; 3] = [Capa::Piel, Capa::Musculo, Capa::RayosX];

/// Every joint the library serves.
const ARTICULACIONES: [Articulacion; 6] = [
    Articulacion::Hip,
    Articulacion::Knee,
    Articulacion::Ankle,
    Articulacion::Lumbar,
    Articulacion::Elbow,
    Articulacion::Shoulder,
];

/// What the screen must say while there is colour (AC13).
const NO_ES_ACTIVACION: &str = "no es activación";

// ------------------------------------------------------------ constants --

#[test]
fn the_header_in_the_muscle_layer_says_colour_is_the_joint_s_moment() {
    assert_eq!(ENCABEZADO_COLOR, "COLOR = MOMENTO EN LA ARTICULACIÓN");
}

#[test]
fn the_header_in_the_other_layers_names_the_joint_s_moment_only() {
    assert_eq!(ENCABEZADO, "MOMENTO EN LA ARTICULACIÓN");
    assert!(
        ENCABEZADO_COLOR.ends_with(ENCABEZADO),
        "the two headers say the same thing, one with the colour"
    );
    assert!(!ENCABEZADO.contains("COLOR"), "no colour outside Musculo");
}

#[test]
fn the_pill_without_colour_says_drag_to_turn() {
    assert_eq!(ARRASTRA, "arrastra para girar");
}

#[test]
fn the_muscle_layer_s_pill_says_touch_a_muscle_and_that_it_is_not_activation() {
    assert_eq!(PASTILLA, "toca un músculo · no es activación");
}

#[test]
fn the_muscle_layer_s_pill_after_a_touch_says_the_colour_is_not_activation() {
    assert_eq!(PASTILLA_COLOR, "el color no es activación");
}

#[test]
fn both_muscle_layer_pills_say_it_is_not_activation_and_differ() {
    for pill in [PASTILLA, PASTILLA_COLOR] {
        assert!(pill.contains(NO_ES_ACTIVACION), "{pill:?}");
    }
    assert_ne!(PASTILLA, PASTILLA_COLOR);
}

#[test]
fn the_three_pills_differ() {
    assert_ne!(ARRASTRA, PASTILLA);
    assert_ne!(ARRASTRA, PASTILLA_COLOR);
}

#[test]
fn an_over_scale_bar_is_marked_fuera_de_escala() {
    assert_eq!(FUERA_DE_ESCALA, "fuera de escala");
}

#[test]
fn the_work_card_s_title_says_the_work_in_the_rise() {
    assert_eq!(TRABAJO, "TRABAJO EN LA SUBIDA");
}

#[test]
fn the_work_card_s_note_says_the_bar_only_and_calculated() {
    assert_eq!(TRABAJO_NOTA, "solo la barra · calculado");
    assert!(TRABAJO_NOTA.ends_with(CALCULADO), "{TRABAJO_NOTA:?}");
}

#[test]
fn the_provenance_label_is_the_owner_s() {
    assert_eq!(PROCEDENCIA, "calculado con un modelo de cuerpos rígidos");
}

#[test]
fn the_provenance_s_short_form_is_calculated() {
    assert_eq!(CALCULADO, "calculado");
    assert!(
        PROCEDENCIA.starts_with(CALCULADO),
        "the short form is the label's first word"
    );
}

// ----------------------------------------------------------------- fila --

#[test]
fn the_hip_row_says_both_hips_and_names_the_glute_in_the_muscle_layer() {
    assert_eq!(fila(Articulacion::Hip, Capa::Musculo), "2 CADERAS · GLÚTEO");
    assert_eq!(fila(Articulacion::Hip, Capa::Piel), "2 CADERAS");
    assert_eq!(fila(Articulacion::Hip, Capa::RayosX), "2 CADERAS");
}

#[test]
fn the_knee_row_says_both_knees_and_names_the_quadriceps_in_the_muscle_layer() {
    assert_eq!(
        fila(Articulacion::Knee, Capa::Musculo),
        "2 RODILLAS · CUÁDRICEPS"
    );
    assert_eq!(fila(Articulacion::Knee, Capa::Piel), "2 RODILLAS");
    assert_eq!(fila(Articulacion::Knee, Capa::RayosX), "2 RODILLAS");
}

#[test]
fn a_leg_row_never_names_a_group_outside_the_muscle_layer() {
    for art in [Articulacion::Hip, Articulacion::Knee] {
        for capa in [Capa::Piel, Capa::RayosX] {
            let s = fila(art, capa);
            assert!(!s.contains('·'), "{art:?} in {capa:?}: {s:?}");
        }
        assert!(
            fila(art, Capa::Musculo).starts_with(&fila(art, Capa::Piel)),
            "{art:?}: the muscle layer adds the group to the same label"
        );
    }
}

#[test]
fn every_leg_row_says_two_legs_in_every_layer() {
    for capa in CAPAS {
        assert!(fila(Articulacion::Hip, capa).starts_with("2 CADERAS"));
        assert!(fila(Articulacion::Knee, capa).starts_with("2 RODILLAS"));
    }
}

// ---------------------------------------------------------------- corto --

#[test]
fn each_joint_has_its_short_name_for_the_compact_line() {
    assert_eq!(corto(Articulacion::Ankle), "2 tobillos");
    assert_eq!(corto(Articulacion::Lumbar), "lumbar");
    assert_eq!(corto(Articulacion::Hip), "2 caderas");
    assert_eq!(corto(Articulacion::Knee), "2 rodillas");
    assert_eq!(corto(Articulacion::Elbow), "codo");
    assert_eq!(corto(Articulacion::Shoulder), "hombro");
}

#[test]
fn no_two_joints_share_a_short_name() {
    for (i, a) in ARTICULACIONES.iter().enumerate() {
        for b in &ARTICULACIONES[i + 1..] {
            assert_ne!(corto(*a), corto(*b), "{a:?} and {b:?}");
        }
    }
}

// --------------------------------------------------------------- escala --

#[test]
fn the_legend_of_the_squat_s_scale_is_0_to_850_newton_metres() {
    assert_eq!(escala(850.0), "0\u{2013}850\u{202F}N·m");
}

#[test]
fn the_legend_follows_the_scale_it_is_given() {
    assert_eq!(escala(500.0), "0\u{2013}500\u{202F}N·m");
    assert_ne!(escala(500.0), escala(850.0));
}

#[test]
fn the_legend_uses_an_en_dash_and_a_thin_space_not_a_hyphen_nor_a_space() {
    let s = escala(850.0);
    assert!(!s.contains('-'), "{s:?}: a hyphen for a range");
    assert!(!s.contains(' '), "{s:?}: an ordinary space before the unit");
    assert!(s.contains('\u{2013}') && s.contains('\u{202F}'), "{s:?}");
}

// -------------------------------------------------------------- leyenda --

#[test]
fn the_board_s_legend_of_the_squat_is_0_to_850_newton_metres_calculated() {
    assert_eq!(leyenda(850.0), "0\u{2013}850\u{202F}N·m · calculado");
}

#[test]
fn the_board_s_legend_is_the_scale_then_calculated() {
    for nm in [500.0, 850.0, 1000.0] {
        assert_eq!(leyenda(nm), format!("{} · {CALCULADO}", escala(nm)), "{nm}");
    }
    assert_ne!(leyenda(500.0), leyenda(850.0));
}

#[test]
fn the_board_s_legend_does_not_carry_the_long_provenance_label() {
    assert!(!leyenda(850.0).contains(PROCEDENCIA));
}

#[test]
fn the_board_s_legend_of_a_thousand_or_more_splits_its_digit_groups() {
    assert_eq!(
        leyenda(1000.0),
        "0\u{2013}1\u{202F}000\u{202F}N·m · calculado"
    );
}

// ---------------------------------------------------------------- todos --

#[test]
fn every_fixed_string_is_in_the_list() {
    let lista = todos();
    let mut esperados: Vec<String> = [
        ENCABEZADO_COLOR,
        ENCABEZADO,
        ARRASTRA,
        PASTILLA,
        PASTILLA_COLOR,
        FUERA_DE_ESCALA,
        TRABAJO,
        TRABAJO_NOTA,
        PROCEDENCIA,
        CALCULADO,
    ]
    .map(str::to_owned)
    .to_vec();
    for art in [Articulacion::Hip, Articulacion::Knee] {
        for capa in CAPAS {
            esperados.push(fila(art, capa));
        }
    }
    esperados.extend(ARTICULACIONES.map(|a| corto(a).to_owned()));
    for s in esperados {
        assert!(lista.contains(&s), "«{s}» is missing from textos::todos()");
    }
}

#[test]
fn no_string_in_the_list_is_empty() {
    for s in todos() {
        assert!(!s.trim().is_empty(), "{s:?}");
    }
}

#[test]
fn a_scale_of_a_thousand_or_more_splits_its_digit_groups() {
    assert_eq!(escala(1000.0), "0\u{2013}1\u{202F}000\u{202F}N·m");
}
