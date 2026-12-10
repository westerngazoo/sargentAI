//! SPEC-0069 §2.10, slice 69-d — the orbit camera and the pelvis order.
//! `pelvis_encima` is true exactly when the camera is behind the figure's
//! frontal plane, azimuth in (90°, 270°) once wrapped, 0° the front
//! (R-0069 AC9). `camara` orbits a centre at a fixed distance and 1° of
//! elevation (AC8): it turns about the vertical through the centre, so what
//! lies on that vertical projects to the same image at every azimuth, and
//! the figure's front faces it at 0°. Its scale, px per metre at the
//! centre, is `colocacion`'s (69-f3): it sizes the image and nothing else,
//! so these tests fix one.
//!
//! Azimuths are radians, as `Estado::azimut` and `camara::envolver` hold
//! them.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

use std::f64::consts::{FRAC_PI_2, TAU};

use estudio::camara::{camara, pelvis_encima};
use estudio::reparto::ESCALA;
use motoreel::{Prim2, Pt2, Scene, Seg, Subpath};

/// The scale the orbit tests draw at, px per metre: the fixed one before
/// 69-f3. The orbit's geometry does not depend on it.
const PX_POR_M: f64 = 300.0;

fn grados(g: f64) -> f64 {
    g.to_radians()
}

/// The image of a vertical segment from `(x, y0)` to `(x, y1)` in the plane
/// z = 0, seen by `camara(centro, azimut, PX_POR_M)`.
fn imagen(centro: [f64; 3], azimut: f64, x: f64, y0: f64, y1: f64) -> (Pt2, Pt2) {
    imagen_a(PX_POR_M, centro, azimut, x, y0, y1)
}

/// [`imagen`] at the scale `px_por_m`.
fn imagen_a(px_por_m: f64, centro: [f64; 3], azimut: f64, x: f64, y0: f64, y1: f64) -> (Pt2, Pt2) {
    let mut escena = Scene::new(1.0);
    escena.camera = camara(centro, azimut, px_por_m);
    escena.add(motoreel::Object::planar(vec![Subpath::new(Pt2 {
        x,
        y: y0,
    })
    .line_to(Pt2 { x, y: y1 })]));
    let prims = escena.eval(0.0);
    match prims.as_slice() {
        [Prim2::Path { subpaths, .. }] => {
            let s = &subpaths[0];
            match s.segs.as_slice() {
                [Seg::Line(fin)] => (s.start, *fin),
                otro => panic!("one straight piece, got {otro:?}"),
            }
        }
        otro => panic!("at {azimut} rad the segment must be in view, got {otro:?}"),
    }
}

fn cerca(a: Pt2, b: Pt2, tol: f64) -> bool {
    (a.x - b.x).abs() <= tol && (a.y - b.y).abs() <= tol
}

// ------------------------------------------------------ pelvis_encima --

#[test]
fn the_pelvis_is_painted_over_the_torso_only_from_behind() {
    for (g, encima) in [
        (0.0, false),
        (35.0, false),
        (55.0, false),
        (89.0, false),
        (91.0, true),
        (125.0, true),
        (180.0, true),
        (269.0, true),
        (271.0, false),
        (300.0, false),
        (359.0, false),
    ] {
        assert_eq!(pelvis_encima(grados(g)), encima, "{g}°");
    }
}

#[test]
fn the_side_views_are_not_behind() {
    // The interval is open: exactly side-on, the trunk is not over the hips.
    for a in [FRAC_PI_2, 3.0 * FRAC_PI_2, grados(90.0), grados(270.0)] {
        assert!(!pelvis_encima(a), "{a} rad is side-on");
    }
}

#[test]
fn the_pelvis_order_wraps_with_the_azimuth() {
    for (g, encima) in [
        (-235.0, true),
        (125.0 + 360.0, true),
        (125.0 - 720.0, true),
        (35.0 - 360.0, false),
        (55.0 + 720.0, false),
    ] {
        assert_eq!(pelvis_encima(grados(g)), encima, "{g}°");
    }
    assert_eq!(pelvis_encima(grados(-235.0)), pelvis_encima(grados(125.0)));
}

// ------------------------------------------------------------- camara --

#[test]
fn the_orbit_turns_about_the_vertical_through_its_centre() {
    // A vertical segment on the orbit's axis looks the same from every
    // azimuth: the camera keeps its distance, its height and its aim.
    for centro in [[0.0, 0.9, 0.0], [0.25, 1.1, 0.0]] {
        let (x, y0, y1) = (centro[0], centro[1] - 0.5, centro[1] + 0.5);
        let (a0, b0) = imagen(centro, 0.0, x, y0, y1);
        assert!(
            (b0.y - a0.y).abs() > 1e-3,
            "premise: the segment has a size on screen"
        );
        for g in (5..360).step_by(5) {
            let (a, b) = imagen(centro, grados(f64::from(g)), x, y0, y1);
            assert!(
                cerca(a, a0, 1e-9) && cerca(b, b0, 1e-9),
                "centre {centro:?}, {g}°: {a:?}–{b:?} against {a0:?}–{b0:?}"
            );
        }
    }
}

