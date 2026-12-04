//! A **prototype** test reel: the squat on the standard body at 100 kg in the
//! Análisis look (R-0070, before its spec), drawn with the Estudio's pieces as
//! they stand. The owner waived CLAUDE.md §1 for this example (2026-12-04);
//! R-0069's slice 69-h (the reel script) and R-0070 replace it.
//!
//! ```text
//! cargo run --release --example reel_analisis -- OUT_DIR
//! ```
//!
//! writes one PPM per frame (30 fps, 1080 × 1920) into `OUT_DIR`;
//! `docs/reels/2026-12-04-analisis/armar.sh` adds the narration and the logo.
//!
//! The numbers on screen are the library's, served as the API serves them
//! (`fitai-core`, a dev-dependency); the bar's share `F·d` is computed here
//! from the served points, a prototype's shortcut that R-0070 OQ-1 moves to
//! the server.

// Geometry code: `p` the primitives, `e` the state, `t` the instant, `r` the
// range, `k` the frame, `q` a point, as across the crate.
#![allow(clippy::many_single_char_names)]

use std::error::Error;
use std::sync::Arc;

use estudio::camara::camara;
use estudio::escala::{escala, nivel, PASOS};
use estudio::letras::{con_unidad, texto, Cara};
use estudio::reparto::{ESCALA, LIENZO, VISTA};
use estudio::{
    aplicar, cuadro, tempo, Accion, Articulacion, Capa, Efecto, Estado, Modo, Rango, Respuesta,
};
use fitai_core::biomech::{scale, FrameCount, Metres};
use fitai_core::exercise::{find, validate, Value};
use garust::pga;
use motoreel::path::{Seg, Subpath};
use motoreel::{Align, Fill, FrameSink, Paint, PpmSink, Prim2, Pt2, Rgb, Style};

type Res<T> = Result<T, Box<dyn Error>>;

const FPS: f64 = 30.0;
const DURACION_S: f64 = 29.4;
const KG: f64 = 100.0;
const G: f64 = 9.81;
/// The scan (R-0070 AC2: 0.8 s).
const ESCANEO: (f64, f64) = (4.5, 5.3);
/// The camera's turn to profile, after the scan.
const GIRO: (f64, f64) = (5.4, 6.4);
const REPRODUCIR_S: f64 = 6.5;
const REMATE_S: f64 = 16.2;
const TARJETA_S: f64 = 26.4;
/// `escena.rs`'s placement (crate-private there): the floor at 920 px,
/// 300 px per metre at the orbit's centre.
const PISO_PX: f64 = 920.0;
const PX_POR_M: f64 = 300.0;

const ROJO: Rgb = Rgb {
    r: 255,
    g: 59,
    b: 59,
}; // toy-rojo
const ROJO_VIVO: Rgb = Rgb {
    r: 255,
    g: 74,
    b: 64,
}; // red-hot
const BLANCO: Rgb = Rgb {
    r: 246,
    g: 248,
    b: 255,
}; // monito-blanco
const VERDE: Rgb = Rgb {
    r: 61,
    g: 220,
    b: 132,
}; // toy-verde
const MARINO: Rgb = Rgb {
    r: 16,
    g: 22,
    b: 51,
}; // monito-marino
const NEGRO: Rgb = Rgb { r: 8, g: 4, b: 6 };
const MUSCULO: (f64, f64, f64) = (196.0, 84.0, 86.0); // monito-musculo
const NARANJA: (f64, f64, f64) = (255.0, 138.0, 31.0); // monito-naranja

fn main() -> Res<()> {
    let salida = std::env::args()
        .nth(1)
        .ok_or("usage: reel_analisis OUT_DIR")?;
    let mut e = abrir()?;
    let mut sink = PpmSink::with_view(&salida, (1080, 1920), VISTA)?.with_background(MARINO);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    // A positive constant product, well within usize.
    let cuadros = (DURACION_S * FPS).round() as usize;
    for i in 0..cuadros {
        #[allow(clippy::cast_precision_loss)] // i < 1000
        let t = i as f64 / FPS;
        e = guion(&e, t)?;
        let prims = if t >= TARJETA_S {
            tarjeta()
        } else {
            cuadro_hud(&e, t)?
        };
        sink.frame(i, &prims)?;
    }
    Ok(())
}

