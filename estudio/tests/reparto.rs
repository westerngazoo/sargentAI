//! SPEC-0069 §2.11, §6 69-f1 — `reparto` holds the layout table of
//! rotorf-sico's `fbf/docs/estudio/README.md` (pt on the phone) and its map
//! to the 1080 × 1920 canvas: a position is `(pt − 44) · 2.769` px, from the
//! 44 pt status bar; a size is `pt · 2.769` px. Read text ≥ 16 pt, labels
//! ≥ 14.5 pt, buttons 44 pt (R-0069 AC21); nothing shared with the reel at
//! or below 1460 px (AC22).

// The layout is constants: these tests pin them, so their assertions are
// constant by design.
#![allow(clippy::assertions_on_constants)]

use estudio::reparto::{
    tam_px, y_px, Franja, BARRA, BARRA_ESTADO_PT, BOTON_PT, CAPAS, ENCABEZADO_PT,
    ESCALA_Y_PROCEDENCIA, ESCENA, ETIQUETA_PT, FIGURA_Y, FILA_CADERA, FILA_RODILLA, LECTURA_PT,
    LIENZO, LIMITE_REEL_PX, PASTILLA, PX_POR_PT, SOLO_APP, TABLERO_PT,
};

/// Rounding in a computed px.
const TOL: f64 = 1e-9;

/// Every band, top to bottom, with its README name.
const FRANJAS: [(&str, Franja); 9] = [
    ("barra de la app", BARRA),
    ("escena", ESCENA),
    ("pastilla de ayuda", PASTILLA),
    ("capas", CAPAS),
    ("fila de cadera", FILA_CADERA),
    ("fila de rodilla", FILA_RODILLA),
    ("escala y procedencia", ESCALA_Y_PROCEDENCIA),
    ("solo app", SOLO_APP),
    // The header is a line, not a band: a band of no height for the checks.
    (
        "encabezado del tablero",
        Franja {
            desde_pt: ENCABEZADO_PT,
            hasta_pt: ENCABEZADO_PT,
        },
    ),
];

/// The bands app and reel share: all but the app-only one.
const COMPARTIDAS: [(&str, Franja); 7] = [
    ("barra de la app", BARRA),
    ("escena", ESCENA),
    ("pastilla de ayuda", PASTILLA),
    ("capas", CAPAS),
    ("fila de cadera", FILA_CADERA),
    ("fila de rodilla", FILA_RODILLA),
    ("escala y procedencia", ESCALA_Y_PROCEDENCIA),
];

/// The bands that stack down the screen without overlapping, in order (the
/// pill sits inside the app bar; the header sits between the layers and the
/// hip row).
const APILADAS: [(&str, Franja); 7] = [
    ("barra de la app", BARRA),
    ("escena", ESCENA),
    ("capas", CAPAS),
    ("fila de cadera", FILA_CADERA),
    ("fila de rodilla", FILA_RODILLA),
    ("escala y procedencia", ESCALA_Y_PROCEDENCIA),
    ("solo app", SOLO_APP),
];

fn assert_casi(a: f64, b: f64, que: &str) {
    assert!((a - b).abs() < TOL, "{que}: {a} is not {b}");
}

fn franja(desde_pt: f64, hasta_pt: f64) -> Franja {
    Franja { desde_pt, hasta_pt }
}

// ------------------------------------------------------------- the map --

#[test]
fn one_pt_is_2_769_px_and_the_status_bar_is_44_pt() {
    assert_eq!(PX_POR_PT.to_bits(), 2.769_f64.to_bits());
    assert_eq!(BARRA_ESTADO_PT.to_bits(), 44.0_f64.to_bits());
}

#[test]
fn the_status_bar_s_foot_is_the_canvas_s_top() {
    assert_casi(y_px(BARRA_ESTADO_PT), 0.0, "44 pt");
}

#[test]
fn the_scene_s_top_is_249_px() {
    assert_casi(y_px(134.0), 249.21, "134 pt");
    assert_eq!(y_px(134.0).round().to_bits(), 249.0_f64.to_bits());
    assert_casi(y_px(392.0), 963.612, "392 pt");
}

#[test]
fn y_px_is_offset_by_the_status_bar_and_scaled_like_a_size() {
    for (a, b) in [(134.0, 392.0), (444.0, 466.0), (44.0, 810.0)] {
        assert_casi(y_px(b) - y_px(a), tam_px(b - a), "a difference");
    }
    for pt in [0.0, 44.0, 600.0] {
        assert_casi(y_px(pt), tam_px(pt - BARRA_ESTADO_PT), "a position");
    }
}

#[test]
fn a_position_above_the_status_bar_s_foot_falls_above_the_canvas() {
    assert!(y_px(0.0) < 0.0, "the status bar is not on the canvas");
}

