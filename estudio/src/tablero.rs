//! SPEC-0069 §2.7, §2.9, §2.11a, slice 69-f2a — the board under the figure,
//! laid out as rotorf-sico's `fbf/docs/estudio/maqueta.html` within the
//! README's bands: the header by layer, the help pill on its background, the
//! hip and knee rows with their numbers and meters, the legend, and in the
//! app the work card and the compact line of the uncoloured moments. Data
//! first (`piezas`, canvas px, y down), then drawn (`dibujar`), so the layout
//! tests read the pieces and the drawing tests read the primitives.

use motoreel::path::{Seg, Subpath};
use motoreel::{Align, Fill, Paint, Prim2, Rgb, Style};

use crate::escala::{self, fraccion, nivel, PASOS};
use crate::estado::{Capa, Estado, Modo};
use crate::letras::{self, ancho, con_unidad, miles, Cara};
use crate::reparto::{
    self, tam_px, y_px, Franja, ESCALA, ETIQUETA_PT, FILA_CADERA, FILA_RODILLA, LECTURA_PT, LIENZO,
    SIN_COLOR, TABLERO_PT,
};
use crate::respuesta::{Articulacion, Momento};
use crate::{grupos, tempo, textos, tokens};

/// One piece of the board or the muscle card, in canvas px (y down).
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
    /// A row's meter: a track `ancho_px` wide and 11 pt tall, its top at
    /// `y_px`; a fill over `llena` of its width; a 2 × 17 pt marker in
    /// `bone` at the fill's end, from 3 pt above the track.
    Barra {
        /// The track's left edge, px.
        x_px: f64,
        /// The track's top, px.
        y_px: f64,
        /// The track's width, px.
        ancho_px: f64,
        /// How much of the track is filled, `0..=1`.
        llena: f64,
        /// In `Musculo`, the step whose colour the fill takes (AC13); `None`
        /// in the layers without colour, where the fill is `bone`.
        paso: Option<u8>,
        /// The moment is above the scale (AC16); the row's «fuera de escala»
        /// text marks it. Kept in the data for the host's hit-testing and the
        /// reel's compact card (69-h).
        fuera_de_escala: bool,
    },
    /// A rounded rectangle: the pill's background, the work card, the
    /// legend key's swatches.
    Fondo {
        /// Its left edge, px.
        x_px: f64,
        /// Its top, px.
        y_px: f64,
        /// Its width, px.
        ancho_px: f64,
        /// Its height, px.
        alto_px: f64,
        /// Its corners' radius, px (at most half its shorter side).
        radio_px: f64,
        /// Its fill, if any.
        relleno: Option<Rgb>,
        /// Its 1 pt border, if any.
        borde: Option<Rgb>,
    },
    /// A stroked segment: the card's close cross (69-f2b1).
    Trazo {
        /// Where it starts, px.
        desde_px: (f64, f64),
        /// Where it ends, px.
        hasta_px: (f64, f64),
        /// Its stroke's width, px (a negative one draws as 0).
        ancho_px: f64,
        /// Its colour, a solid palette token.
        color: Rgb,
    },
}