#[test]
fn a_segment_off_the_orbit_s_axis_moves_as_the_camera_turns() {
    // The rejected reading: a camera that ignores `centro` (or the
    // azimuth) would show this one unmoved too.
    let centro = [0.0, 0.9, 0.0];
    let (a0, _) = imagen(centro, 0.0, 0.3, 0.4, 1.4);
    let (a90, _) = imagen(centro, grados(90.0), 0.3, 0.4, 1.4);
    assert!(!cerca(a0, a90, 1e-3), "{a0:?} against {a90:?}");
    let (b0, _) = imagen([0.3, 0.9, 0.0], 0.0, 0.3, 0.4, 1.4);
    let (b90, _) = imagen([0.3, 0.9, 0.0], grados(90.0), 0.3, 0.4, 1.4);
    assert!(cerca(b0, b90, 1e-9), "on the axis of a centre at x = 0.3");
}

#[test]
fn the_camera_looks_one_degree_down_without_roll() {
    let e = grados(1.0);
    for g in [0.0, 35.0, 125.0, 200.0, 310.0] {
        let c = camara([0.0, 0.9, 0.0], grados(g), PX_POR_M);
        let arriba = c.view_direction([0.0, 1.0, 0.0]);
        assert!(
            (arriba[1] - e.cos()).abs() < 1e-9 && (arriba[2] - e.sin()).abs() < 1e-9,
            "{g}°: world up in view {arriba:?}: the camera is 1° above, looking down"
        );
        assert!(arriba[0].abs() < 1e-9, "{g}°: no roll, {arriba:?}");
    }
}

#[test]
fn at_zero_degrees_the_camera_faces_the_figure_s_front() {
    // The figure faces +z (`human-figure.md` §3): the view's +z points back
    // toward the camera, so the front's direction has view z
    // cos(azimuth)·cos(1°), whichever way the orbit turns.
    let e = grados(1.0);
    for g in [0.0, 35.0, 90.0, 125.0, 180.0, 270.0] {
        let a = grados(g);
        let frente = camara([0.0, 0.9, 0.0], a, PX_POR_M).view_direction([0.0, 0.0, 1.0]);
        assert!(
            (frente[2] - a.cos() * e.cos()).abs() < 1e-9,
            "{g}°: the front in view {frente:?}"
        );
        let lado = camara([0.0, 0.9, 0.0], a, PX_POR_M).view_direction([1.0, 0.0, 0.0]);
        assert!(
            (lado[2].abs() - (a.sin() * e.cos()).abs()).abs() < 1e-9,
            "{g}°: the side in view {lado:?}"
        );
    }
}

#[test]
fn the_camera_wraps_with_the_azimuth() {
    for g in [0.0, 125.0, 300.0] {
        let a = grados(g);
        let (uno, otro) = (
            camara([0.1, 0.9, 0.0], a, PX_POR_M).view_direction([0.0, 0.0, 1.0]),
            camara([0.1, 0.9, 0.0], a - TAU, PX_POR_M).view_direction([0.0, 0.0, 1.0]),
        );
        for k in 0..3 {
            assert!((uno[k] - otro[k]).abs() < 1e-9, "{g}°: {uno:?} vs {otro:?}");
        }
    }
}

#[test]
fn the_scale_sizes_the_image_at_the_centre_and_leaves_the_aim() {
    // A metre on the orbit's axis, centred on the centre, is about
    // `px_por_m` px tall (the 1° elevation and the perspective change it by
    // well under 0.1 %); the image grows in proportion to the scale; the
    // camera's aim is the same at every scale.
    let centro = [0.0, 0.9, 0.0];
    let (y0, y1) = (centro[1] - 0.5, centro[1] + 0.5);
    let alto = |px_por_m: f64, azimut: f64| {
        let (a, b) = imagen_a(px_por_m, centro, azimut, 0.0, y0, y1);
        (b.y - a.y).abs() * ESCALA
    };
    for g in [0.0, 125.0, 270.0] {
        let a = grados(g);
        for px_por_m in [PX_POR_M, 380.0, 450.0] {
            let h = alto(px_por_m, a);
            assert!(
                (h - px_por_m).abs() <= 1e-3 * px_por_m,
                "{g}°, {px_por_m} px/m: a metre is {h} px"
            );
            assert!(
                (h / alto(PX_POR_M, a) - px_por_m / PX_POR_M).abs() < 1e-12,
                "{g}°, {px_por_m} px/m: not in proportion to {PX_POR_M} px/m"
            );
            for eje in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
                let (uno, otro) = (
                    camara(centro, a, px_por_m).view_direction(eje),
                    camara(centro, a, PX_POR_M).view_direction(eje),
                );
                for k in 0..3 {
                    assert!(
                        (uno[k] - otro[k]).abs() < 1e-12,
                        "{g}°, {px_por_m} px/m: {eje:?} in view {uno:?}, not {otro:?}"
                    );
                }
            }
        }
    }
}
