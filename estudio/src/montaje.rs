//! SPEC-0069 §2.10 — the figure's motoreel objects, in motoreel-humano's
//! contract order (its §6): the ink hulls, one empty edges object, then the
//! figure with the bar, in the toy's materials. `escena` draws them and
//! `colocacion` measures them.

use motoreel::{Layer, Material, Mesh, MeshFace, Object, Rgb};
use motoreel_humano::{contornos, figura_en, Capas, Carne, Ropa, Sagital};

use crate::ajuste::ErrorFigura;
use crate::estado::Capa;
use crate::respuesta::Rango;
use crate::tokens;

/// Half the bar's length and its radius, m (fbf's `MEDIA_BARRA`, the shaft).
pub(crate) const MEDIA_BARRA_M: f64 = 1.1;
pub(crate) const RADIO_BARRA_M: f64 = 0.016;

/// The scene's objects in the contract's order, drawn in `capas` with
/// `ropa` and `carne` (the toy's, [`ropa`] and [`carne`], or `toque`'s pick
/// codes).
pub(crate) fn objetos(
    s: &Sagital,
    capa: Capa,
    capas: Capas,
    con: Vec<Object>,
    (ropa, carne): (&Ropa, &Carne),
) -> Result<Vec<Object>, ErrorFigura> {
    // The x-ray side has no ink hulls (glass over a hull doubles the edges).
    let mut v = match capa {
        Capa::RayosX => Vec::new(),
        Capa::Piel | Capa::Musculo => contornos(ropa, s, capas.piel).map_err(ErrorFigura::Malla)?,
    };
    if !v.is_empty() {
        v.push(Object::edges(Vec::new()));
    }
    v.extend(figura_en(ropa, carne, s, capas, con).map_err(ErrorFigura::Malla)?);
    Ok(v)
}

/// The skin's ink hulls on `s`: its outermost surface, around every part.
pub(crate) fn tinta(s: &Sagital) -> Result<Vec<Object>, ErrorFigura> {
    contornos(&ropa(), s, Capas::PIEL.piel).map_err(ErrorFigura::Malla)
}

/// The bar's shaft across the body through the served `bar` point of frame
/// `i`, when one is served (no plates: they need their own rule).
pub(crate) fn barra(r: &Rango, i: usize) -> Vec<Object> {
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

/// A three-tone material (fbf's `rampa`).
fn rampa(tonos: [Rgb; 3], capa: Layer) -> Material {
    Material::new(&tonos)
        .unwrap_or_else(|_| unreachable!("three tones are a valid ramp"))
        .with_layer(capa)
}

pub(crate) fn uno(tono: Rgb, capa: Layer) -> Material {
    rampa([tono; 3], capa)
}

/// The skin's materials (fbf's blue toy, `tres_d/materiales.rs`).
pub(crate) fn ropa() -> Ropa {
    Ropa {
        piel: rampa(tokens::PIEL, Layer::Skin),
        short: rampa(tokens::SHORT, Layer::Skin),
        tenis: rampa(tokens::TENIS, Layer::Skin),
        tinta: uno(tokens::TINTA, Layer::Skin),
        hueso_rayos: rampa(tokens::HUESO_RAYOS, Layer::Inner),
    }
}

/// What is under the skin (fbf's `humano_capas::carne`).
pub(crate) fn carne() -> Carne {
    let musculo = rampa(tokens::MUSCULO, Layer::Skin);
    Carne {
        musculo,
        sombra: uno(tokens::SOMBRA, Layer::Skin),
        carga: rampa(tokens::CARGA, Layer::Skin),
        hueso: rampa(tokens::HUESO, Layer::Skin),
        neutro: musculo.mix(&rampa(tokens::MANGA, Layer::Skin), 0.6),
    }
}