/// The board's rows: the leg joints, each in its band.
pub(crate) const FILAS: [(Articulacion, Franja); 2] = [
    (Articulacion::Hip, FILA_CADERA),
    (Articulacion::Knee, FILA_RODILLA),
];
/// The board's side margins, pt.
const MARGEN_PT: f64 = 34.0;
/// The header's baseline, pt: its line box is the mockup's 442–462 pt.
const ENCABEZADO_BASE_PT: f64 = 457.0;
/// Below a row's top: the number's and the label's baseline, pt.
const FILA_TEXTO_PT: f64 = 19.0;
/// Below a row's top: the meter's top, pt.
const FILA_VIA_PT: f64 = 25.0;
/// The row number's size, pt.
const CIFRA_PT: f64 = 23.0;
/// A meter's track height, pt.
const VIA_ALTO_PT: f64 = 11.0;
/// A meter's corner radius, pt.
const VIA_RADIO_PT: f64 = 2.0;
/// The marker's width and height, and how far above the track it starts, pt.
const MARCADOR_PT: (f64, f64, f64) = (2.0, 17.0, 3.0);
/// The gap between «fuera de escala» and its meter, pt.
const MARCA_HUECO_PT: f64 = 8.0;
/// The pill's top and height, pt.
const PASTILLA_PT: (f64, f64) = (96.0, 30.0);
/// The pill's side padding, pt.
const PASTILLA_RELLENO_PT: f64 = 14.0;
/// The pill's baseline, pt.
const PASTILLA_BASE_PT: f64 = 116.5;
/// The legend's baseline, pt: no glyph of it descends, so it ends above the
/// reel limit (1460 px).
const LEYENDA_BASE_PT: f64 = 566.0;
/// The legend key's top, width and height, and the gap after it, pt.
const CLAVE_PT: (f64, f64, f64, f64) = (556.0, 36.0, 10.0, 6.0);
/// The work card's top and height, pt.
const TARJETA_PT: (f64, f64) = (656.0, 58.0);
/// The work card's corner radius, pt.
const TARJETA_RADIO_PT: f64 = 14.0;
/// The work card's side padding, pt.
const TARJETA_RELLENO_PT: f64 = 14.0;
/// The work card's baselines: its title, its note, its number, pt.
const TARJETA_BASES_PT: (f64, f64, f64) = (679.0, 699.0, 695.0);
/// The work card's number size, pt.
const TARJETA_CIFRA_PT: f64 = 28.0;
/// The compact line's baseline, pt above its band's foot: room for its
/// descenders.
const SIN_COLOR_SOBRE_PIE_PT: f64 = 2.0;
/// A border's width, pt.
const BORDE_PT: f64 = 1.0;
/// A quarter circle's handle length as a fraction of its radius when drawn
/// with one cubic: 4(√2 − 1)/3, the standard approximation.
const KAPPA: f64 = 0.552_284_749_830_793_4;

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
    let mut ps = vec![encabezado(estado.capa)];
    ps.extend(pastilla(estado.capa, estado.tocado));
    for (art, franja) in FILAS {
        if let Some(m) = cuadro.moments.iter().find(|m| m.joint == art) {
            ps.extend(fila(m, estado.capa, franja, escala_nm));
        }
    }
    ps.extend(leyenda(estado.capa, escala_nm));
    if estado.modo == Modo::App {
        ps.extend(respuesta.rango.work_j.map(trabajo).into_iter().flatten());
        ps.extend(sin_color(&cuadro.moments));
    }
    ps
}

/// The pieces drawn, in order, in image units of `reparto::VISTA`: a text
/// through `letras::texto`, a meter as its track, fill and marker, a
/// background as one path. Total: it never panics, a hand-built piece of
/// any size included.
#[must_use]
pub fn dibujar(piezas: &[Pieza]) -> Vec<Prim2> {
    piezas.iter().flat_map(dibujar_una).collect()
}

/// One piece drawn.
fn dibujar_una(p: &Pieza) -> Vec<Prim2> {
    match *p {
        Pieza::Texto {
            ref texto,
            cara,
            pt,
            x_px,
            y_px,
            alinea,
            color,
        } => letras::texto(
            texto,
            cara,
            pt,
            reparto::unidades(x_px, y_px),
            alinea,
            color,
        ),
        Pieza::Barra {
            x_px,
            y_px,
            ancho_px,
            llena,
            paso,
            ..
        } => medidor((x_px, y_px, ancho_px), llena, paso),
        Pieza::Fondo {
            x_px,
            y_px,
            ancho_px,
            alto_px,
            radio_px,
            relleno,
            borde,
        } => vec![rectangulo(
            (x_px, y_px, ancho_px, alto_px),
            radio_px,
            relleno,
            borde,
        )],
        Pieza::Trazo {
            desde_px,
            hasta_px,
            ancho_px,
            color,
        } => vec![Prim2::Path {
            subpaths: vec![Subpath {
                start: reparto::unidades(desde_px.0, desde_px.1),
                segs: vec![Seg::Line(reparto::unidades(hasta_px.0, hasta_px.1))],
                closed: false,
            }],
            style: Style {
                stroke: color,
                width: ancho_px.max(0.0) / ESCALA,
                alpha: 1.0,
                fill: None,
            },
        }],
    }
}

