//! SPEC-0069 §2.13a — `primlist`: a frame as a little-endian binary list,
//! the contract the hosts' decoders follow (the web preview's `primlist.js`,
//! 69-j's Dart one).
//!
//! Version 1. The header is the version (`u8`) and the record count (`u32`).
//! Each record is its kind (`u8`), its style, then the kind's points.
//! Coordinates, widths, alphas and sizes are `f32`: image units near ±2 keep
//! about 1e-7 of precision, far below a pixel.

use motoreel::{Align, Fill, Paint, Prim2, Pt2, Rgb, Seg, Style, Subpath};

/// The list's format version, its first byte.
pub const VERSION: u8 = 1;

const PUNTO: u8 = 0;
const SEGMENTO: u8 = 1;
const POLILINEA: u8 = 2;
const ARISTAS: u8 = 3;
const TEXTO: u8 = 4;
const CAMINO: u8 = 5;

const SIN_RELLENO: u8 = 0;
const RELLENO_PLANO: u8 = 1;

const RECTA: u8 = 0;
const CUBICA: u8 = 1;

/// Why a list cannot be written or read. Every malformed input is one of
/// these: decoding never panics and never reserves memory a count claims
/// before the bytes behind it are there.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErrorPrimlist {
    /// The primitive at `indice` has a gradient fill, which the list does
    /// not carry (the Estudio never draws one).
    #[error("la primitiva {indice} tiene un degradado")]
    Degradado {
        /// Its position in the list.
        indice: usize,
    },
    /// The primitive at `indice` holds a count, a text length or a face
    /// that does not fit a `u32`; for a list of more than `u32::MAX`
    /// primitives, `indice` is the list's length.
    #[error("la primitiva {indice} no cabe en un u32")]
    Grande {
        /// Its position in the list.
        indice: usize,
    },
    /// The first byte is not [`VERSION`].
    #[error("versión desconocida: {0}")]
    Version(u8),
    /// The bytes end before the list does.
    #[error("la lista está cortada")]
    Corta,
    /// A record's kind is not 0–5.
    #[error("tipo de primitiva desconocido: {0}")]
    Tipo(u8),
    /// A fill tag is not 0 (none) or 1 (flat).
    #[error("relleno desconocido: {0}")]
    Relleno(u8),
    /// A text's alignment is not 0 (left), 1 (centre) or 2 (right).
    #[error("alineación desconocida: {0}")]
    Alineacion(u8),
    /// A subpath's `closed` byte is not 0 or 1.
    #[error("cierre desconocido: {0}")]
    Cerrado(u8),
    /// A path segment's tag is not 0 (line) or 1 (cubic).
    #[error("segmento desconocido: {0}")]
    Segmento(u8),
    /// A text's bytes are not UTF-8.
    #[error("el texto no es UTF-8")]
    Utf8,
    /// Bytes remain after the last record.
    #[error("sobran bytes tras el último registro")]
    Sobrante,
}

/// `prims` as a version-1 list.
///
/// # Errors
/// [`ErrorPrimlist::Degradado`] naming the first primitive with a gradient
/// fill, on any kind; [`ErrorPrimlist::Grande`] naming the first whose
/// count, text length or face exceeds `u32::MAX`.
pub fn codificar(prims: &[Prim2]) -> Result<Vec<u8>, ErrorPrimlist> {
    let mut e = Escritor::default();
    e.byte(VERSION);
    e.cuenta(prims.len()).ok_or(ErrorPrimlist::Grande {
        indice: prims.len(),
    })?;
    for (indice, p) in prims.iter().enumerate() {
        escribir(&mut e, p).map_err(|falla| match falla {
            Falla::Degradado => ErrorPrimlist::Degradado { indice },
            Falla::Grande => ErrorPrimlist::Grande { indice },
        })?;
    }
    Ok(e.0)
}

/// The primitives of a version-1 list. Every value comes back as written:
/// an `f32` widened to `f64`.
///
/// # Errors
/// [`ErrorPrimlist::Corta`] when the bytes end early (an empty input
/// included, and a length no `usize` holds, which only a 16-bit target
/// meets), [`ErrorPrimlist::Sobrante`] when bytes follow the last record,
/// and the variant naming an unknown version, kind, fill, alignment, closing
/// byte or segment tag, or [`ErrorPrimlist::Utf8`] for a text that is not.
pub fn decodificar(bytes: &[u8]) -> Result<Vec<Prim2>, ErrorPrimlist> {
    let mut l = Lector(bytes);
    let version = l.byte()?;
    let n = l.u32()?;
    if version != VERSION {
        return Err(ErrorPrimlist::Version(version));
    }
    // No `with_capacity(n)`: `n` is the host's claim, not yet its bytes.
    let mut prims = Vec::new();
    for _ in 0..n {
        prims.push(leer(&mut l)?);
    }
    if l.0.is_empty() {
        Ok(prims)
    } else {
        Err(ErrorPrimlist::Sobrante)
    }
}