/// The squat at [`KG`] on the standard body, its range served and drawn.
fn abrir() -> Res<Estado> {
    let modelo = find("back_squat").ok_or("no back squat in the library")?;
    let d = modelo.describe();
    let v = validate(&d, &[("bar_kg".into(), Value::Number(KG))], &[])
        .map_err(|e| format!("invalid request: {}", e.field))?;
    let cuerpo = scale(Metres(1.75), 80.0, &v.body.lengths());
    let cuadros = FrameCount::new(61).ok_or("61 frames")?;
    let r = modelo
        .range(&cuerpo, &v.body, &v.settings, cuadros)
        .map_err(|e| format!("{e}"))?;
    let respuesta = Respuesta::de_json(&serde_json::to_string(&d)?, &serde_json::to_string(&r)?)?;
    let (e, efectos) = Estado::nuevo("back_squat", KG, Modo::Reel)?;
    let ficha = match efectos.first() {
        Some(Efecto::PedirRango { ficha, .. }) => *ficha,
        None => return Err("no request".into()),
    };
    let (e, _) = aplicar(
        &e,
        Accion::Datos {
            ficha,
            respuesta: Arc::new(respuesta),
        },
        0.0,
    )?;
    Ok(e)
}

/// The script's actions at `t`.
fn guion(e: &Estado, t: f64) -> Res<Estado> {
    let mut e = e.clone();
    let ahora = |marca: f64| (t - marca).abs() < 0.5 / FPS;
    if ahora(ESCANEO.0) {
        e = aplicar(&e, Accion::Capa(Capa::Musculo), t)?.0;
    }
    if (GIRO.0..GIRO.1).contains(&t) {
        let paso = (90f64 - 125.0).to_radians() / ((GIRO.1 - GIRO.0) * FPS);
        e = aplicar(&e, Accion::Girar(paso), t)?.0;
    }
    if ahora(REPRODUCIR_S) {
        e = aplicar(&e, Accion::Reproducir, t)?.0;
    }
    Ok(e)
}

/// One frame before the card: the figure, then the HUD.
fn cuadro_hud(e: &Estado, t: f64) -> Res<Vec<Prim2>> {
    let escaneando = (ESCANEO.0..ESCANEO.1).contains(&t);
    let analisis = t >= ESCANEO.1;
    let mut p = if escaneando {
        vec![rect(0.0, 0.0, 1080.0, 1920.0, ROJO, 0.16)]
    } else {
        Vec::new()
    };
    p.extend(cuadro(e, t));
    let tinta = if escaneando {
        ROJO_VIVO
    } else if analisis {
        VERDE
    } else {
        BLANCO
    };
    encabezado(&mut p, t, tinta);
    if analisis {
        let r = &e.lugar.vigente.as_deref().ok_or("no answer drawn")?.rango;
        let k = tempo::cuadro_en(e, t).ok_or("no frame drawn")?;
        vectores(&mut p, e, r, k, t)?;
        panel(&mut p, r, k)?;
    } else if escaneando {
        let u = (t - ESCANEO.0) / (ESCANEO.1 - ESCANEO.0);
        p.extend(texto(
            &format!("ESCANEANDO … {:.0}%", u * 100.0),
            Cara::Mono,
            16.0,
            at(70.0, 1060.0),
            Align::Left,
            ROJO_VIVO,
        ));
        let y = 250.0 + u * 690.0;
        p.push(linea(at(40.0, y), at(1040.0, y), ROJO_VIVO, 4.0, 0.9));
        let mut y = 0.0;
        while y < 1920.0 {
            p.push(linea(at(0.0, y), at(1080.0, y), NEGRO, 2.0, 0.35));
            y += 6.0;
        }
    } else {
        texto_centrado(&mut p, "¿POR QUÉ LA SENTADILLA", 1110.0, BLANCO);
        texto_centrado(&mut p, "LE PIDE MÁS A TU CADERA?", 1210.0, VERDE);
    }
    esquinas(&mut p, tinta);
    Ok(p)
}