/// The app's left margin, 34 pt: the board's and the card's left edge, px.
pub(crate) fn izquierda() -> f64 {
    tam_px(MARGEN_PT)
}

/// The app's right margin: the board's and the card's right edge, px.
pub(crate) fn derecha() -> f64 {
    LIENZO.0 - tam_px(MARGEN_PT)
}

/// A text piece, anchored at `x_px` canvas px, its baseline at `y_pt` phone
/// pt (the README's unit for heights).
pub(crate) fn linea(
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
        y_px: y_px(y_pt),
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
        izquierda(),
        ENCABEZADO_BASE_PT,
        Align::Left,
        tokens::HUESO_TEXTO,
    )
}

/// The help pill on its background: «arrastra para girar» without colour;
/// in `Musculo` it says the colour is not activation, and stays (AC13): with
/// «toca un músculo» until a card has opened (`tocado`, §2.11a).
fn pastilla(capa: Capa, tocado: bool) -> [Pieza; 2] {
    let s = match capa {
        Capa::Musculo if tocado => textos::PASTILLA_COLOR,
        Capa::Musculo => textos::PASTILLA,
        Capa::Piel | Capa::RayosX => textos::ARRASTRA,
    };
    let ancho_px = ancho(s, Cara::Saira, LECTURA_PT) * ESCALA + 2.0 * tam_px(PASTILLA_RELLENO_PT);
    let alto_px = tam_px(PASTILLA_PT.1);
    [
        Pieza::Fondo {
            x_px: (LIENZO.0 - ancho_px) / 2.0,
            y_px: y_px(PASTILLA_PT.0),
            ancho_px,
            alto_px,
            radio_px: alto_px / 2.0,
            relleno: Some(tokens::MARINO),
            borde: Some(tokens::DIAL),
        },
        linea(
            s.to_owned(),
            (Cara::Saira, LECTURA_PT),
            LIENZO.0 / 2.0,
            PASTILLA_BASE_PT,
            Align::Center,
            tokens::GRIS,
        ),
    ]
}

/// `nm`'s size, rounded, its digit groups split: the board never signs a
/// moment. `nm` is served, so finite (served JSON has no NaN).
pub(crate) fn magnitud(nm: f64) -> String {
    // A served moment or work is finite and far below u64::MAX.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    miles(nm.abs().round() as u64)
}

/// [`magnitud`] with its unit.
fn cifra(nm: f64, unidad: &str) -> String {
    con_unidad(&magnitud(nm), unidad)
}