// -------------------------------------------------------------- writing --

/// Why one primitive cannot be written; [`codificar`] adds its index.
enum Falla {
    Degradado,
    Grande,
}

#[derive(Default)]
struct Escritor(Vec<u8>);

impl Escritor {
    fn byte(&mut self, b: u8) {
        self.0.push(b);
    }

    #[allow(clippy::cast_possible_truncation)] // The format's precision (§2.13a).
    fn f32(&mut self, x: f64) {
        self.0.extend_from_slice(&(x as f32).to_le_bytes());
    }

    /// `n` as a `u32`; `None` when it does not fit.
    fn cuenta(&mut self, n: usize) -> Option<()> {
        let n = u32::try_from(n).ok()?;
        self.0.extend_from_slice(&n.to_le_bytes());
        Some(())
    }

    fn pt(&mut self, p: Pt2) {
        self.f32(p.x);
        self.f32(p.y);
    }

    fn rgb(&mut self, c: Rgb) {
        self.0.extend_from_slice(&[c.r, c.g, c.b]);
    }

    fn estilo(&mut self, s: &Style) -> Result<(), Falla> {
        self.rgb(s.stroke);
        self.f32(s.width);
        self.f32(s.alpha);
        match s.fill {
            None => self.byte(SIN_RELLENO),
            Some(Fill {
                paint: Paint::Flat(c),
                alpha,
            }) => {
                self.byte(RELLENO_PLANO);
                self.rgb(c);
                self.f32(alpha);
            }
            Some(Fill {
                paint: Paint::Gradient(_),
                ..
            }) => return Err(Falla::Degradado),
        }
        Ok(())
    }
}

