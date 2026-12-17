//! SPEC-0069 §2.4 (the touch, picking the figure), slice 69-g2a — what a tap
//! on the app's canvas hits (R-0069 AC4), and the action that thing has.
//!
//! The figure is picked by colour, the colour-ID picking of off-screen
//! selection buffers: motoreel's primitives carry no part ids, so `escena`
//! draws the frame's muscle layer again with flat codes for colours
//! (`pasada`), three groups lit per pass, four passes for the twelve. The
//! geometry is the frame's, so the passes' surfaces line up one to one with
//! the drawn figure's.

use motoreel::{Layer, Paint, Prim2, Pt2, Rgb, Seg, Subpath};
use motoreel_humano::{Carne, Grupo, Ropa};

use crate::accion::Accion;
use crate::estado::{Capa, Estado, Modo};
use crate::montaje::uno;
use crate::reparto::{self, tam_px, y_px, Franja, BOTON_PT};
use crate::tablero::derecha;
use crate::{escena, grupos, hoja, tablero, tarjeta, tempo};

/// What a tap hits, top down (§2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blanco {
    /// The open sheet's close button.
    CerrarHoja,
    /// The open sheet anywhere else: it takes the tap.
    EnHoja,
    /// The open card's close button.
    CerrarTarjeta,
    /// The open card anywhere else: it takes the tap.
    EnTarjeta,
    /// A served board row: the group its joint's moment colours.
    Fila(Grupo),
    /// The scale and provenance line.
    Leyenda,
    /// A muscle group of the figure.
    Grupo(Grupo),
    /// Nothing.
    Nada,
}

impl Blanco {
    /// The action this hit has; `None` where the tap is taken and nothing
    /// changes. Which actions change the state is theirs to rule (a card
    /// opens only in the app's `Musculo`).
    #[must_use]
    pub fn accion(self) -> Option<Accion> {
        match self {
            Blanco::CerrarHoja => Some(Accion::Hoja(false)),
            Blanco::EnHoja | Blanco::EnTarjeta => None,
            Blanco::CerrarTarjeta | Blanco::Nada => Some(Accion::Elegir(None)),
            Blanco::Fila(g) | Blanco::Grupo(g) => Some(Accion::Elegir(Some(g))),
            Blanco::Leyenda => Some(Accion::Hoja(true)),
        }
    }
}

/// What a tap at canvas px `(x_px, y_px)` hits in `estado`'s frame at `t`,
/// top down: the open sheet, the open card, a served row, the legend, a
/// muscle group (in the app's `Musculo` only), nothing. Total: a point off
/// the canvas hits nothing; a figure that cannot be drawn has no group.
#[must_use]
pub fn blanco(estado: &Estado, t: f64, x_px: f64, y_px_: f64) -> Blanco {
    let p = (x_px, y_px_);
    if !hoja::piezas(estado).is_empty() {
        return if en_cruz(p, hoja::HOJA_PT) {
            Blanco::CerrarHoja
        } else if y_px_ >= y_px(hoja::HOJA_PT) {
            Blanco::EnHoja
        } else {
            Blanco::Nada
        };
    }
    if !tarjeta::piezas(estado, t).is_empty() {
        if en_cruz(p, tarjeta::HOJA_PT) {
            return Blanco::CerrarTarjeta;
        }
        if y_px_ >= y_px(tarjeta::HOJA_PT) {
            return Blanco::EnTarjeta;
        }
    }
    if !tablero::piezas(estado, t).is_empty() {
        if let Some(g) = fila(estado, t, p) {
            return Blanco::Fila(g);
        }
        if en_franja(p, reparto::ESCALA_Y_PROCEDENCIA) {
            return Blanco::Leyenda;
        }
    }
    mapa(estado, t)
        .and_then(|m| m.grupo_en(x_px, y_px_))
        .map_or(Blanco::Nada, Blanco::Grupo)
}

/// One surface of the drawn figure, in image units, and the group it
/// belongs to (`None`: bone, skin, the bar, or a muscle no group names).
#[derive(Clone, Debug, PartialEq)]
pub struct Superficie {
    /// Its outline, as the frame draws it.
    pub subpaths: Vec<Subpath<Pt2>>,
    /// Its group.
    pub grupo: Option<Grupo>,
    /// Its bounding box: least and greatest corner.
    caja: (Pt2, Pt2),
}

/// The drawn figure's surfaces, in paint order, each with its group.
#[derive(Clone, Debug, PartialEq)]
pub struct Mapa {
    superficies: Vec<Superficie>,
}

impl Mapa {
    /// The surfaces, far to near: the frame's figure paths, in order.
    #[must_use]
    pub fn superficies(&self) -> &[Superficie] {
        &self.superficies
    }

    /// The group of the nearest surface under canvas px `(x_px, y_px)`; `None`
    /// off the figure or over a surface of no group (it hides what is under
    /// it).
    #[must_use]
    pub fn grupo_en(&self, x_px: f64, y_px: f64) -> Option<Grupo> {
        let p = reparto::unidades(x_px, y_px);
        self.superficies
            .iter()
            .rev()
            .find(|s| dentro(s, p))
            .and_then(|s| s.grupo)
    }
}

