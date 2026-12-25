//! SPEC-0069 §2.10 — one figure's motoreel scene for a state and an instant:
//! fitted, posed, seen by the orbit camera, in what `transicion` says it
//! draws (a layer, the skin opening or closing, or the x-ray sweep),
//! coloured by `grupos` in `Musculo`, placed and sized by `colocacion`.
//! Its objects are `montaje`'s.

use motoreel::{
    Camera, Faceted, Fill, Finish, Glass, Glow, Light, Look, Paint, Prim2, Pt2, Scene, Style,
    Subpath, Sweep, XRay,
};
use motoreel_humano::{Capas, Carne, Fondo, Grupo, Ropa, Sagital};

use crate::ajuste::{ajuste, ErrorFigura};
use crate::colocacion::colocacion;
use crate::estado::{Capa, Estado};
use crate::montaje::{self, barra, objetos};
use crate::respuesta::Rango;
use crate::transicion::{self, Dibujo};
use crate::{camara, pose, reparto, tempo, tokens};

/// The house light, view space: up-left and a little in front (rf-marca's
/// `VELA`, y turned up).
const LUZ: [f64; 3] = [-0.6, 0.6, 0.52];

/// One frame's scene, before its look: the posed figure, the camera, and
/// where the orbit's centre goes (image units).
struct Toma<'a> {
    rango: &'a Rango,
    indice: usize,
    figura: Sagital,
    camara: Camera,
    en: Pt2,
}

impl Toma<'_> {
    /// The scene of this take in `capa`, drawn in `capas` with `ropa` and
    /// `carne`.
    fn escena(
        &self,
        capa: Capa,
        capas: Capas,
        (ropa, carne): (&Ropa, &Carne),
    ) -> Result<Scene, ErrorFigura> {
        let mut scene = Scene::new(1.0);
        scene.view = reparto::VISTA;
        scene.camera = self.camara;
        for o in objetos(
            &self.figura,
            capa,
            capas,
            barra(self.rango, self.indice),
            (ropa, carne),
        )? {
            scene.add(o);
        }
        Ok(scene)
    }
}

/// The take for `estado` at `t`: `None` without an answer or a frame drawn
/// at `t`.
fn toma(estado: &Estado, t: f64) -> Result<Option<Toma<'_>>, ErrorFigura> {
    let Some(respuesta) = estado.lugar.vigente.as_deref() else {
        return Ok(None);
    };
    let Some(indice) = tempo::cuadro_en(estado, t) else {
        return Ok(None);
    };
    let rango = &respuesta.rango;
    let azimut = tempo::azimut_en(estado, t);
    let figura = pose::posada(
        rango,
        &ajuste(rango)?,
        indice,
        camara::pelvis_encima(azimut),
    )?;
    let centro = centro(rango)?;
    // Placed once, when the answer was accepted; an `Estado` holds it
    // whenever it holds an answer.
    let colocada = estado
        .lugar
        .colocada
        .clone()
        .unwrap_or_else(|| colocacion(rango))?;
    // The centre projects to the view's origin; it goes where its height
    // puts it above the floor.
    let (x, y) = colocada.centro_px(centro);
    Ok(Some(Toma {
        rango,
        indice,
        figura,
        camara: camara::camara(centro, azimut, colocada.px_por_m),
        en: reparto::unidades(x, y),
    }))
}