fn encabezado(p: &mut Vec<Prim2>, t: f64, tinta: Rgb) {
    if (REMATE_S..TARJETA_S).contains(&t) {
        p.extend(texto(
            "LA BARRA CAE LEJOS DE TU CADERA:",
            Cara::SairaCondensada,
            22.0,
            at(70.0, 130.0),
            Align::Left,
            VERDE,
        ));
        p.extend(texto(
            "MÁS BRAZO, MÁS MOMENTO",
            Cara::SairaCondensada,
            22.0,
            at(70.0, 205.0),
            Align::Left,
            BLANCO,
        ));
    } else {
        p.extend(texto(
            "ANÁLISIS ▸ SENTADILLA TRASERA",
            Cara::Mono,
            16.0,
            at(70.0, 120.0),
            Align::Left,
            tinta,
        ));
        let carga = format!("CARGA {} · PERSONA 1.75 m · 80 kg", con_unidad("100", "kg"));
        p.extend(texto(
            &carga,
            Cara::Mono,
            14.5,
            at(70.0, 170.0),
            Align::Left,
            tinta,
        ));
    }
}

fn texto_centrado(p: &mut Vec<Prim2>, s: &str, y: f64, color: Rgb) {
    p.extend(texto(
        s,
        Cara::SairaCondensada,
        30.0,
        at(540.0, y),
        Align::Center,
        color,
    ));
}

/// The bar's weight along its line of action, and its lever arm at hip and
/// knee, projected with the figure's own camera and placement.
fn vectores(p: &mut Vec<Prim2>, e: &Estado, r: &Rango, k: usize, t: f64) -> Res<()> {
    let (cx, cy) = punto(r, 0, "hip")?;
    let camara_ = camara([0.0, cy, cx], tempo::azimut_en(e, t));
    let desplaza = at(LIENZO.0 / 2.0, PISO_PX - cy * PX_POR_M);
    let proyecta = |adelante: f64, arriba: f64| -> Option<Pt2> {
        let q = pga::Point::new(0.0, arriba, adelante).transform(&camara_.pose.inverse());
        camara_.projection.project(&q).map(|q| Pt2 {
            x: q.x + desplaza.x,
            y: q.y + desplaza.y,
        })
    };
    let barra = punto(r, k, "bar")?;
    if let (Some(a), Some(b)) = (proyecta(barra.0, barra.1 + 0.25), proyecta(barra.0, 0.0)) {
        p.push(linea(a, b, VERDE, 2.0, 0.45));
    }
    if let (Some(a), Some(b)) = (
        proyecta(barra.0, barra.1),
        proyecta(barra.0, barra.1 - 0.42),
    ) {
        p.extend(flecha(a, b, VERDE));
        let f = format!("F = {}", con_unidad(&format!("{:.0}", KG * G), "N"));
        let en = Pt2 {
            x: a.x - 24.0 / ESCALA,
            y: a.y + 30.0 / ESCALA,
        };
        p.extend(texto(&f, Cara::Mono, 16.0, en, Align::Right, VERDE));
    }
    for (inicial, nombre, dy) in [("C", "hip", 52.0), ("R", "knee", -78.0)] {
        let q = punto(r, k, nombre)?;
        let (Some(pj), Some(pb)) = (proyecta(q.0, q.1), proyecta(barra.0, q.1)) else {
            continue;
        };
        p.extend(mira(pj, 34.0, VERDE));
        p.push(linea(pj, pb, VERDE, 4.0, 0.9));
        let d = (barra.0 - q.0).abs() * 100.0;
        let etiqueta = format!("{inicial} d = {}", con_unidad(&format!("{d:.0}"), "cm"));
        let en = Pt2 {
            x: pb.x + 46.0 / ESCALA,
            y: pj.y + dy / ESCALA,
        };
        p.extend(texto(&etiqueta, Cara::Mono, 16.0, en, Align::Left, VERDE));
    }
    Ok(())
}