/// A leg row in `franja`: its number, its label (both legs, AC15), its
/// meter, and «fuera de escala» before the meter above the scale (AC16). In
/// `Musculo` a joint the opposite group holds shows what the figure shows,
/// its extensor at step 0 (§2.7, §2.11a); its number stays real.
fn fila(m: &Momento, capa: Capa, franja: Franja, escala_nm: f64) -> Vec<Pieza> {
    let n = nivel(m.moment, escala_nm);
    let medida = (m.moment.abs() / escala_nm).min(1.0);
    let (llena, paso) = match capa {
        Capa::Musculo if m.resisting != grupos::extensores(m.joint) => (0.0, Some(0)),
        Capa::Musculo => (medida, Some(n.paso)),
        Capa::Piel | Capa::RayosX => (medida, None),
    };
    let base = franja.desde_pt + FILA_TEXTO_PT;
    let via = franja.desde_pt + FILA_VIA_PT;
    let mut ps = vec![
        linea(
            cifra(m.moment, "N·m"),
            (Cara::Mono, CIFRA_PT),
            izquierda(),
            base,
            Align::Left,
            tokens::HUESO_TEXTO,
        ),
        linea(
            textos::fila(m.joint, capa),
            (Cara::Mono, ETIQUETA_PT),
            derecha(),
            base,
            Align::Right,
            tokens::GRIS,
        ),
    ];
    let mut x = izquierda();
    if n.fuera_de_escala {
        ps.push(linea(
            textos::FUERA_DE_ESCALA.to_owned(),
            (Cara::Saira, ETIQUETA_PT),
            x,
            via + VIA_ALTO_PT,
            Align::Left,
            tokens::AVISO,
        ));
        x += ancho(textos::FUERA_DE_ESCALA, Cara::Saira, ETIQUETA_PT) * ESCALA
            + tam_px(MARCA_HUECO_PT);
    }
    ps.push(Pieza::Barra {
        x_px: x,
        y_px: y_px(via),
        ancho_px: derecha() - x,
        llena,
        paso,
        fuera_de_escala: n.fuera_de_escala,
    });
    ps
}

/// The legend: in `Musculo` the five-step key, then the scale and the
/// provenance's short form (AC17, §2.9).
fn leyenda(capa: Capa, escala_nm: f64) -> Vec<Pieza> {
    let (arriba, ancho_pt, alto_pt, hueco_pt) = CLAVE_PT;
    let mut ps = Vec::new();
    let mut x = izquierda();
    if capa == Capa::Musculo {
        let paso_px = tam_px(ancho_pt) / f64::from(PASOS);
        ps.extend((0..PASOS).map(|i| Pieza::Fondo {
            x_px: x + f64::from(i) * paso_px,
            y_px: y_px(arriba),
            ancho_px: paso_px,
            alto_px: tam_px(alto_pt),
            radio_px: 0.0,
            relleno: Some(encendida(i)),
            borde: None,
        }));
        x += tam_px(ancho_pt + hueco_pt);
    }
    ps.push(linea(
        textos::leyenda(escala_nm),
        (Cara::Mono, ETIQUETA_PT),
        x,
        LEYENDA_BASE_PT,
        Align::Left,
        tokens::GRIS,
    ));
    ps
}

/// The app's work card: its border, its title and note, the served number
/// (AC19).
fn trabajo(work_j: f64) -> [Pieza; 4] {
    let (titulo, nota, numero) = TARJETA_BASES_PT;
    let dentro = tam_px(TARJETA_RELLENO_PT);
    [
        Pieza::Fondo {
            x_px: izquierda(),
            y_px: y_px(TARJETA_PT.0),
            ancho_px: derecha() - izquierda(),
            alto_px: tam_px(TARJETA_PT.1),
            radio_px: tam_px(TARJETA_RADIO_PT),
            relleno: None,
            borde: Some(tokens::DIAL),
        },
        linea(
            textos::TRABAJO.to_owned(),
            (Cara::Mono, ETIQUETA_PT),
            izquierda() + dentro,
            titulo,
            Align::Left,
            tokens::GRIS,
        ),
        linea(
            textos::TRABAJO_NOTA.to_owned(),
            (Cara::Saira, ETIQUETA_PT),
            izquierda() + dentro,
            nota,
            Align::Left,
            tokens::GRIS,
        ),
        linea(
            cifra(work_j, "J"),
            (Cara::Mono, TARJETA_CIFRA_PT),
            derecha() - dentro,
            numero,
            Align::Right,
            tokens::HUESO_TEXTO,
        ),
    ]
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
            izquierda(),
            SIN_COLOR.hasta_pt - SIN_COLOR_SOBRE_PIE_PT,
            Align::Left,
            tokens::GRIS,
        )
    })
}

