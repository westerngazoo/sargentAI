//! SPEC-0069 §2.11, S-OQ-6 (answered 2026-12-04), slice 69-f2a — the app
//! and the reel draw on two canvases in one coordinate system: the reel on
//! 1080 × 1920 px, the app on 1080 × 2215 px, its app-only band below the
//! reel's 1920 px (`reparto::px` maps image units from the top of either).
//! The compact line of the uncoloured moments is app-only (owner,
//! 2026-12-04): its band, `reparto::SIN_COLOR`, lies inside `SOLO_APP` at
//! 722–738 pt, under the mockup's playback row (600–644 pt) and work card
//! (656–714 pt) (§2.11a, owner, 2026-12-05).

// The layout is constants: these tests pin them, so their assertions are
// constant by design.
#![allow(clippy::assertions_on_constants)]

use estudio::reparto::{
    lienzo, y_px, ESCALA_Y_PROCEDENCIA, LIENZO, LIENZO_APP, LIMITE_REEL_PX, SIN_COLOR, SOLO_APP,
};
use estudio::Modo;

#[test]
fn the_app_s_canvas_is_1080_by_2215_px() {
    assert_eq!(LIENZO_APP.0.to_bits(), 1080.0_f64.to_bits());
    assert_eq!(LIENZO_APP.1.to_bits(), 2215.0_f64.to_bits());
}

#[test]
fn the_reel_s_canvas_stays_1080_by_1920_px() {
    assert_eq!(LIENZO.0.to_bits(), 1080.0_f64.to_bits());
    assert_eq!(LIENZO.1.to_bits(), 1920.0_f64.to_bits());
}

#[test]
fn each_mode_draws_on_its_own_canvas() {
    assert_eq!(lienzo(Modo::App), LIENZO_APP);
    assert_eq!(lienzo(Modo::Reel), LIENZO);
    assert_ne!(lienzo(Modo::App), lienzo(Modo::Reel));
}

#[test]
fn both_canvases_are_equally_wide_and_the_app_s_extra_height_lies_below_the_reel_s() {
    assert_eq!(LIENZO_APP.0.to_bits(), LIENZO.0.to_bits());
    assert!(LIENZO_APP.1 > LIENZO.1);
}

#[test]
fn the_app_s_canvas_holds_its_app_only_band() {
    let pie = y_px(SOLO_APP.hasta_pt);
    assert!(pie <= LIENZO_APP.1, "SOLO_APP ends at {pie} px");
    assert!(
        pie > LIENZO.1,
        "premise of S-OQ-6: the band does not fit the reel's canvas ({pie} px)"
    );
}

/// The work card's foot, pt (SPEC-0069 §2.11a): the compact line lies
/// under it.
const TARJETA_PIE_PT: f64 = 714.0;

#[test]
fn the_compact_line_s_band_is_722_to_738_pt() {
    assert_eq!(SIN_COLOR.desde_pt.to_bits(), 722.0_f64.to_bits());
    assert_eq!(SIN_COLOR.hasta_pt.to_bits(), 738.0_f64.to_bits());
}

#[test]
fn the_compact_line_s_band_is_ordered() {
    assert!(SIN_COLOR.desde_pt <= SIN_COLOR.hasta_pt, "{SIN_COLOR:?}");
}

#[test]
fn the_compact_line_s_band_lies_inside_the_app_only_band() {
    assert!(
        SOLO_APP.desde_pt <= SIN_COLOR.desde_pt && SIN_COLOR.hasta_pt <= SOLO_APP.hasta_pt,
        "{SIN_COLOR:?} is not inside {SOLO_APP:?}"
    );
}

#[test]
fn the_compact_line_s_band_lies_below_the_legend_and_the_reel_limit() {
    assert!(ESCALA_Y_PROCEDENCIA.hasta_pt <= SIN_COLOR.desde_pt);
    assert!(
        y_px(SIN_COLOR.desde_pt) >= LIMITE_REEL_PX,
        "{} px",
        y_px(SIN_COLOR.desde_pt)
    );
}

#[test]
fn the_compact_line_s_band_lies_under_the_work_card() {
    assert!(
        TARJETA_PIE_PT <= SIN_COLOR.desde_pt,
        "{SIN_COLOR:?} reaches the work card (its foot at {TARJETA_PIE_PT} pt)"
    );
    assert!(
        SOLO_APP.desde_pt < SIN_COLOR.desde_pt,
        "{SIN_COLOR:?} takes the top of SOLO_APP, the playback row's"
    );
}
