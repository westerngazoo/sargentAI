//! SPEC-0069 §2.10 — one figure's motoreel scene for a state and an instant:
//! fitted, posed, seen by the orbit camera, in what `transicion` says it
//! draws (a layer, the skin opening or closing, or the x-ray sweep),
//! coloured by `grupos` in `Musculo`, placed in the figure's region.
//! The composition follows motoreel-humano's contract (its §6): the ink
//! hulls, one empty edges object, then the figure with the bar.

use motoreel::{
    Faceted, Fill, Finish, Glass, Glow, Layer, Light, Look, Material, Mesh, MeshFace, Object,
    Paint, Prim2, Pt2, Rgb, Scene, Style, Subpath, Sweep, XRay,
};
use motoreel_humano::{contornos, figura_en, Capas, Carne, Ropa, Sagital};

use crate::ajuste::{ajuste, ErrorFigura};
use crate::estado::{Capa, Estado};
use crate::respuesta::Rango;
use crate::transicion::{self, Dibujo};
use crate::{camara, pose, reparto, tempo, tokens};

/// The floor's height on the canvas, px: 20 px above the region's bottom
/// edge, room for the perspective's near sole and its ink hull.
const PISO_PX: f64 = 920.0;
/// The house light, view space: up-left and a little in front (rf-marca's
/// `VELA`, y turned up).
const LUZ: [f64; 3] = [-0.6, 0.6, 0.52];
/// Half the bar's length and its radius, m (fbf's `MEDIA_BARRA`, the shaft).
const MEDIA_BARRA_M: f64 = 1.1;
const RADIO_BARRA_M: f64 = 0.016;