fn escribir(e: &mut Escritor, p: &Prim2) -> Result<(), Falla> {
    match p {
        Prim2::Point { at, style } => {
            e.byte(PUNTO);
            e.estilo(style)?;
            e.pt(*at);
        }
        Prim2::Segment { a, b, style } => {
            e.byte(SEGMENTO);
            e.estilo(style)?;
            e.pt(*a);
            e.pt(*b);
        }
        Prim2::Polyline { points, style } => {
            e.byte(POLILINEA);
            e.estilo(style)?;
            e.cuenta(points.len()).ok_or(Falla::Grande)?;
            for q in points {
                e.pt(*q);
            }
        }
        Prim2::Edges { segments, style } => {
            e.byte(ARISTAS);
            e.estilo(style)?;
            e.cuenta(segments.len()).ok_or(Falla::Grande)?;
            for (a, b) in segments {
                e.pt(*a);
                e.pt(*b);
            }
        }
        Prim2::Text {
            at,
            text,
            size,
            align,
            face,
            style,
        } => {
            e.byte(TEXTO);
            e.estilo(style)?;
            e.pt(*at);
            e.f32(*size);
            e.byte(match align {
                Align::Left => 0,
                Align::Center => 1,
                Align::Right => 2,
            });
            e.cuenta(*face).ok_or(Falla::Grande)?;
            e.cuenta(text.len()).ok_or(Falla::Grande)?;
            e.0.extend_from_slice(text.as_bytes());
        }
        Prim2::Path { subpaths, style } => {
            e.byte(CAMINO);
            e.estilo(style)?;
            e.cuenta(subpaths.len()).ok_or(Falla::Grande)?;
            for s in subpaths {
                e.pt(s.start);
                e.byte(u8::from(s.closed));
                e.cuenta(s.segs.len()).ok_or(Falla::Grande)?;
                for seg in &s.segs {
                    match *seg {
                        Seg::Line(q) => {
                            e.byte(RECTA);
                            e.pt(q);
                        }
                        Seg::Cubic(h1, h2, q) => {
                            e.byte(CUBICA);
                            e.pt(h1);
                            e.pt(h2);
                            e.pt(q);
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

// -------------------------------------------------------------- reading --

/// The bytes not yet read.
struct Lector<'a>(&'a [u8]);

impl<'a> Lector<'a> {
    fn tomar(&mut self, n: usize) -> Result<&'a [u8], ErrorPrimlist> {
        if self.0.len() < n {
            return Err(ErrorPrimlist::Corta);
        }
        let (cabeza, resto) = self.0.split_at(n);
        self.0 = resto;
        Ok(cabeza)
    }

    fn arreglo<const N: usize>(&mut self) -> Result<[u8; N], ErrorPrimlist> {
        let mut a = [0; N];
        a.copy_from_slice(self.tomar(N)?);
        Ok(a)
    }

    fn byte(&mut self) -> Result<u8, ErrorPrimlist> {
        Ok(self.arreglo::<1>()?[0])
    }

    fn u32(&mut self) -> Result<u32, ErrorPrimlist> {
        Ok(u32::from_le_bytes(self.arreglo()?))
    }

    fn f32(&mut self) -> Result<f64, ErrorPrimlist> {
        Ok(f64::from(f32::from_le_bytes(self.arreglo()?)))
    }

    fn pt(&mut self) -> Result<Pt2, ErrorPrimlist> {
        Ok(Pt2 {
            x: self.f32()?,
            y: self.f32()?,
        })
    }

    fn rgb(&mut self) -> Result<Rgb, ErrorPrimlist> {
        let [r, g, b] = self.arreglo()?;
        Ok(Rgb { r, g, b })
    }

    fn estilo(&mut self) -> Result<Style, ErrorPrimlist> {
        let stroke = self.rgb()?;
        let width = self.f32()?;
        let alpha = self.f32()?;
        let fill = match self.byte()? {
            SIN_RELLENO => None,
            RELLENO_PLANO => {
                let c = self.rgb()?;
                Some(Fill::solid(c, self.f32()?))
            }
            otro => return Err(ErrorPrimlist::Relleno(otro)),
        };
        Ok(Style {
            stroke,
            width,
            alpha,
            fill,
        })
    }

    /// `n` items read by `uno`, grown as they are read: a count is never
    /// trusted for an allocation.
    fn varios<T>(
        &mut self,
        n: u32,
        mut uno: impl FnMut(&mut Self) -> Result<T, ErrorPrimlist>,
    ) -> Result<Vec<T>, ErrorPrimlist> {
        let mut v = Vec::new();
        for _ in 0..n {
            v.push(uno(self)?);
        }
        Ok(v)
    }
}

fn leer(l: &mut Lector<'_>) -> Result<Prim2, ErrorPrimlist> {
    let tipo = l.byte()?;
    if tipo > CAMINO {
        return Err(ErrorPrimlist::Tipo(tipo));
    }
    let style = l.estilo()?;
    Ok(match tipo {
        PUNTO => Prim2::Point { at: l.pt()?, style },
        SEGMENTO => Prim2::Segment {
            a: l.pt()?,
            b: l.pt()?,
            style,
        },
        POLILINEA => {
            let n = l.u32()?;
            Prim2::Polyline {
                points: l.varios(n, Lector::pt)?,
                style,
            }
        }
        ARISTAS => {
            let n = l.u32()?;
            Prim2::Edges {
                segments: l.varios(n, |l| Ok((l.pt()?, l.pt()?)))?,
                style,
            }
        }
        TEXTO => leer_texto(l, &style)?,
        // CAMINO, the only kind left past the guard above.
        _ => {
            let n = l.u32()?;
            Prim2::Path {
                subpaths: l.varios(n, leer_subcamino)?,
                style,
            }
        }
    })
}

fn leer_texto(l: &mut Lector<'_>, style: &Style) -> Result<Prim2, ErrorPrimlist> {
    let at = l.pt()?;
    let size = l.f32()?;
    let align = match l.byte()? {
        0 => Align::Left,
        1 => Align::Center,
        2 => Align::Right,
        otro => return Err(ErrorPrimlist::Alineacion(otro)),
    };
    let face = usize::try_from(l.u32()?).map_err(|_| ErrorPrimlist::Corta)?;
    let largo = usize::try_from(l.u32()?).map_err(|_| ErrorPrimlist::Corta)?;
    let text = std::str::from_utf8(l.tomar(largo)?)
        .map_err(|_| ErrorPrimlist::Utf8)?
        .to_owned();
    Ok(Prim2::Text {
        at,
        text,
        size,
        align,
        face,
        style: *style,
    })
}

fn leer_subcamino(l: &mut Lector<'_>) -> Result<Subpath<Pt2>, ErrorPrimlist> {
    let start = l.pt()?;
    let closed = match l.byte()? {
        0 => false,
        1 => true,
        otro => return Err(ErrorPrimlist::Cerrado(otro)),
    };
    let n = l.u32()?;
    let segs = l.varios(n, |l| match l.byte()? {
        RECTA => Ok(Seg::Line(l.pt()?)),
        CUBICA => Ok(Seg::Cubic(l.pt()?, l.pt()?, l.pt()?)),
        otro => Err(ErrorPrimlist::Segmento(otro)),
    })?;
    Ok(Subpath {
        start,
        segs,
        closed,
    })
}