/// The figure for `estado` at `t`, as [`transicion::dibujo`] says: one look,
/// or the x-ray sweep with its line. No answer, a rejected one, a frame not
/// served, or a muscle layer without a scale draws nothing.
///
/// # Errors
///
/// [`ErrorFigura`] when the served body or pose cannot be drawn (AC12).
pub(crate) fn figura(estado: &Estado, t: f64) -> Result<Vec<Prim2>, ErrorFigura> {
    let Some(dibujo) = transicion::dibujo(estado, t) else {
        return Ok(Vec::new());
    };
    let Some(toma) = toma(estado, t)? else {
        return Ok(Vec::new());
    };
    let (ropa, carne) = (montaje::ropa(), montaje::carne());
    let materiales = (&ropa, &carne);
    let (facetas, rayos) = (facetas(), rayos());
    let acabado = |capa: Capa| -> &dyn Finish {
        match capa {
            Capa::RayosX => &rayos,
            Capa::Piel | Capa::Musculo => &facetas,
        }
    };
    Ok(match dibujo {
        Dibujo::Uno { capa, capas } => mover(
            toma.escena(capa, capas, materiales)?
                .eval_with(0.0, &mirar(acabado(capa))),
            toma.en,
        ),
        Dibujo::Barrido {
            x_px,
            izquierda,
            derecha,
        } => {
            // fbf's `barrer_escenas`: each side from its own scene and
            // finish, the other side painted by `Nada`. motoreel keeps a
            // subpath with curves whole on its start point's side
            // (`xray.rs`), so the halves can overlap at the line: the x-ray
            // side goes first and the opaque side paints over it.
            let linea = Pt2 {
                x: reparto::unidades(x_px, 0.0).x - toma.en.x,
                y: 0.0,
            };
            let mut lados = [
                (izquierda, barrido(acabado(izquierda.0), &Nada, linea)),
                (derecha, barrido(&Nada, acabado(derecha.0), linea)),
            ];
            if derecha.0 == Capa::RayosX {
                lados.swap(0, 1);
            }
            let mut prims = Vec::new();
            for ((capa, capas), sweep) in &lados {
                prims.extend(
                    toma.escena(*capa, *capas, materiales)?
                        .eval_with(0.0, &mirar(sweep)),
                );
            }
            let mut prims = mover(prims, toma.en);
            prims.extend(linea_barrido(x_px));
            prims
        }
    })
}

/// The muscle layer's figure at `t` as [`figura`] draws it (the same take,
/// camera, finish and layers), but with `enciende` lit over a `Fondo::Sombra(0)`
/// and in `ropa` and `carne`: `toque`'s pick passes. `None` where the frame draws no muscle layer whole (another
/// layer, the x-ray sweep, no answer or frame).
///
/// # Errors
///
/// As [`figura`].
pub(crate) fn pasada(
    estado: &Estado,
    t: f64,
    enciende: [Option<(Grupo, f64)>; 3],
    materiales: (&Ropa, &Carne),
) -> Result<Option<Vec<Prim2>>, ErrorFigura> {
    let Some(Dibujo::Uno {
        capa: Capa::Musculo,
        capas: dibujadas,
    }) = transicion::dibujo(estado, t)
    else {
        return Ok(None);
    };
    let Some(toma) = toma(estado, t)? else {
        return Ok(None);
    };
    // The frame's layers, the skin's opening included: a tap during it
    // lands on the skin.
    let capas = Capas {
        enciende,
        fondo: Fondo::Sombra(0.0),
        ..dibujadas
    };
    Ok(Some(mover(
        toma.escena(Capa::Musculo, capas, materiales)?
            .eval_with(0.0, &mirar(&facetas())),
        toma.en,
    )))
}

/// `izq` left of the vertical line through `linea` (image units), `der`
/// right of it.
fn barrido<'a>(izq: &'a dyn Finish, der: &'a dyn Finish, linea: Pt2) -> Sweep<'a> {
    Sweep::new(izq, der, linea, Pt2 { x: 1.0, y: 0.0 })
        .unwrap_or_else(|_| unreachable!("a finite line and a unit direction"))
}