/// The pick map of `estado`'s frame at `t`: only in the app's `Musculo`,
/// when the frame draws that layer whole (not the x-ray sweep) and the
/// figure can be drawn.
#[must_use]
pub fn mapa(estado: &Estado, t: f64) -> Option<Mapa> {
    if estado.modo != Modo::App || estado.capa != Capa::Musculo {
        return None;
    }
    let (ropa, carne) = (ropa_codigo(), carne_codigo());
    let pasadas: Vec<(Vec<Prim2>, &[Grupo])> = Grupo::TODOS
        .chunks(POR_PASADA)
        .map(|tanda| {
            let mut enciende = [None; POR_PASADA];
            for ((slot, g), k) in enciende.iter_mut().zip(tanda).zip(NIVELES) {
                *slot = Some((*g, k));
            }
            escena::pasada(estado, t, enciende, (&ropa, &carne))
                .ok()
                .flatten()
                .map(|prims| (prims, tanda))
        })
        .collect::<Option<_>>()?;
    resolver(&pasadas).ok()
}

/// Groups lit per pass: `Capas::enciende`'s slots.
const POR_PASADA: usize = 3;
/// The levels the slots are lit to: red at a third, two thirds and full.
const NIVELES: [f64; POR_PASADA] = [1.0 / 3.0, 2.0 / 3.0, 1.0];
/// The codes: an unlit muscle, the lit groups' full red, and the rest.
const NEGRO: Rgb = Rgb { r: 0, g: 0, b: 0 };
const ROJO: Rgb = Rgb { r: 255, g: 0, b: 0 };
const VERDE: Rgb = Rgb { r: 0, g: 255, b: 0 };
const AZUL: Rgb = Rgb { r: 0, g: 0, b: 255 };

/// The skin in one code, its layers the toy's: the finish shows and hides
/// the surfaces the frame shows and hides.
fn ropa_codigo() -> Ropa {
    Ropa {
        piel: uno(VERDE, Layer::Skin),
        short: uno(VERDE, Layer::Skin),
        tenis: uno(VERDE, Layer::Skin),
        tinta: uno(VERDE, Layer::Skin),
        hueso_rayos: uno(AZUL, Layer::Inner),
    }
}

/// An unlit muscle black, a lit group toward red, bone blue: `mix` of black
/// and red at a slot's level is that red, rounded.
fn carne_codigo() -> Carne {
    Carne {
        musculo: uno(NEGRO, Layer::Skin),
        sombra: uno(NEGRO, Layer::Skin),
        carga: uno(ROJO, Layer::Skin),
        hueso: uno(AZUL, Layer::Skin),
        neutro: uno(VERDE, Layer::Skin),
    }
}

/// Why passes could not be read together: they must draw the same surfaces.
#[derive(Debug)]
enum Desalineadas {
    Cuenta,
    Forma,
}

/// The map from the passes: surface `i` is the same in every pass, its
/// colour the code of its group in the pass that lights it.
fn resolver(pasadas: &[(Vec<Prim2>, &[Grupo])]) -> Result<Mapa, Desalineadas> {
    let caminos = |prims: &[Prim2]| -> Vec<(Vec<Subpath<Pt2>>, Option<Rgb>)> {
        prims
            .iter()
            .filter_map(|p| match p {
                Prim2::Path { subpaths, style } => Some((
                    subpaths.clone(),
                    style.fill.as_ref().and_then(|f| match f.paint {
                        Paint::Flat(c) => Some(c),
                        Paint::Gradient(_) => None,
                    }),
                )),
                _ => None,
            })
            .collect()
    };
    let leidas: Vec<_> = pasadas
        .iter()
        .map(|(p, tanda)| (caminos(p), *tanda))
        .collect();
    let Some((primera, _)) = leidas.first() else {
        return Ok(Mapa {
            superficies: Vec::new(),
        });
    };
    if leidas.iter().any(|(c, _)| c.len() != primera.len()) {
        return Err(Desalineadas::Cuenta);
    }
    let mut superficies = Vec::with_capacity(primera.len());
    for (i, (subpaths, _)) in primera.iter().enumerate() {
        let mut grupo = None;
        for (caminos, tanda) in &leidas {
            let (otros, color) = &caminos[i];
            if otros != subpaths {
                return Err(Desalineadas::Forma);
            }
            if let Some(g) = color.and_then(ranura).and_then(|k| tanda.get(k)) {
                grupo = Some(*g);
            }
        }
        superficies.push(Superficie {
            caja: caja(subpaths),
            subpaths: subpaths.clone(),
            grupo,
        });
    }
    Ok(Mapa { superficies })
}

/// The slot a code names: red at a third, two thirds or full is slot 0, 1
/// or 2; black, any other colour, none.
fn ranura(c: Rgb) -> Option<usize> {
    if c.g != 0 || c.b != 0 {
        return None;
    }
    // r = 255·k rounded, k ∈ {1/3, 2/3, 1}: 85, 170, 255.
    match (u16::from(c.r) * 3 + 127) / 255 {
        1 => Some(0),
        2 => Some(1),
        3 => Some(2),
        _ => None,
    }
}

