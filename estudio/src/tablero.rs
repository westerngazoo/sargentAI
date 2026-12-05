//! SPEC-0069 §2.7, §2.9, §2.11, slice 69-f2a — the board under the figure:
//! the header by layer, the help pill, the hip and knee rows with their
//! numbers and five-step bars, the legend, and in the app the compact line
//! of the uncoloured moments and the work line. Data first (`piezas`, canvas
//! px, y down), then drawn (`dibujar`), so the layout tests read the pieces
//! and the drawing tests read the primitives.

use motoreel::path::{Seg, Subpath};
use motoreel::{Align, Fill, Paint, Prim2, Rgb, Style};

use crate::escala::{self, fraccion, nivel, PASOS};
use crate::estado::{Capa, Estado, Modo};
use crate::letras::{self, con_unidad, miles, Cara};
use crate::reparto::{
    self, Franja, ENCABEZADO_PT, ETIQUETA_PT, FILA_CADERA, FILA_RODILLA, LECTURA_PT, LIENZO,
    SIN_COLOR, TABLERO_PT,
};
use crate::respuesta::{Articulacion, Momento};
use crate::{tempo, textos, tokens};

/// One piece of the board, in canvas px (y down).
#[derive(Clone, Debug, PartialEq)]
pub enum Pieza {
    /// A line of text: its baseline at `y_px`, aligned on `x_px`.
    Texto {
        /// What it says.
        texto: String,
        /// Its face.
        cara: Cara,
        /// Its size, phone pt.
        pt: f64,
        /// Its anchor, px.
        x_px: f64,
        /// Its baseline, px.
        y_px: f64,
        /// How it aligns on `x_px`.
        alinea: Align,
        /// Its colour, a solid palette token.
        color: Rgb,
    },
    /// A moment's five-step bar, its top-left corner at (`x_px`, `y_px`).
    Barra {
        /// Its left edge, px.
        x_px: f64,
        /// Its top, px.
        y_px: f64,
        /// The lit step, `0..PASOS` (`escala::nivel`).
        paso: u8,
        /// The moment is above the scale (AC16). Drawn as the top step, the
        /// row's «fuera de escala» text marks it; the flag stays in the data
        /// for the host's hit-testing and for the reel's compact card (69-h).
        fuera_de_escala: bool,
    },
}

/// The board's rows: the leg joints, each in its band.
const FILAS: [(Articulacion, Franja); 2] = [
    (Articulacion::Hip, FILA_CADERA),
    (Articulacion::Knee, FILA_RODILLA),
];
/// The board's left and right margins, px.
const MARGEN_PX: f64 = 60.0;
/// Below a row's top: the label's and the number's baseline, pt.
const FILA_TEXTO_PT: f64 = 17.0;
/// Below a row's top: the bar's top, pt.
const FILA_BARRA_PT: f64 = 23.0;
/// Below a row's top: the «fuera de escala» mark's baseline, pt.
const FILA_MARCA_PT: f64 = 33.0;
/// The help pill's baseline, pt: inside `reparto::PASTILLA`.
const PASTILLA_PT: f64 = 368.0;
/// The legend's baseline, pt: low in its band, its descenders still above
/// the reel limit (1460 px).
const LEYENDA_PT: f64 = 565.0;
/// The work line's baseline, pt: under the compact line.
const TRABAJO_PT: f64 = 640.0;
/// The work's number, pt below the work line.
const TRABAJO_CIFRA_PT: f64 = 664.0;
/// The compact line's baseline, pt above its band's foot: room for its
/// descenders.
const SIN_COLOR_SOBRE_PIE_PT: f64 = 2.0;
/// The row numbers' size, pt.
const CIFRA_PT: f64 = 20.0;
/// A swatch's width and the gap after it, px.
const MUESTRA_PX: (f64, f64) = (104.0, 8.0);
/// A swatch's height, pt.
const MUESTRA_ALTO_PT: f64 = 9.0;