/// Per joint: the served total, the bar's share, the colour step; then the
/// legend and provenance.
fn panel(p: &mut Vec<Prim2>, r: &Rango, k: usize) -> Res<()> {
    let f = &r.frames[k];
    let barra = punto(r, k, "bar")?;
    let escala_nm = escala("back_squat").ok_or("no scale")?;
    let filas = [
        ("CADERA", "hip", Articulacion::Hip, "GLÚTEO"),
        ("RODILLA", "knee", Articulacion::Knee, "CUÁDRICEPS"),
    ];
    for (n, (nombre, punto_, art, grupo)) in filas.into_iter().enumerate() {
        let total = f
            .moments
            .iter()
            .find(|m| m.joint == art)
            .map_or(0.0, |m| m.moment.abs());
        let q = punto(r, k, punto_)?;
        let de_barra = KG * G * (barra.0 - q.0).abs();
        #[allow(clippy::cast_precision_loss)] // n < 2
        let y = 1060.0 + 150.0 * n as f64;
        let fila = |dy: f64| at(70.0, y + dy);
        p.extend(texto(
            &format!("▸ {nombre}"),
            Cara::Mono,
            16.0,
            fila(0.0),
            Align::Left,
            VERDE,
        ));
        let lineas = [
            format!(
                "MOMENTO TOTAL  {}",
                con_unidad(&format!("{total:.0}"), "N·m")
            ),
            format!(
                "SOLO LA BARRA  F·d = {}",
                con_unidad(&format!("{de_barra:.0}"), "N·m")
            ),
        ];
        for (j, l) in lineas.iter().enumerate() {
            #[allow(clippy::cast_precision_loss)] // j < 2
            let dy = 46.0 + 44.0 * j as f64;
            p.extend(texto(l, Cara::Mono, 15.0, fila(dy), Align::Left, VERDE));
        }
        let paso = nivel(total, escala_nm).paso;
        for s in 0..PASOS {
            let u = f64::from(s) / f64::from(PASOS - 1);
            let x = 760.0 + 46.0 * f64::from(s);
            let alfa = if s <= paso { 1.0 } else { 0.18 };
            p.push(rect(x, y - 30.0, x + 38.0, y + 2.0, mezcla(u), alfa));
        }
        p.extend(texto(
            grupo,
            Cara::Mono,
            14.5,
            at(1010.0, y + 40.0),
            Align::Right,
            VERDE,
        ));
    }
    let leyenda = [
        "color = momento en su articulación".to_owned(),
        format!(
            "escala {} · NO ES ACTIVACIÓN",
            con_unidad(&format!("{escala_nm:.0}"), "N·m")
        ),
        "calculado con un modelo de cuerpos rígidos".to_owned(),
        "las dos piernas juntas".to_owned(),
        "total − barra = el peso del propio cuerpo".to_owned(),
    ];
    for (j, l) in leyenda.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // j < 5
        let y = 1350.0 + 40.0 * j as f64;
        p.extend(texto(l, Cara::Mono, 14.5, at(70.0, y), Align::Left, VERDE));
    }
    Ok(())
}

/// The closing card: one still image, not narrated; `armar.sh` lays the
/// Goosethropic lockup over it at y ≈ 1090 px.
fn tarjeta() -> Vec<Prim2> {
    let mut p = vec![rect(0.0, 0.0, 1080.0, 1920.0, NEGRO, 1.0)];
    let lineas = [
        ("MUY PRONTO", Cara::SairaCondensada, 30.0, 560.0, BLANCO),
        (
            "FÍSICO BUEN FÍSICO",
            Cara::SairaCondensada,
            40.0,
            720.0,
            BLANCO,
        ),
        (
            "100% INTERACTIVO",
            Cara::SairaCondensada,
            30.0,
            840.0,
            VERDE,
        ),
        ("EN APP", Cara::Mono, 22.0, 930.0, VERDE),
    ];
    for (s, cara, pt, y, color) in lineas {
        p.extend(texto(s, cara, pt, at(540.0, y), Align::Center, color));
    }
    p
}

/// `monito-musculo` toward `monito-naranja` by `u` ∈ [0, 1].
fn mezcla(u: f64) -> Rgb {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    // Each channel stays between two byte values.
    let canal = |a: f64, b: f64| (a + u * (b - a)).round() as u8;
    Rgb {
        r: canal(MUSCULO.0, NARANJA.0),
        g: canal(MUSCULO.1, NARANJA.1),
        b: canal(MUSCULO.2, NARANJA.2),
    }
}