/// The sweep's line at `x_px` across the figure's region, fbf's
/// `linea_barrido` (`vs_dibujo.rs`): three cyan veils and a white core.
fn linea_barrido(x_px: f64) -> Vec<Prim2> {
    let (y0, y1) = reparto::FIGURA_Y;
    [
        (90.0, 0.06, tokens::CIAN),
        (40.0, 0.12, tokens::CIAN),
        (16.0, 0.35, tokens::CIAN),
        (5.0, 1.0, tokens::BLANCO),
    ]
    .into_iter()
    .map(|(ancho, alfa, color)| {
        let p = |x: f64, y: f64| reparto::unidades(x, y);
        let (x0, x1) = (x_px - ancho / 2.0, x_px + ancho / 2.0);
        Prim2::Path {
            subpaths: vec![Subpath::new(p(x0, y0))
                .line_to(p(x1, y0))
                .line_to(p(x1, y1))
                .line_to(p(x0, y1))
                .close()],
            style: Style {
                stroke: color,
                width: 0.0,
                alpha: 0.0,
                fill: Some(Fill::solid(color, alfa)),
            },
        }
    })
    .collect()
}

/// A finish that paints nothing: one side of a [`Sweep`] painted from
/// another scene (fbf's `Nada`, `tres_d/camara.rs`).
struct Nada;

impl Finish for Nada {
    fn paint(&self, _: &[motoreel::Surface], _: &Light, _: &motoreel::FrameCtx) -> Vec<Prim2> {
        Vec::new()
    }
}

/// The orbit's centre: the hip of the first served frame (standing), world.
fn centro(r: &Rango) -> Result<[f64; 3], ErrorFigura> {
    r.frames
        .first()
        .and_then(|f| f.points.iter().find(|p| p.name == "hip"))
        .map(|p| [0.0, p.at.y, p.at.x])
        .ok_or_else(|| ErrorFigura::Falta {
            clave: "hip".to_owned(),
        })
}

fn mirar(finish: &dyn Finish) -> Look<'_> {
    Look {
        finish,
        light: luz(),
        seed: 0,
    }
}

fn luz() -> Light {
    // A constant, non-zero direction.
    Light::new(LUZ).unwrap_or_else(|_| unreachable!("LUZ is finite and non-zero"))
}

/// The outside finish: three bands, a 2 px self-stroke (fbf's `facetas`).
fn facetas() -> Faceted {
    Faceted::new(3, 2.0 / reparto::ESCALA)
        .unwrap_or_else(|_| unreachable!("three bands and a positive stroke are valid"))
}

/// The x-ray finish in the toy's colour: fbf's `rayos_con` with `rayos`'
/// glass (alpha 0.14, edge 0.1), `tres_d/camara.rs`.
fn rayos() -> XRay {
    let vidrio = Glass {
        tint: tokens::VIDRIO,
        alpha: 0.14,
        edge_width: 1.6 / reparto::ESCALA,
        edge_alpha: 0.1,
    };
    let brillo = Glow {
        width: 14.0 / reparto::ESCALA,
        alpha: 0.2,
    };
    XRay::new(facetas(), vidrio, brillo)
        .unwrap_or_else(|_| unreachable!("constant glass and glow are valid"))
}

/// Every primitive moved by `d` image units (fbf's `mover`, gradients
/// included).
fn mover(prims: Vec<Prim2>, d: Pt2) -> Vec<Prim2> {
    let mv = |q: Pt2| Pt2 {
        x: q.x + d.x,
        y: q.y + d.y,
    };
    prims
        .into_iter()
        .map(|mut p| {
            match &mut p {
                Prim2::Point { at, .. } | Prim2::Text { at, .. } => *at = mv(*at),
                Prim2::Segment { a, b, .. } => {
                    *a = mv(*a);
                    *b = mv(*b);
                }
                Prim2::Polyline { points, .. } => points.iter_mut().for_each(|q| *q = mv(*q)),
                Prim2::Edges { segments, .. } => segments.iter_mut().for_each(|(a, b)| {
                    *a = mv(*a);
                    *b = mv(*b);
                }),
                Prim2::Path { subpaths, style } => {
                    for s in subpaths.iter_mut() {
                        *s = s.map(|q| mv(*q));
                    }
                    if let Some(f) = style.fill.as_mut() {
                        if let Paint::Gradient(g) = &f.paint {
                            if let Some(g2) = g.map_frame(|q| Some(mv(q))) {
                                f.paint = Paint::Gradient(g2);
                            }
                        }
                    }
                }
            }
            p
        })
        .collect()
}