#[test]
fn a_button_is_121_8_px() {
    assert_casi(tam_px(BOTON_PT), 121.836, "44 pt");
    assert_casi(tam_px(LECTURA_PT), 44.304, "16 pt");
    assert_casi(tam_px(0.0), 0.0, "0 pt");
}

// ----------------------------------------------------------- the sizes --

#[test]
fn the_sizes_are_the_readme_s() {
    assert_eq!(LECTURA_PT.to_bits(), 16.0_f64.to_bits());
    assert_eq!(ETIQUETA_PT.to_bits(), 14.5_f64.to_bits());
    assert_eq!(TABLERO_PT.to_bits(), 15.2_f64.to_bits());
    assert_eq!(BOTON_PT.to_bits(), 44.0_f64.to_bits());
}

#[test]
fn read_text_is_at_least_16_pt_and_labels_at_least_14_5_pt() {
    assert!(LECTURA_PT >= 16.0);
    assert!(ETIQUETA_PT >= 14.5);
    assert!(TABLERO_PT >= ETIQUETA_PT, "the board header is a label");
}

// ----------------------------------------------------------- the bands --

#[test]
fn the_bands_are_the_readme_s_table() {
    assert_eq!(BARRA, franja(44.0, 131.0));
    assert_eq!(ESCENA, franja(134.0, 392.0));
    assert_eq!(PASTILLA, franja(96.0, 126.0));
    assert_eq!(CAPAS, franja(392.0, 436.0));
    assert_eq!(ENCABEZADO_PT.to_bits(), 444.0_f64.to_bits());
    assert_eq!(FILA_CADERA, franja(466.0, 504.0));
    assert_eq!(FILA_RODILLA, franja(510.0, 548.0));
    assert_eq!(ESCALA_Y_PROCEDENCIA, franja(554.0, 569.0));
    assert_eq!(SOLO_APP, franja(600.0, 810.0));
    assert_eq!(LIMITE_REEL_PX.to_bits(), 1460.0_f64.to_bits());
}

#[test]
fn every_band_is_ordered() {
    for (nombre, f) in FRANJAS {
        assert!(f.desde_pt <= f.hasta_pt, "{nombre}: {f:?}");
        assert!(
            f.desde_pt >= BARRA_ESTADO_PT,
            "{nombre}: below the status bar"
        );
    }
}

#[test]
fn the_scene_s_band_holds_the_figure_s_region() {
    assert!(
        y_px(ESCENA.desde_pt) <= FIGURA_Y.0,
        "{}",
        y_px(ESCENA.desde_pt)
    );
    assert!(
        y_px(ESCENA.hasta_pt) >= FIGURA_Y.1,
        "{}",
        y_px(ESCENA.hasta_pt)
    );
}

#[test]
fn the_bands_follow_one_another_without_overlap() {
    for par in APILADAS.windows(2) {
        let ((a, fa), (b, fb)) = (par[0], par[1]);
        assert!(fa.hasta_pt <= fb.desde_pt, "{a} {fa:?} overlaps {b} {fb:?}");
    }
}

#[test]
fn the_help_pill_lies_inside_the_app_bar() {
    assert!(BARRA.desde_pt <= PASTILLA.desde_pt && PASTILLA.hasta_pt <= BARRA.hasta_pt);
}

#[test]
fn the_help_pill_lies_outside_the_scene_above_the_figure_s_region() {
    assert!(
        PASTILLA.hasta_pt <= ESCENA.desde_pt,
        "the pill {PASTILLA:?} reaches into the scene {ESCENA:?}"
    );
    assert!(
        y_px(PASTILLA.hasta_pt) <= FIGURA_Y.0,
        "the pill's foot at {} px is below the figure's top {} px",
        y_px(PASTILLA.hasta_pt),
        FIGURA_Y.0
    );
}

#[test]
fn the_board_header_lies_between_the_layers_and_the_hip_row() {
    assert!(CAPAS.hasta_pt <= ENCABEZADO_PT && ENCABEZADO_PT <= FILA_CADERA.desde_pt);
}

#[test]
fn every_shared_band_lies_on_the_canvas_above_the_reel_limit() {
    assert!(LIMITE_REEL_PX > 0.0 && LIMITE_REEL_PX < LIENZO.1);
    for (nombre, f) in COMPARTIDAS {
        let (desde, hasta) = (y_px(f.desde_pt), y_px(f.hasta_pt));
        assert!(desde >= 0.0, "{nombre}: {desde} px");
        assert!(hasta < LIMITE_REEL_PX, "{nombre}: {hasta} px");
    }
}

#[test]
fn the_app_only_band_starts_at_or_below_the_reel_limit() {
    assert!(
        y_px(SOLO_APP.desde_pt) >= LIMITE_REEL_PX,
        "{}",
        y_px(SOLO_APP.desde_pt)
    );
}
