//! SPEC-0069 §2.4, §2.5, slice 69-c — time: the rep's playback (down 1.2 s,
//! up 1.2 s, resumed from the current depth, frozen by a pause); the frame
//! index, always a served frame (R-0069 AC18) for a complete range, a
//! stopped one (held at its last frame) and a rejected one (none); and the
//! camera held while the skin starts to open (R-0069 AC7), with `envolver`.

// Tests fail by panicking.
#![allow(clippy::expect_used, clippy::panic)]

mod comun;
mod servido;

use std::f64::consts::{PI, TAU};

use estudio::camara::envolver;
use estudio::tempo::{
    azimut_en, cuadro_en, indice, profundidad_en, APERTURA_PIEL_S, CUADROS, REPETICION_S,
};
use estudio::{Accion, Capa, Estado, Respuesta};
use servido::{abrir, completa, detenida, hacer, rechazada, servir, CUADROS_DETENIDA};

fn cerca(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn assert_cerca(got: f64, want: f64, que: &str) {
    assert!(cerca(got, want), "{que}: want {want}, got {got}");
}

/// The squat with `respuesta` drawn.
fn con(respuesta: Respuesta) -> Estado {
    servir(&abrir(), respuesta, 0.0)
}

/// The depths 0, 0.001, …, 1.
fn profundidades() -> impl Iterator<Item = f64> {
    (0..=1000_u32).map(|i| f64::from(i) / 1000.0)
}

/// The instants every 10 ms from `desde` over three reps.
fn instantes(desde: f64) -> impl Iterator<Item = f64> {
    (0..=720_u32).map(move |i| desde + f64::from(i) / 100.0)
}

// ---------------------------------------------------------------------------
// The constants
// ---------------------------------------------------------------------------

#[test]
fn the_estudio_asks_for_61_frames_over_a_2_4_s_rep_and_opens_the_skin_over_0_5_s() {
    assert_eq!(CUADROS, 61);
    assert_cerca(REPETICION_S, 2.4, "the rep");
    assert_cerca(APERTURA_PIEL_S, 0.5, "the skin's opening");
}

// ---------------------------------------------------------------------------
// Playback (SPEC-0069 §2.5)
// ---------------------------------------------------------------------------

#[test]
fn stopped_the_depth_is_the_state_s_at_every_instant() {
    let e = hacer(&abrir(), Accion::Profundidad(0.35), 1.0);
    for t in [-5.0, 0.0, 1.0, 1.6, 100.0] {
        assert_eq!(
            profundidad_en(&e, t).to_bits(),
            0.35_f64.to_bits(),
            "t = {t}"
        );
    }
}

#[test]
fn playing_from_the_top_goes_down_for_1_2_s_and_up_for_1_2_s() {
    let e = hacer(&abrir(), Accion::Reproducir, 10.0);
    for (dt, k) in [
        (0.0, 0.0),
        (0.3, 0.25),
        (0.6, 0.5),
        (1.2, 1.0),
        (1.8, 0.5),
        (2.1, 0.25),
        (2.4, 0.0),
    ] {
        assert_cerca(profundidad_en(&e, 10.0 + dt), k, &format!("{dt} s in"));
    }
}

#[test]
fn the_rep_repeats_every_2_4_s() {
    let e = hacer(&abrir(), Accion::Reproducir, 3.0);
    for dt in [0.0, 0.4, 0.9, 1.2, 1.7, 2.2] {
        let primera = profundidad_en(&e, 3.0 + dt);
        for n in [1.0, 2.0, 10.0] {
            assert_cerca(
                profundidad_en(&e, 3.0 + dt + n * REPETICION_S),
                primera,
                &format!("{dt} s into rep {n}"),
            );
        }
    }
}

#[test]
fn playing_the_depth_stays_in_zero_to_one() {
    let e = hacer(&abrir(), Accion::Reproducir, 0.0);
    for t in instantes(0.0) {
        let k = profundidad_en(&e, t);
        assert!((0.0..=1.0).contains(&k), "t = {t}: k = {k}");
    }
}

#[test]
fn play_resumes_from_the_current_depth_on_the_way_down() {
    let e = hacer(&abrir(), Accion::Profundidad(0.5), 1.0);
    let e = hacer(&e, Accion::Reproducir, 20.0);
    assert_cerca(profundidad_en(&e, 20.0), 0.5, "no jump on play");
    assert_cerca(profundidad_en(&e, 20.3), 0.75, "going down");
    assert_cerca(profundidad_en(&e, 20.6), 1.0, "the bottom");
    assert_cerca(profundidad_en(&e, 21.8), 0.0, "the top");
}

#[test]
fn played_from_the_bottom_the_rep_rises() {
    let e = hacer(&abrir(), Accion::Profundidad(1.0), 1.0);
    let e = hacer(&e, Accion::Reproducir, 5.0);
    assert_cerca(profundidad_en(&e, 5.0), 1.0, "no jump on play");
    assert_cerca(profundidad_en(&e, 5.6), 0.5, "going up");
    assert_cerca(profundidad_en(&e, 6.2), 0.0, "the top");
}

#[test]
fn pause_freezes_the_depth_and_play_resumes_from_it() {
    let e = hacer(&abrir(), Accion::Reproducir, 0.0);
    let e = hacer(&e, Accion::Pausar, 0.9);
    assert_cerca(e.profundidad, 0.75, "paused 0.9 s into the descent");
    for t in [0.9, 5.0, 50.0] {
        assert_cerca(profundidad_en(&e, t), 0.75, &format!("frozen at {t}"));
    }
    let e = hacer(&e, Accion::Reproducir, 50.0);
    assert_cerca(profundidad_en(&e, 50.0), 0.75, "resumed where it was");
    assert_cerca(profundidad_en(&e, 50.3), 1.0, "and on down to the bottom");
}

// ---------------------------------------------------------------------------
// The frame index (SPEC-0069 §2.5)
// ---------------------------------------------------------------------------

#[test]
fn an_index_is_the_depth_over_60_intervals_rounded() {
    for (k, i) in [
        (0.0, 0),
        (1.0 / 60.0, 1),
        (0.49 / 60.0, 0),
        (0.51 / 60.0, 1),
        (0.25, 15),
        (0.5, 30),
        (59.4 / 60.0, 59),
        (59.6 / 60.0, 60),
        (1.0, 60),
    ] {
        assert_eq!(indice(k, 61), Some(i), "k = {k}");
    }
}

#[test]
fn an_index_past_the_frames_served_is_held_at_the_last_one() {
    assert_eq!(indice(0.4, 30), Some(24), "within the served frames");
    assert_eq!(indice(0.6, 30), Some(29));
    assert_eq!(indice(1.0, 30), Some(29));
    assert_eq!(indice(0.0, 1), Some(0));
    assert_eq!(indice(1.0, 1), Some(0));
    assert_eq!(indice(1.0, 100), Some(60), "more frames than asked for");
}

#[test]
fn no_frame_served_no_index() {
    for k in [0.0, 0.5, 1.0] {
        assert_eq!(indice(k, 0), None, "k = {k}");
    }
}

// ---------------------------------------------------------------------------
// Only served frames (R-0069 AC18)
// ---------------------------------------------------------------------------

#[test]
fn before_any_answer_there_is_no_frame_to_draw() {
    let e = abrir();
    for k in profundidades() {
        let e = hacer(&e, Accion::Profundidad(k), 1.0);
        assert_eq!(cuadro_en(&e, 1.0), None, "k = {k}");
    }
    let e = hacer(&e, Accion::Reproducir, 0.0);
    for t in instantes(0.0) {
        assert_eq!(cuadro_en(&e, t), None, "t = {t}");
    }
}

/// Every depth on `e`'s range lands on a served frame, the deepest at the
/// last one served.
fn assert_profundidades_servidas(e: &Estado, servidos: usize) {
    for k in profundidades() {
        let con_k = hacer(e, Accion::Profundidad(k), 1.0);
        let i = cuadro_en(&con_k, 1.0).unwrap_or_else(|| panic!("k = {k}: a frame"));
        assert!(i < servidos, "k = {k}: frame {i} of {servidos} served");
        assert_eq!(Some(i), indice(k, servidos), "k = {k}");
    }
    let fondo = hacer(e, Accion::Profundidad(1.0), 1.0);
    assert_eq!(cuadro_en(&fondo, 1.0), Some(servidos - 1), "the bottom");
}

/// Every instant of three played reps on `e`'s range lands on a served
/// frame, and the rep reaches the top and the last one served.
fn assert_reproduccion_servida(e: &Estado, servidos: usize) {
    let e = hacer(e, Accion::Reproducir, 2.0);
    let mut alcanzados = Vec::new();
    for t in instantes(2.0) {
        let i = cuadro_en(&e, t).unwrap_or_else(|| panic!("t = {t}: a frame"));
        assert!(i < servidos, "t = {t}: frame {i} of {servidos} served");
        alcanzados.push(i);
    }
    assert_eq!(alcanzados.iter().min(), Some(&0), "the top");
    assert_eq!(alcanzados.iter().max(), Some(&(servidos - 1)), "the bottom");
}

#[test]
fn every_depth_and_every_played_instant_of_a_complete_squat_is_a_served_frame() {
    let e = con(completa(100.0));
    assert_profundidades_servidas(&e, 61);
    assert_reproduccion_servida(&e, 61);
}

#[test]
fn a_stopped_range_is_held_at_its_last_served_frame() {
    let e = con(detenida());
    assert_profundidades_servidas(&e, CUADROS_DETENIDA);
    assert_reproduccion_servida(&e, CUADROS_DETENIDA);
    let somero = hacer(&e, Accion::Profundidad(0.3), 1.0);
    assert_eq!(
        cuadro_en(&somero, 1.0),
        Some(18),
        "before the stop: its own frame"
    );
}

#[test]
fn a_rejected_range_has_no_frame_at_any_depth_or_instant() {
    let e = con(rechazada());
    for k in profundidades() {
        let con_k = hacer(&e, Accion::Profundidad(k), 1.0);
        assert_eq!(cuadro_en(&con_k, 1.0), None, "k = {k}");
    }
    let e = hacer(&e, Accion::Reproducir, 0.0);
    for t in instantes(0.0) {
        assert_eq!(cuadro_en(&e, t), None, "t = {t}");
    }
}

#[test]
fn while_a_new_range_is_in_flight_the_drawn_answer_s_frames_are_used() {
    let detenido = con(detenida());
    let e = hacer(&detenido, Accion::Carga(120.0), 1.0);
    assert!(e.lugar.pedido.is_some(), "premise: in flight");
    assert_profundidades_servidas(&e, CUADROS_DETENIDA);

    let rechazado = con(rechazada());
    let e = hacer(&rechazado, Accion::Carga(120.0), 1.0);
    let e = hacer(&e, Accion::Profundidad(0.5), 1.0);
    assert_eq!(cuadro_en(&e, 1.0), None);
}

// ---------------------------------------------------------------------------
// The camera held while the skin opens (R-0069 AC7; SPEC-0069 §2.4): its
// first `RETENCION_S` since 69-g1 (§2.10). The closing's hold and the
// sweep's none are in `tests/transicion.rs`.
// ---------------------------------------------------------------------------

/// The squat's skin opening into the muscles at 10 s.
fn abriendo() -> Estado {
    hacer(&abrir(), Accion::Capa(Capa::Musculo), 10.0)
}

#[test]
fn a_turn_while_the_skin_starts_to_open_waits() {
    let e = abriendo();
    let az = e.azimut;
    let e = hacer(&e, Accion::Girar(0.3), 10.1);
    assert_eq!(e.azimut.to_bits(), az.to_bits(), "the camera holds");
    assert_cerca(e.giro_pendiente, 0.3, "held");
    let e = hacer(&e, Accion::Girar(0.2), 10.2);
    assert_eq!(e.azimut.to_bits(), az.to_bits(), "still holds");
    assert_cerca(e.giro_pendiente, 0.5, "the turns add up");
    for t in [10.1, 10.2, 10.25_f64.next_down()] {
        assert_eq!(
            azimut_en(&e, t).to_bits(),
            az.to_bits(),
            "drawn held at {t}"
        );
    }
}

#[test]
fn the_held_turn_shows_once_the_hold_ends() {
    let e = abriendo();
    let az = e.azimut;
    let e = hacer(&e, Accion::Girar(0.5), 10.2);
    for t in [10.25, 10.4, 10.5, 10.7, 30.0] {
        assert_cerca(azimut_en(&e, t), envolver(az + 0.5), &format!("at {t}"));
    }
}

#[test]
fn the_held_turn_is_folded_into_the_azimuth_by_the_next_action_after_the_window() {
    let e = abriendo();
    let az = e.azimut;
    let e = hacer(&e, Accion::Girar(0.5), 10.2);

    let medido = hacer(&e, Accion::MedirTiempo(1.0), 10.6);
    assert_cerca(medido.azimut, envolver(az + 0.5), "folded by any action");
    assert_eq!(medido.giro_pendiente.to_bits(), 0.0_f64.to_bits());

    let girado = hacer(&e, Accion::Girar(0.1), 10.6);
    assert_cerca(girado.azimut, envolver(az + 0.6), "folded, then turned");
    assert_eq!(girado.giro_pendiente.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn a_held_turn_past_a_full_circle_is_folded_wrapped() {
    let e = abriendo();
    let az = e.azimut;
    let e = hacer(&e, Accion::Girar(5.0), 10.1);
    let e = hacer(&e, Accion::Girar(5.0), 10.2);
    let esperado = envolver(az + 10.0);
    assert_cerca(azimut_en(&e, 11.0), esperado, "drawn");
    let e = hacer(&e, Accion::MedirTiempo(1.0), 11.0);
    assert_cerca(e.azimut, esperado, "folded");
    assert!((0.0..TAU).contains(&e.azimut), "{}", e.azimut);
}

#[test]
fn the_hold_ends_exactly_0_25_s_after_the_change() {
    let e = abriendo();
    let az = e.azimut;
    let dentro = hacer(&e, Accion::Girar(0.3), 10.25_f64.next_down());
    assert_eq!(dentro.azimut.to_bits(), az.to_bits(), "just inside: held");
    let fuera = hacer(&e, Accion::Girar(0.3), 10.25);
    assert_cerca(fuera.azimut, envolver(az + 0.3), "at 0.25 s: turned");
    assert_eq!(fuera.giro_pendiente.to_bits(), 0.0_f64.to_bits());
}

/// Since 69-g1 a change to `RayosX` is the sweep alone: the skin is not
/// peeled first, so nothing holds the camera (SPEC-0069 §2.10).
#[test]
fn skin_to_x_ray_does_not_hold_the_camera() {
    let e = hacer(&abrir(), Accion::Capa(Capa::RayosX), 10.0);
    let az = e.azimut;
    let e = hacer(&e, Accion::Girar(0.3), 10.2);
    assert_cerca(e.azimut, envolver(az + 0.3), "turned");
    assert_eq!(e.giro_pendiente.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn no_hold_from_muscle_to_x_ray_nor_as_the_skin_starts_to_close() {
    let musculo = hacer(&abrir(), Accion::Capa(Capa::Musculo), 1.0);
    for capa in [Capa::RayosX, Capa::Piel] {
        let e = hacer(&musculo, Accion::Capa(capa), 10.0);
        let az = e.azimut;
        let e = hacer(&e, Accion::Girar(0.3), 10.1);
        assert_cerca(e.azimut, envolver(az + 0.3), &format!("{capa:?}: turned"));
        assert_eq!(e.giro_pendiente.to_bits(), 0.0_f64.to_bits());
        assert_cerca(azimut_en(&e, 10.1), e.azimut, "drawn as it is");
    }
}

#[test]
fn the_initial_view_during_the_hold_drops_the_held_turn() {
    let e = abriendo();
    let vista = e.azimut;
    let e = hacer(&e, Accion::Girar(0.4), 10.1);
    let e = hacer(&e, Accion::VistaInicial, 10.2);
    assert_cerca(e.azimut, vista, "the initial view");
    assert_eq!(e.giro_pendiente.to_bits(), 0.0_f64.to_bits());
    assert_cerca(azimut_en(&e, 11.0), vista, "nothing left to show");
}

#[test]
fn the_initial_view_during_the_hold_waits_for_the_window_too() {
    let girada = hacer(&abrir(), Accion::Girar(1.0), 1.0);
    let vista = abrir().azimut;
    let e = hacer(&girada, Accion::Capa(Capa::Musculo), 10.0);
    let e = hacer(&e, Accion::VistaInicial, 10.1);
    assert_cerca(azimut_en(&e, 10.2), girada.azimut, "held where it was");
    assert_cerca(azimut_en(&e, 10.6), vista, "then the initial view");
    let e = hacer(&e, Accion::Pausar, 10.7);
    assert_cerca(e.azimut, vista, "folded");
}

#[test]
fn huge_held_turns_stay_finite_and_wrapped() {
    let e = abriendo();
    let e = hacer(&e, Accion::Girar(1.7e308), 10.1);
    let e = hacer(&e, Accion::Girar(1.7e308), 10.2);
    assert!(e.giro_pendiente.is_finite(), "{}", e.giro_pendiente);
    assert!(
        (0.0..TAU).contains(&e.giro_pendiente),
        "{}",
        e.giro_pendiente
    );
    let az = azimut_en(&e, 11.0);
    assert!((0.0..TAU).contains(&az), "{az}");
}

#[test]
fn a_depth_that_is_not_finite_has_no_frame() {
    for k in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(indice(k, 61), None, "{k}");
    }
}

#[test]
fn without_a_held_turn_the_azimuth_at_any_instant_is_the_state_s() {
    let e = hacer(&abrir(), Accion::Girar(1.0), 1.0);
    for t in [-1.0, 0.0, 1.0, 10.0, 1e6] {
        assert_eq!(azimut_en(&e, t).to_bits(), e.azimut.to_bits(), "t = {t}");
    }
    let abierto = abriendo();
    for t in [10.0, 10.3, 11.0] {
        assert_eq!(
            azimut_en(&abierto, t).to_bits(),
            abierto.azimut.to_bits(),
            "held with nothing pending, t = {t}"
        );
    }
}

// ---------------------------------------------------------------------------
// envolver (SPEC-0069 §2.10)
// ---------------------------------------------------------------------------

#[test]
fn an_angle_already_in_the_circle_is_kept() {
    for a in [0.0, 1.0, PI, TAU.next_down()] {
        assert_eq!(envolver(a).to_bits(), a.to_bits(), "{a}");
    }
}

#[test]
fn full_turns_and_negative_angles_wrap_into_zero_to_two_pi() {
    assert_cerca(envolver(TAU), 0.0, "one turn");
    assert_cerca(envolver(-PI / 2.0), 1.5 * PI, "a quarter back");
    assert_cerca(envolver(7.0 * PI), PI, "three and a half turns");
    assert_cerca(envolver(-7.0 * PI), PI, "three and a half back");
    assert_cerca(envolver(1.0 + 100.0 * TAU), 1.0, "a hundred turns");
    for i in -2000..=2000_i32 {
        let a = f64::from(i) / 100.0;
        let w = envolver(a);
        assert!((0.0..TAU).contains(&w), "envolver({a}) = {w}");
    }
}

/// `rem_euclid` alone rounds a hair below zero up to exactly 2π, outside
/// `[0, 2π)`.
#[test]
fn a_hair_below_zero_wraps_strictly_below_two_pi() {
    for a in [-1e-20, -f64::MIN_POSITIVE, -1e-300, -TAU * 1e-17] {
        let w = envolver(a);
        assert!((0.0..TAU).contains(&w), "envolver({a}) = {w}");
    }
}