/// The board for `estado` at `t`: none without a drawn frame (no answer, a
/// rejected range) or for an exercise without a scale (no bar on a guessed
/// scale, §2.8). The numbers are the served frame's (`tempo::cuadro_en`), as
/// served: never doubled, halved or signed (AC15).
#[must_use]
pub fn piezas(estado: &Estado, t: f64) -> Vec<Pieza> {
    let Some(respuesta) = estado.lugar.vigente.as_deref() else {
        return Vec::new();
    };
    let Some(cuadro) = tempo::cuadro_en(estado, t).and_then(|i| respuesta.rango.frames.get(i))
    else {
        return Vec::new();
    };
    let Some(escala_nm) = escala::escala(&estado.lugar.ejercicio) else {
        return Vec::new();
    };
    let mut ps = vec![encabezado(estado.capa), pastilla(estado.capa)];
    for (art, franja) in FILAS {
        if let Some(m) = cuadro.moments.iter().find(|m| m.joint == art) {
            ps.extend(fila(m, estado.capa, franja, escala_nm));
        }
    }
    ps.push(leyenda(escala_nm));
    if estado.modo == Modo::App {
        ps.extend(sin_color(&cuadro.moments));
        ps.extend(respuesta.rango.work_j.map(trabajo).into_iter().flatten());
    }
    ps
}

/// The pieces drawn, in order: texts through `letras::texto`, bars as five
/// flat-filled swatches; image units of `reparto::VISTA`.
#[must_use]
pub fn dibujar(piezas: &[Pieza]) -> Vec<Prim2> {
    piezas
        .iter()
        .flat_map(|p| match p {
            Pieza::Texto {
                texto,
                cara,
                pt,
                x_px,
                y_px,
                alinea,
                color,
            } => letras::texto(
                texto,
                *cara,
                *pt,
                reparto::unidades(*x_px, *y_px),
                *alinea,
                *color,
            ),
            Pieza::Barra {
                x_px, y_px, paso, ..
            } => barra(*x_px, *y_px, *paso),
        })
        .collect()
}

/// A text piece, anchored at `x_px` canvas px, its baseline at `y_pt` phone
/// pt (the README's unit for heights).
fn linea(
    texto: String,
    (cara, pt): (Cara, f64),
    x_px: f64,
    y_pt: f64,
    alinea: Align,
    color: Rgb,
) -> Pieza {
    Pieza::Texto {
        texto,
        cara,
        pt,
        x_px,
        y_px: reparto::y_px(y_pt),
        alinea,
        color,
    }
}

/// The header: the colour is the joint's moment in `Musculo` (AC13).
fn encabezado(capa: Capa) -> Pieza {
    let s = match capa {
        Capa::Musculo => textos::ENCABEZADO_COLOR,
        Capa::Piel | Capa::RayosX => textos::ENCABEZADO,
    };
    linea(
        s.to_owned(),
        (Cara::Mono, TABLERO_PT),
        MARGEN_PX,
        ENCABEZADO_PT,
        Align::Left,
        tokens::TEXTO_TENUE,
    )
}

/// The help pill: in `Musculo` it says the colour is not activation, and
/// stays (AC13).
fn pastilla(capa: Capa) -> Pieza {
    let s = match capa {
        Capa::Musculo => textos::PASTILLA_COLOR,
        Capa::Piel | Capa::RayosX => textos::PASTILLA,
    };
    linea(
        s.to_owned(),
        (Cara::Saira, LECTURA_PT),
        LIENZO.0 / 2.0,
        PASTILLA_PT,
        Align::Center,
        tokens::TEXTO,
    )
}

/// `nm`'s size, rounded, its digit groups split, with its unit: the board
/// never signs a moment. `nm` is served, so finite (served JSON has no NaN).
fn cifra(nm: f64, unidad: &str) -> String {
    // A served moment or work is finite and far below u64::MAX.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    con_unidad(&miles(nm.abs().round() as u64), unidad)
}

/// A leg row in `franja`: its label (both legs, AC15), its number, its bar,
/// and «fuera de escala» above the scale (AC16).
fn fila(m: &Momento, capa: Capa, franja: Franja, escala_nm: f64) -> Vec<Pieza> {
    let n = nivel(m.moment, escala_nm);
    let base = franja.desde_pt + FILA_TEXTO_PT;
    let mut ps = vec![
        linea(
            textos::fila(m.joint, capa),
            (Cara::SairaCondensada, LECTURA_PT),
            MARGEN_PX,
            base,
            Align::Left,
            tokens::TEXTO,
        ),
        linea(
            cifra(m.moment, "N·m"),
            (Cara::Mono, CIFRA_PT),
            LIENZO.0 - MARGEN_PX,
            base,
            Align::Right,
            tokens::TEXTO,
        ),
        Pieza::Barra {
            x_px: MARGEN_PX,
            y_px: reparto::y_px(franja.desde_pt + FILA_BARRA_PT),
            paso: n.paso,
            fuera_de_escala: n.fuera_de_escala,
        },
    ];
    if n.fuera_de_escala {
        ps.push(linea(
            textos::FUERA_DE_ESCALA.to_owned(),
            (Cara::Saira, ETIQUETA_PT),
            LIENZO.0 - MARGEN_PX,
            franja.desde_pt + FILA_MARCA_PT,
            Align::Right,
            tokens::AVISO,
        ));
    }
    ps
}