/// Step `i`'s colour: from `monito-musculo` to `monito-naranja`, as the
/// figure's lit group goes from its muscle to its load colour.
fn encendida(i: u8) -> Rgb {
    tokens::mezcla(tokens::MUSCULO[1], tokens::CARGA[1], fraccion(i))
}

/// A meter `(x, y, ancho)` px: its track, its fill over `llena` in the
/// step's colour (or `bone`), and its marker at the fill's end.
fn medidor((x, y, ancho): (f64, f64, f64), llena: f64, paso: Option<u8>) -> Vec<Prim2> {
    let alto = tam_px(VIA_ALTO_PT);
    let radio = tam_px(VIA_RADIO_PT);
    let relleno_px = ancho * llena.clamp(0.0, 1.0);
    let color = paso.map_or(tokens::HUESO_TEXTO, encendida);
    let (m_ancho, m_alto, m_sobre) = (
        tam_px(MARCADOR_PT.0),
        tam_px(MARCADOR_PT.1),
        tam_px(MARCADOR_PT.2),
    );
    let mut prims = vec![rectangulo(
        (x, y, ancho, alto),
        radio,
        Some(tokens::VIA),
        None,
    )];
    if relleno_px > 0.0 {
        prims.push(rectangulo(
            (x, y, relleno_px, alto),
            radio,
            Some(color),
            None,
        ));
    }
    // min then max, not clamp: total even for a track narrower than the
    // marker (a hand-built piece), where it starts at the track's left.
    let m_x = (x + relleno_px - m_ancho / 2.0)
        .min(x + ancho - m_ancho)
        .max(x);
    prims.push(rectangulo(
        (m_x, y - m_sobre, m_ancho, m_alto),
        0.0,
        Some(tokens::HUESO_TEXTO),
        None,
    ));
    prims
}

/// A rectangle `(x, y, ancho, alto)` px, its corners rounded by `radio` px
/// (at most half its shorter side), filled in `relleno` and stroked 1 pt in
/// `borde`; with neither it draws nothing visible.
fn rectangulo(
    (x, y, ancho, alto): (f64, f64, f64, f64),
    radio: f64,
    relleno: Option<Rgb>,
    borde: Option<Rgb>,
) -> Prim2 {
    // min then max, not clamp: total for any piece, a negative size included.
    let r = radio.min(ancho.min(alto) / 2.0).max(0.0);
    let (x1, y1) = (x + ancho, y + alto);
    let p = |(px, py): (f64, f64)| reparto::unidades(px, py);
    // Clockwise from the top edge: each side's end, then the corner after it
    // (where it ends, and the rectangle's vertex it rounds).
    let lados = [
        ((x1 - r, y), (x1, y + r), (x1, y)),
        ((x1, y1 - r), (x1 - r, y1), (x1, y1)),
        ((x + r, y1), (x, y1 - r), (x, y1)),
        ((x, y + r), (x + r, y), (x, y)),
    ];
    let mut segs = Vec::new();
    for (fin_lado, fin_esquina, vertice) in lados {
        segs.push(Seg::Line(p(fin_lado)));
        if r > 0.0 {
            let asa = |a: (f64, f64)| {
                (
                    a.0 + (vertice.0 - a.0) * KAPPA,
                    a.1 + (vertice.1 - a.1) * KAPPA,
                )
            };
            segs.push(Seg::Cubic(
                p(asa(fin_lado)),
                p(asa(fin_esquina)),
                p(fin_esquina),
            ));
        }
    }
    Prim2::Path {
        subpaths: vec![Subpath {
            start: p((x + r, y)),
            segs,
            closed: true,
        }],
        style: Style {
            // Without a border the stroke has no width: its colour is moot.
            stroke: borde.unwrap_or(tokens::DIAL),
            width: borde.map_or(0.0, |_| tam_px(BORDE_PT) / ESCALA),
            alpha: 1.0,
            fill: relleno.map(|c| Fill {
                paint: Paint::Flat(c),
                alpha: 1.0,
            }),
        },
    }
}