fn punto(r: &Rango, i: usize, nombre: &str) -> Res<(f64, f64)> {
    r.frames
        .get(i)
        .and_then(|f| f.points.iter().find(|p| p.name == nombre))
        .map(|p| (p.at.x, p.at.y))
        .ok_or_else(|| format!("frame {i} serves no `{nombre}`").into())
}

/// Canvas px (y down) to image units.
fn at(x: f64, y: f64) -> Pt2 {
    Pt2 {
        x: (x - LIENZO.0 / 2.0) / ESCALA,
        y: (LIENZO.1 / 2.0 - y) / ESCALA,
    }
}

fn trazo(c: Rgb, ancho_px: f64, alfa: f64) -> Style {
    Style {
        stroke: c,
        width: ancho_px / ESCALA,
        alpha: alfa,
        fill: None,
    }
}

fn relleno(c: Rgb, alfa: f64) -> Style {
    Style {
        stroke: c,
        width: 0.0,
        alpha: alfa,
        fill: Some(Fill {
            paint: Paint::Flat(c),
            alpha: alfa,
        }),
    }
}

fn linea(a: Pt2, b: Pt2, c: Rgb, ancho_px: f64, alfa: f64) -> Prim2 {
    Prim2::Segment {
        a,
        b,
        style: trazo(c, ancho_px, alfa),
    }
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64, c: Rgb, alfa: f64) -> Prim2 {
    let segs = vec![
        Seg::Line(at(x1, y0)),
        Seg::Line(at(x1, y1)),
        Seg::Line(at(x0, y1)),
    ];
    Prim2::Path {
        subpaths: vec![Subpath {
            start: at(x0, y0),
            segs,
            closed: true,
        }],
        style: relleno(c, alfa),
    }
}

/// Corner brackets around `p`, `r` px half-size.
fn mira(p: Pt2, r: f64, c: Rgb) -> Vec<Prim2> {
    let (r, l) = (r / ESCALA, r * 0.45 / ESCALA);
    let mut v = Vec::new();
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let esquina = Pt2 {
            x: p.x + sx * r,
            y: p.y + sy * r,
        };
        let h = Pt2 {
            x: esquina.x - sx * l,
            y: esquina.y,
        };
        let v_ = Pt2 {
            x: esquina.x,
            y: esquina.y - sy * l,
        };
        v.push(linea(esquina, h, c, 3.0, 0.95));
        v.push(linea(esquina, v_, c, 3.0, 0.95));
    }
    v
}

fn flecha(a: Pt2, b: Pt2, c: Rgb) -> Vec<Prim2> {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let n = dx.hypot(dy);
    let (ux, uy) = (dx / n, dy / n);
    let h = 22.0 / ESCALA;
    let base = Pt2 {
        x: b.x - ux * h,
        y: b.y - uy * h,
    };
    let lado = |s: f64| Pt2 {
        x: base.x - s * uy * h * 0.55,
        y: base.y + s * ux * h * 0.55,
    };
    vec![
        linea(a, base, c, 6.0, 1.0),
        Prim2::Path {
            subpaths: vec![Subpath {
                start: b,
                segs: vec![Seg::Line(lado(1.0)), Seg::Line(lado(-1.0))],
                closed: true,
            }],
            style: relleno(c, 1.0),
        },
    ]
}

/// The frame's corner marks.
fn esquinas(p: &mut Vec<Prim2>, c: Rgb) {
    let marcas = [
        (40.0, 60.0, 1.0, 1.0),
        (1040.0, 60.0, -1.0, 1.0),
        (40.0, 1580.0, 1.0, -1.0),
        (1040.0, 1580.0, -1.0, -1.0),
    ];
    for (x, y, sx, sy) in marcas {
        p.push(linea(at(x, y), at(x + sx * 60.0, y), c, 4.0, 0.9));
        p.push(linea(at(x, y), at(x, y + sy * 60.0), c, 4.0, 0.9));
    }
}