/// The legend: the scale and the provenance label (AC17), one centred
/// line: as two pieces they do not fit between the margins.
fn leyenda(escala_nm: f64) -> Pieza {
    linea(
        format!("{} · {}", textos::escala(escala_nm), textos::PROCEDENCIA),
        (Cara::Saira, ETIQUETA_PT),
        LIENZO.0 / 2.0,
        LEYENDA_PT,
        Align::Center,
        tokens::TEXTO_TENUE,
    )
}

/// The app's compact line: every served moment but the leg rows', named and
/// uncoloured (§2.7); none when there is no other.
fn sin_color(momentos: &[Momento]) -> Option<Pieza> {
    let otros: Vec<String> = momentos
        .iter()
        .filter(|m| FILAS.iter().all(|&(art, _)| art != m.joint))
        .map(|m| format!("{} {}", textos::corto(m.joint), cifra(m.moment, "N·m")))
        .collect();
    (!otros.is_empty()).then(|| {
        linea(
            format!("{} · {}", textos::SIN_COLOR, otros.join(" · ")),
            (Cara::Saira, LECTURA_PT),
            MARGEN_PX,
            SIN_COLOR.hasta_pt - SIN_COLOR_SOBRE_PIE_PT,
            Align::Left,
            tokens::TEXTO_TENUE,
        )
    })
}

/// The app's work line and its served number under it, centred (AC19).
fn trabajo(work_j: f64) -> [Pieza; 2] {
    [
        linea(
            textos::TRABAJO.to_owned(),
            (Cara::Saira, LECTURA_PT),
            LIENZO.0 / 2.0,
            TRABAJO_PT,
            Align::Center,
            tokens::TEXTO,
        ),
        linea(
            cifra(work_j, "J"),
            (Cara::Mono, CIFRA_PT),
            LIENZO.0 / 2.0,
            TRABAJO_CIFRA_PT,
            Align::Center,
            tokens::TEXTO,
        ),
    ]
}

/// The colour of swatch `i` lit: from `monito-musculo` to `monito-naranja`,
/// as the figure's lit group goes from its muscle to its load colour.
fn encendida(i: u8) -> Rgb {
    let k = fraccion(i);
    let (a, b) = (tokens::MUSCULO[1], tokens::CARGA[1]);
    // Each channel lies between two `u8`s, so the rounded mix fits one.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let mezcla = |x: u8, y: u8| (f64::from(x) + (f64::from(y) - f64::from(x)) * k).round() as u8;
    Rgb {
        r: mezcla(a.r, b.r),
        g: mezcla(a.g, b.g),
        b: mezcla(a.b, b.b),
    }
}

/// A bar's five swatches from (`x`, `y`) px, lit up to `paso`.
fn barra(x: f64, y: f64, paso: u8) -> Vec<Prim2> {
    let alto = reparto::tam_px(MUESTRA_ALTO_PT);
    (0..PASOS)
        .map(|i| {
            let color = if i <= paso {
                encendida(i)
            } else {
                tokens::APAGADA
            };
            let x0 = x + f64::from(i) * (MUESTRA_PX.0 + MUESTRA_PX.1);
            rectangulo(x0, y, MUESTRA_PX.0, alto, color)
        })
        .collect()
}

/// A flat-filled rectangle, its top-left corner at (`x`, `y`) px.
fn rectangulo(x: f64, y: f64, ancho: f64, alto: f64, color: Rgb) -> Prim2 {
    let esquina = |x, y| reparto::unidades(x, y);
    Prim2::Path {
        subpaths: vec![Subpath {
            start: esquina(x, y),
            segs: vec![
                Seg::Line(esquina(x + ancho, y)),
                Seg::Line(esquina(x + ancho, y + alto)),
                Seg::Line(esquina(x, y + alto)),
            ],
            closed: true,
        }],
        style: Style {
            stroke: color,
            width: 0.0,
            alpha: 1.0,
            fill: Some(Fill {
                paint: Paint::Flat(color),
                alpha: 1.0,
            }),
        },
    }
}