/// The figure for `estado` at `t`, as [`transicion::dibujo`] says: one look,
/// or the x-ray sweep with its line. No answer, a rejected one, a frame not
/// served, or a muscle layer without a scale draws nothing.
///
/// # Errors
///
/// [`ErrorFigura`] when the served body or pose cannot be drawn (AC12).
pub(crate) fn figura(estado: &Estado, t: f64) -> Result<Vec<Prim2>, ErrorFigura> {
    let Some(respuesta) = estado.lugar.vigente.as_deref() else {
        return Ok(Vec::new());
    };
    let (Some(indice), Some(dibujo)) = (tempo::cuadro_en(estado, t), transicion::dibujo(estado, t))
    else {
        return Ok(Vec::new());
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
    let escena = |capa: Capa, capas: Capas| -> Result<Scene, ErrorFigura> {
        let mut scene = Scene::new(1.0);
        scene.view = reparto::VISTA;
        scene.camera = camara::camara(centro, azimut);
        for o in objetos(&figura, capa, capas, barra(rango, indice))? {
            scene.add(o);
        }
        Ok(scene)
    };
    let (facetas, rayos) = (facetas(), rayos());
    let acabado = |capa: Capa| -> &dyn Finish {
        match capa {
            Capa::RayosX => &rayos,
            Capa::Piel | Capa::Musculo => &facetas,
        }
    };
    // The centre projects to the view's origin; it goes where its height
    // puts it above the floor.
    let y = PISO_PX - centro[1] * camara::PX_POR_M;
    let en = reparto::unidades(f64::midpoint(reparto::FIGURA_X.0, reparto::FIGURA_X.1), y);
    Ok(match dibujo {
        Dibujo::Uno { capa, capas } => mover(
            escena(capa, capas)?.eval_with(0.0, &mirar(acabado(capa))),
            en,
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
                x: reparto::unidades(x_px, 0.0).x - en.x,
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
                prims.extend(escena(*capa, *capas)?.eval_with(0.0, &mirar(sweep)));
            }
            let mut prims = mover(prims, en);
            prims.extend(linea_barrido(x_px));
            prims
        }
    })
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

/// The scene's objects in the contract's order, drawn in `capas`.
fn objetos(
    s: &Sagital,
    capa: Capa,
    capas: Capas,
    con: Vec<Object>,
) -> Result<Vec<Object>, ErrorFigura> {
    let (ropa, carne) = (ropa(), carne());
    // The x-ray side has no ink hulls (glass over a hull doubles the edges).
    let mut v = match capa {
        Capa::RayosX => Vec::new(),
        Capa::Piel | Capa::Musculo => {
            contornos(&ropa, s, capas.piel).map_err(ErrorFigura::Malla)?
        }
    };
    if !v.is_empty() {
        v.push(Object::edges(Vec::new()));
    }
    v.extend(figura_en(&ropa, &carne, s, capas, con).map_err(ErrorFigura::Malla)?);
    Ok(v)
}

/// The bar's shaft across the body through the served `bar` point of frame
/// `i`, when one is served (no plates: they need their own rule).
fn barra(r: &Rango, i: usize) -> Vec<Object> {
    r.frames
        .get(i)
        .and_then(|f| f.points.iter().find(|p| p.name == "bar"))
        .map(|p| vec![Object::mesh(prisma(p.at.x, p.at.y))])
        .unwrap_or_default()
}

/// A hexagonal prism along x, centred at (0, `y`, `z`): six sides wound
/// outward, and the two caps. Served points are finite (JSON has no NaN), so
/// the mesh is always valid.
fn prisma(z: f64, y: f64) -> Mesh {
    use garust::pga::Point;
    const LADOS: usize = 6;
    let anillo = |x: f64| {
        (0..LADOS).map(move |k| {
            #[allow(clippy::cast_precision_loss)] // k < 6
            let a = std::f64::consts::TAU * k as f64 / LADOS as f64;
            Point::new(x, y + RADIO_BARRA_M * a.cos(), z + RADIO_BARRA_M * a.sin())
        })
    };
    let vertices: Vec<Point> = anillo(-MEDIA_BARRA_M)
        .chain(anillo(MEDIA_BARRA_M))
        .collect();
    let mut caras: Vec<MeshFace> = (0..LADOS)
        .map(|k| {
            let k1 = (k + 1) % LADOS;
            MeshFace::new(vec![k, k1, LADOS + k1, LADOS + k], 0)
        })
        .collect();
    caras.push(MeshFace::new((0..LADOS).rev().collect(), 0));
    caras.push(MeshFace::new((LADOS..2 * LADOS).collect(), 0));
    Mesh::new(vertices, caras, vec![rampa(tokens::ACERO, Layer::Solid)])
        .unwrap_or_else(|_| unreachable!("a finite hexagonal prism is a valid convex mesh"))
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

/// A three-tone material (fbf's `rampa`).
fn rampa(tonos: [Rgb; 3], capa: Layer) -> Material {
    Material::new(&tonos)
        .unwrap_or_else(|_| unreachable!("three tones are a valid ramp"))
        .with_layer(capa)
}

fn uno(tono: Rgb, capa: Layer) -> Material {
    rampa([tono; 3], capa)
}

/// The skin's materials (fbf's blue toy, `tres_d/materiales.rs`).
fn ropa() -> Ropa {
    Ropa {
        piel: rampa(tokens::PIEL, Layer::Skin),
        short: rampa(tokens::SHORT, Layer::Skin),
        tenis: rampa(tokens::TENIS, Layer::Skin),
        tinta: uno(tokens::TINTA, Layer::Skin),
        hueso_rayos: rampa(tokens::HUESO_RAYOS, Layer::Inner),
    }
}

/// What is under the skin (fbf's `humano_capas::carne`).
fn carne() -> Carne {
    let musculo = rampa(tokens::MUSCULO, Layer::Skin);
    Carne {
        musculo,
        sombra: uno(tokens::SOMBRA, Layer::Skin),
        carga: rampa(tokens::CARGA, Layer::Skin),
        hueso: rampa(tokens::HUESO, Layer::Skin),
        neutro: musculo.mix(&rampa(tokens::MANGA, Layer::Skin), 0.6),
    }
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
