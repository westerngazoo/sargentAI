//! SPEC-0069 §2.10 — text as glyph outlines from the embedded fonts, so
//! Flutter paints paths only and app and reel share the same geometry
//! (R-0069 AC21, AC22). Prior art: rotorf-sico's `rf-marca` `Letras`
//! (`brand/rf-marca/src/texto.rs`), the same `ab_glyph`.

use std::sync::OnceLock;

use ab_glyph::{Font, FontRef, GlyphId, OutlineCurve};
use motoreel::path::{Seg, Subpath};
use motoreel::{Align, Fill, Paint, Prim2, Pt2, Rgb, Style};

use crate::reparto;

/// A face the design uses (rotorf-sico's `palette.toml` `[fonts]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cara {
    /// Saira, Regular: captions, read text.
    Saira,
    /// Saira Condensed, weight 800: titles.
    SairaCondensada,
    /// `JetBrains` Mono, weight 500: numbers and units.
    Mono,
}

const SAIRA: &[u8] = include_bytes!("../assets/fonts/Saira-400.ttf");
const SAIRA_CONDENSADA: &[u8] = include_bytes!("../assets/fonts/SairaCondensed-800.ttf");
const MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-500.ttf");

/// Each embedded font's family and its SIL OFL 1.1 text, shipped with the app.
pub const LICENCIAS: [(&str, &str); 3] = [
    ("Saira", include_str!("../assets/fonts/Saira-OFL.txt")),
    (
        "Saira Condensed",
        include_str!("../assets/fonts/SairaCondensed-OFL.txt"),
    ),
    (
        "JetBrains Mono",
        include_str!("../assets/fonts/JetBrainsMono-OFL.txt"),
    ),
];

/// The width of a space the face has no glyph for (none of the three has
/// U+202F): a thin space, a sixth of the em, narrower than a word space.
const ESPACIO_SIN_GLIFO_EM: f64 = 1.0 / 6.0;

fn fuente(cara: Cara) -> &'static FontRef<'static> {
    static CARAS: OnceLock<[FontRef<'static>; 3]> = OnceLock::new();
    let caras = CARAS.get_or_init(|| {
        let leer = |bytes: &'static [u8]| {
            FontRef::try_from_slice(bytes)
                .unwrap_or_else(|_| unreachable!("the embedded fonts are valid TrueType"))
        };
        [leer(SAIRA), leer(SAIRA_CONDENSADA), leer(MONO)]
    });
    match cara {
        Cara::Saira => &caras[0],
        Cara::SairaCondensada => &caras[1],
        Cara::Mono => &caras[2],
    }
}

/// Image units per font unit at `pt`.
fn escala(f: &FontRef<'_>, pt: f64) -> f64 {
    let em = reparto::tam_px(pt) / reparto::ESCALA;
    em / f64::from(f.units_per_em().unwrap_or(1000.0))
}

/// The glyphs of `s` and the pen's x before each, plus the total advance,
/// font units.
fn colocar(f: &FontRef<'_>, s: &str) -> (Vec<(char, GlyphId, f64)>, f64) {
    let upem = f64::from(f.units_per_em().unwrap_or(1000.0));
    let ids: Vec<(char, GlyphId)> = s.chars().map(|c| (c, f.glyph_id(c))).collect();
    let mut pluma = 0.0;
    let mut v = Vec::with_capacity(ids.len());
    for (k, &(c, id)) in ids.iter().enumerate() {
        v.push((c, id, pluma));
        let avance = if id.0 == 0 && c.is_whitespace() {
            ESPACIO_SIN_GLIFO_EM * upem
        } else {
            f64::from(f.h_advance_unscaled(id))
        };
        let kern = ids
            .get(k + 1)
            .map_or(0.0, |&(_, n)| f64::from(f.kern_unscaled(id, n)));
        pluma += avance + kern;
    }
    (v, pluma)
}

/// The advance width of `s` at `pt`, image units. Kerning is the font's
/// `kern` table's, which these three faces lack (theirs is GPOS, which
/// `ab_glyph` does not read): in practice, none.
#[must_use]
pub fn ancho(s: &str, cara: Cara, pt: f64) -> f64 {
    let f = fuente(cara);
    colocar(f, s).1 * escala(f, pt)
}

/// `s` as filled glyph outlines: `pt` phone points of em, the baseline at
/// `en` (image units, y up), aligned on `en` by `alinea`, in `color`. One
/// path per glyph with an outline; a space draws nothing.
#[must_use]
pub fn texto(s: &str, cara: Cara, pt: f64, en: Pt2, alinea: Align, color: Rgb) -> Vec<Prim2> {
    let f = fuente(cara);
    let k = escala(f, pt);
    let (glifos, total) = colocar(f, s);
    let x0 = en.x
        - match alinea {
            Align::Left => 0.0,
            Align::Center => total * k / 2.0,
            Align::Right => total * k,
        };
    let estilo = Style {
        stroke: color,
        width: 0.0,
        alpha: 1.0,
        fill: Some(Fill {
            paint: Paint::Flat(color),
            alpha: 1.0,
        }),
    };
    glifos
        .into_iter()
        .filter(|&(c, id, _)| !(id.0 == 0 && c.is_whitespace()))
        .filter_map(|(_, id, pluma)| {
            let a = |p: ab_glyph::Point| Pt2 {
                x: x0 + (pluma + f64::from(p.x)) * k,
                y: en.y + f64::from(p.y) * k,
            };
            let subpaths = contornos(&f.outline(id)?.curves, a);
            (!subpaths.is_empty()).then_some(Prim2::Path {
                subpaths,
                style: estilo,
            })
        })
        .collect()
}

/// A glyph's curves as closed subpaths: a new one wherever a curve does not
/// start where the last ended; quadratics raised to cubics exactly.
fn contornos(
    curvas: &[OutlineCurve],
    al_lienzo: impl Fn(ab_glyph::Point) -> Pt2,
) -> Vec<Subpath<Pt2>> {
    let mut subpaths: Vec<Subpath<Pt2>> = Vec::new();
    let mut fin: Option<ab_glyph::Point> = None;
    for curva in curvas {
        let (inicio, seg, final_) = match *curva {
            OutlineCurve::Line(desde, hasta) => (desde, Seg::Line(al_lienzo(hasta)), hasta),
            OutlineCurve::Quad(desde, control, hasta) => {
                let (d, c, h) = (al_lienzo(desde), al_lienzo(control), al_lienzo(hasta));
                let asa = |extremo: Pt2| Pt2 {
                    x: extremo.x + 2.0 / 3.0 * (c.x - extremo.x),
                    y: extremo.y + 2.0 / 3.0 * (c.y - extremo.y),
                };
                (desde, Seg::Cubic(asa(d), asa(h), h), hasta)
            }
            OutlineCurve::Cubic(desde, asa1, asa2, hasta) => (
                desde,
                Seg::Cubic(al_lienzo(asa1), al_lienzo(asa2), al_lienzo(hasta)),
                hasta,
            ),
        };
        if fin != Some(inicio) || subpaths.is_empty() {
            subpaths.push(Subpath {
                start: al_lienzo(inicio),
                segs: Vec::new(),
                closed: true,
            });
        }
        if let Some(sub) = subpaths.last_mut() {
            sub.segs.push(seg);
        }
        fin = Some(final_);
    }
    subpaths
}

/// A number and its unit joined by the thin no-break space U+202F
/// (rotorf-sico `brand/notation.md`).
#[must_use]
pub fn con_unidad(numero: &str, unidad: &str) -> String {
    format!("{numero}\u{202F}{unidad}")
}
