//! SPEC-0069 §2.10, slice 69-f3 — where the figure goes and how big: the
//! scale fitted to the served body, and the floor's height on the canvas.
//! One scale per body: it reads the body alone, so it holds across load,
//! depth and turn, and the figure never breathes.

use motoreel::Shape;

use crate::ajuste::{ajuste, largo, ErrorFigura};
pub use crate::estado::Colocacion;
use crate::respuesta::Rango;
use crate::{camara, montaje, pose, reparto};

/// How far the bar's shaft reaches from the upright hip's vertical (the
/// first frame's ankle), as a fraction of the leg (`thigh` + `shank`), at
/// most. Measured on the squat: a near-empty bar (0.5 kg) reaches farthest,
/// 0.257 of the leg at every height from 1.40 to 2.20 m (the body's own
/// balance sets it); a loaded bar rides nearer the mid-foot. The squat's
/// tests check the served bar against it.
const ALCANCE_BARRA: f64 = 0.3;
/// Room around the upright body for the served frames, m: their trunk leans
/// a few degrees and their hip sits a few cm in front of the ankle, while
/// the upright body stands over it. Measured on the squat: with none, the
/// head reaches up to 1 px past the region's top; with this, it stays 3–4 px
/// under it.
const HOLGURA_M: f64 = 0.05;

impl Colocacion {
    /// The canvas px of the orbit's centre `centro` (world, m, y up): the
    /// middle of the figure's region, at its height above the floor.
    #[must_use]
    pub fn centro_px(&self, centro: [f64; 3]) -> (f64, f64) {
        (
            f64::midpoint(reparto::FIGURA_X.0, reparto::FIGURA_X.1),
            self.piso_px - centro[1] * self.px_por_m,
        )
    }
}

/// The place for `rango`'s body: the largest scale at which the body
/// standing upright ([`pose::erguida`]) and a 2.2 m bar within
/// `ALCANCE_BARRA` of the leg from its hip's vertical fit [`reparto::FIGURA_X`] ×
/// [`reparto::FIGURA_Y`] from every azimuth, the lowest point on the
/// region's bottom. It reads the served body lengths and the first frame's
/// ankle only, the bar assumed whether served or not, so it is one place per
/// body, whatever the load. The bounds hold about the upright hip's vertical,
/// not the orbit's centre (the first served hip): that hip moves with the
/// load, and a place measured about it would move too; `HOLGURA_M` covers the
/// few cm between them. That no served frame leaves the upright body's
/// bounds is the squat's premise, checked by its tests; each exercise added
/// checks it again, as it states its [`camara::vista_inicial`].
///
/// # Errors
///
/// As [`ajuste`] and [`pose::erguida`]: a length or the ankle missing or
/// refused, or a pose the figure refuses; [`ErrorFigura::Malla`] when a part
/// cannot be moved to the upright pose.
pub fn colocacion(rango: &Rango) -> Result<Colocacion, ErrorFigura> {
    let ajuste = ajuste(rango)?;
    let (erguida, cadera) = pose::erguida(rango, &ajuste)?;
    let alcance = ALCANCE_BARRA * (largo(rango, "thigh")? + largo(rango, "shank")?);
    let piel = montaje::tinta(&erguida)?;
    // Each point by its radius about the hip's vertical and its height over
    // the hip (world z is the sagittal x).
    let mut puntos: Vec<(f64, f64)> = piel
        .iter()
        .filter_map(|o| match &o.shape {
            Shape::Mesh(m) => Some((m, o.track.eval(0.0))),
            _ => None,
        })
        .flat_map(|(m, pose)| {
            m.vertices().iter().map(move |v| {
                let (x, y, z) = v.transform(&pose).to_euclidean();
                (x.hypot(z - cadera.0) + HOLGURA_M, y - cadera.1)
            })
        })
        .collect();
    let hombro = erguida
        .articulacion("upper_arm_l")
        .unwrap_or_else(|| unreachable!("`Cuerpo::parse` requires `upper_arm_l`"))[1];
    puntos.push((
        (montaje::MEDIA_BARRA_M + montaje::RADIO_BARRA_M).hypot(alcance),
        hombro - cadera.1,
    ));
    let (ancho, arriba, abajo) = puntos.iter().fold((0f64, 0f64, 0f64), |m, &(r, h)| {
        let c = cotas(r, h);
        (m.0.max(c.0), m.1.max(c.1), m.2.max(c.2))
    });
    let d = camara::DISTANCIA_M;
    let (x0, x1) = reparto::FIGURA_X;
    let (y0, y1) = reparto::FIGURA_Y;
    let px_por_m = ((x1 - x0) / 2.0 / (d * ancho)).min((y1 - y0) / (d * (arriba + abajo)));
    Ok(Colocacion {
        px_por_m,
        piso_px: y1 - px_por_m * d * abajo + cadera.1 * px_por_m,
    })
}

/// Over every azimuth of the orbit, how far a point at radius `r` from the
/// centre's vertical and height `h` over it reaches on the image plane, in
/// units of the orbit's distance: sideways, up and down (SPEC-0069 §2.10).
/// The sideways reach `r / √(A² − B²)` is the exact maximum over the
/// azimuth for `h ≥ 0`, an upper bound for `h < 0` (`|h|` takes the nearer
/// depth); up and down take the worst depth and tilt at once, an upper bound.
/// A point with no reach upward (or downward) gives 0 there.
fn cotas(r: f64, h: f64) -> (f64, f64, f64) {
    let (sen, cos) = camara::ELEVACION.to_radians().sin_cos();
    let a = camara::DISTANCIA_M - h.abs() * sen;
    let b = r * cos;
    // A > B: motoreel-humano takes lengths within 0.5–2 times its own
    // (`Base::new`, `Medidas::new`), so every point lies within ~2.5 m of the
    // hip and the bar within 1.2 m, while the orbit is 4.3 m away.
    let cerca = a - b;
    (
        r / (a * a - b * b).sqrt(),
        ((h * cos + r * sen) / cerca).max(0.0),
        ((-h * cos + r * sen) / cerca).max(0.0),
    )
}