/// Every point of `s`, handles included: a cubic lies in its hull.
fn puntos(s: &Subpath<Pt2>) -> impl Iterator<Item = Pt2> + '_ {
    std::iter::once(s.start).chain(s.segs.iter().flat_map(|seg| match *seg {
        Seg::Line(p) => vec![p],
        Seg::Cubic(a, b, p) => vec![a, b, p],
    }))
}

fn caja(subpaths: &[Subpath<Pt2>]) -> (Pt2, Pt2) {
    let inicio = (
        Pt2 {
            x: f64::INFINITY,
            y: f64::INFINITY,
        },
        Pt2 {
            x: f64::NEG_INFINITY,
            y: f64::NEG_INFINITY,
        },
    );
    subpaths
        .iter()
        .flat_map(puntos)
        .fold(inicio, |(lo, hi), p| {
            (
                Pt2 {
                    x: lo.x.min(p.x),
                    y: lo.y.min(p.y),
                },
                Pt2 {
                    x: hi.x.max(p.x),
                    y: hi.y.max(p.y),
                },
            )
        })
}

/// Pieces a cubic is cut into for the winding test.
const TROZOS_CUBICA: u32 = 8;

/// Whether `p` is inside `s` by the nonzero winding rule, every subpath
/// closed: the rule motoreel fills with (`Prim2::Path`).
fn dentro(s: &Superficie, p: Pt2) -> bool {
    let (lo, hi) = s.caja;
    if p.x < lo.x || p.x > hi.x || p.y < lo.y || p.y > hi.y {
        return false;
    }
    let mut vueltas = 0_i32;
    for sub in &s.subpaths {
        let mut a = sub.start;
        for b in plano(sub).chain(std::iter::once(sub.start)) {
            vueltas += cruce(a, b, p);
            a = b;
        }
    }
    vueltas != 0
}

/// `s`'s points after its start, a cubic cut into [`TROZOS_CUBICA`] lines.
fn plano(s: &Subpath<Pt2>) -> impl Iterator<Item = Pt2> + '_ {
    let mut a = s.start;
    s.segs.iter().flat_map(move |seg| {
        let v: Vec<Pt2> = match *seg {
            Seg::Line(b) => vec![b],
            Seg::Cubic(c1, c2, b) => (1..=TROZOS_CUBICA)
                .map(|k| bezier(a, c1, c2, b, f64::from(k) / f64::from(TROZOS_CUBICA)))
                .collect(),
        };
        if let Some(&ultimo) = v.last() {
            a = ultimo;
        }
        v
    })
}

/// The winding a directed edge `a → b` adds about `p` (Sunday's crossing
/// test, the standard nonzero-rule point-in-polygon).
fn cruce(a: Pt2, b: Pt2, p: Pt2) -> i32 {
    let izquierda = (b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y);
    if a.y <= p.y {
        i32::from(b.y > p.y && izquierda > 0.0)
    } else {
        -i32::from(b.y <= p.y && izquierda < 0.0)
    }
}

fn bezier(p0: Pt2, p1: Pt2, p2: Pt2, p3: Pt2, u: f64) -> Pt2 {
    let resto = 1.0 - u;
    let k = [
        resto * resto * resto,
        3.0 * resto * resto * u,
        3.0 * resto * u * u,
        u * u * u,
    ];
    Pt2 {
        x: k[0] * p0.x + k[1] * p1.x + k[2] * p2.x + k[3] * p3.x,
        y: k[0] * p0.y + k[1] * p1.y + k[2] * p2.y + k[3] * p3.y,
    }
}

/// Whether `p` is on the close button of a sheet whose top is `arriba_pt`.
fn en_cruz((x, y): (f64, f64), arriba_pt: f64) -> bool {
    let (bx, by) = tarjeta::boton_cerrar(arriba_pt);
    let lado = tam_px(BOTON_PT);
    (bx..=bx + lado).contains(&x) && (by..=by + lado).contains(&y)
}

/// Whether `p` is within the board's margins in `f`.
fn en_franja((x, y): (f64, f64), f: Franja) -> bool {
    (tablero::izquierda()..=derecha()).contains(&x)
        && (y_px(f.desde_pt)..=y_px(f.hasta_pt)).contains(&y)
}

/// The group a served row at `p` names: its joint's coloured group (§2.7).
fn fila(estado: &Estado, t: f64, p: (f64, f64)) -> Option<Grupo> {
    let r = estado.lugar.vigente.as_deref()?;
    let cuadro = tempo::cuadro_en(estado, t).and_then(|i| r.rango.frames.get(i))?;
    tablero::FILAS
        .iter()
        .find(|(art, franja)| {
            en_franja(p, *franja) && cuadro.moments.iter().any(|m| m.joint == *art)
        })
        .and_then(|(art, _)| grupos::fila(grupos::extensores(*art)).color)
}
