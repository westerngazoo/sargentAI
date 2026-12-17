//! SPEC-0069 §2.11b, slice 69-f2b1 — the open muscle card, as the mockup's
//! bottom sheet (rotorf-sico `fbf/docs/estudio/maqueta.html`, panel 4): the
//! sheet and its handle, the title and close button, then the card's text
//! flowing down, read text wrapped at the margins. The board's pieces
//! (`tablero::Pieza`), drawn by `tablero::dibujar` over the board.

use motoreel::Align;

use crate::escala;
use crate::estado::{Capa, Estado, Modo};
use crate::letras::{ancho, Cara};
use crate::reparto::{tam_px, y_px, BOTON_PT, ESCALA, LECTURA_PT, LIENZO_APP};
use crate::respuesta::{Fotograma, Supuesto};
use crate::tablero::{derecha, izquierda, linea, magnitud, Pieza};
use crate::textos::{self, Tarjeta};
use crate::{tempo, tokens};

/// The card's top, pt (the mockup's `.hoja`).
pub(crate) const HOJA_PT: f64 = 578.0;
/// A sheet's top corners, pt.
const RADIO_PT: f64 = 22.0;
/// The handle: its top below the sheet's, width and height, pt; it is
/// `monito-gris` at half opacity over the sheet.
const ASA_PT: (f64, f64, f64) = (10.0, 40.0, 4.0);
/// The header band below the sheet's top: the title and the close button, pt.
const CABECERA_PT: (f64, f64) = (22.0, 66.0);
/// The title's size and baseline below the sheet's top, pt: its capitals
/// centred in the header.
const TITULO_PT: (f64, f64) = (32.0, 55.0);
/// The cross's half-size and stroke, pt (the mockup's 20 pt icon, a 12/24
/// cross); the button is `reparto::BOTON_PT` round. Its ends are square, not
/// the mockup's round caps (1 pt per end).
const CRUZ_PT: (f64, f64) = (5.0, 2.0);
/// Where the text starts below the sheet's top, under the header, pt.
pub(crate) const CUERPO_PT: f64 = 68.0;
/// Read text's line height and baseline within the line, pt (16 pt at 1.3).
const LINEA_PT: (f64, f64) = (20.8, 16.0);
/// The joint's line: its gap above, height and baseline, pt (Mono 16).
const MOMENTO_PT: (f64, f64, f64) = (2.0, 21.0, 16.5);
/// The number's line: its gap above, height and baseline, pt; the gap after.
const DATO_PT: (f64, f64, f64, f64) = (4.0, 40.0, 34.0, 6.0);
/// The number's and the unit's sizes, and the gap after each, pt: the
/// mockup's 8 pt, less after the unit the 4 pt its −0.06 em letter spacing
/// takes back (3 × 0.06 × 22 pt ≈ 4; `letras` sets no letter spacing), so
/// the qualifier starts where the mockup's does.
const CIFRA_PT: (f64, f64, [f64; 2]) = (40.0, 22.0, [8.0, 4.0]);

/// The open card for `estado` at `t`, top down. None when the card is
/// closed, outside `Musculo` or in a reel, without a drawn frame or a scale
/// (no board), or for a coloured group whose joint the frame does not serve.
#[must_use]
pub fn piezas(estado: &Estado, t: f64) -> Vec<Pieza> {
    let Some(grupo) = estado.tarjeta else {
        return Vec::new();
    };
    if estado.capa != Capa::Musculo || estado.modo != Modo::App {
        return Vec::new();
    }
    let Some(respuesta) = estado.lugar.vigente.as_deref() else {
        return Vec::new();
    };
    let Some(cuadro) = tempo::cuadro_en(estado, t).and_then(|i| respuesta.rango.frames.get(i))
    else {
        return Vec::new();
    };
    if escala::escala(&estado.lugar.ejercicio).is_none() {
        return Vec::new();
    }
    let cuerpo = match textos::tarjeta(grupo) {
        Tarjeta::Color {
            articulacion,
            donde,
            momento,
            nota,
        } => {
            let Some(m) = cuadro.moments.iter().find(|m| m.joint == articulacion) else {
                return Vec::new();
            };
            coloreada(donde, momento, &magnitud(m.moment), cuadro, nota)
        }
        Tarjeta::SinColor(por_que) => {
            parrafo(&[(por_que, false)], HOJA_PT + CUERPO_PT, LINEA_PT.0).0
        }
    };
    let mut ps = lamina(HOJA_PT, textos::nombre(grupo));
    ps.extend(cuerpo);
    ps
}

/// The close button's top-left corner, px, on a sheet whose top is
/// `arriba_pt`; it is `reparto::BOTON_PT` square (round), at the right
/// margin in the header band.
pub(crate) fn boton_cerrar(arriba_pt: f64) -> (f64, f64) {
    (
        derecha() - tam_px(BOTON_PT),
        y_px(arriba_pt + CABECERA_PT.0),
    )
}

/// A sheet from `arriba_pt` to the canvas's foot, in the mockup's style: its
/// background, handle, close button with the cross, and `titulo`. The card's
/// and «Cómo se calcula»'s (`hoja`); their text starts at
/// `arriba_pt + CUERPO_PT`.
pub(crate) fn lamina(arriba_pt: f64, titulo: &str) -> Vec<Pieza> {
    let radio = tam_px(RADIO_PT);
    let arriba = y_px(arriba_pt);
    let (asa_y, asa_w, asa_h) = ASA_PT;
    let lado = tam_px(BOTON_PT);
    let (bx, by) = boton_cerrar(arriba_pt);
    let (cx, cy) = (bx + lado / 2.0, by + lado / 2.0);
    let (media, trazo) = (tam_px(CRUZ_PT.0), tam_px(CRUZ_PT.1));
    let cruz = |dx: f64| Pieza::Trazo {
        desde_px: (cx - dx, cy - media),
        hasta_px: (cx + dx, cy + media),
        ancho_px: trazo,
        color: tokens::HUESO_TEXTO,
    };
    vec![
        // Past the canvas's foot by its radius: only the top corners show.
        Pieza::Fondo {
            x_px: 0.0,
            y_px: arriba,
            ancho_px: LIENZO_APP.0,
            alto_px: LIENZO_APP.1 - arriba + radio,
            radio_px: radio,
            relleno: Some(tokens::DIAL),
            borde: None,
        },
        Pieza::Fondo {
            x_px: (LIENZO_APP.0 - tam_px(asa_w)) / 2.0,
            y_px: y_px(arriba_pt + asa_y),
            ancho_px: tam_px(asa_w),
            alto_px: tam_px(asa_h),
            radio_px: tam_px(asa_h) / 2.0,
            relleno: Some(tokens::mezcla(tokens::DIAL, tokens::GRIS, 0.5)),
            borde: None,
        },
        Pieza::Fondo {
            x_px: bx,
            y_px: by,
            ancho_px: lado,
            alto_px: lado,
            radio_px: lado / 2.0,
            relleno: Some(tokens::MARINO),
            borde: None,
        },
        cruz(media),
        cruz(-media),
        linea(
            titulo.to_owned(),
            (Cara::SairaCondensada, TITULO_PT.0),
            izquierda(),
            arriba_pt + TITULO_PT.1,
            Align::Left,
            tokens::HUESO_TEXTO,
        ),
    ]
}

/// A coloured card's text: where, the joint, the number with its unit and
/// qualifier, the note.
fn coloreada(
    donde: &str,
    momento: &str,
    numero: &str,
    cuadro: &Fotograma,
    nota: &[(&str, bool)],
) -> Vec<Pieza> {
    let (mut ps, mut y) = parrafo(&[(donde, false)], HOJA_PT + CUERPO_PT, LINEA_PT.0);
    let (hueco, alto, base) = MOMENTO_PT;
    y += hueco;
    ps.push(linea(
        momento.to_owned(),
        (Cara::Mono, LECTURA_PT),
        izquierda(),
        y + base,
        Align::Left,
        tokens::HUESO_TEXTO,
    ));
    y += alto;
    let (hueco, alto, base, despues) = DATO_PT;
    y += hueco;
    let (cifra_pt, unidad_pt, entre) = CIFRA_PT;
    let unidad = "N·m";
    let postura = textos::postura(cuadro.assumptions.iter().find_map(|s| match s {
        Supuesto::SinglePosture { at } => Some(*at),
        _ => None,
    }));
    let mut x = izquierda();
    for ((texto, pt), despues) in [(numero, cifra_pt), (unidad, unidad_pt)]
        .into_iter()
        .zip(entre)
    {
        ps.push(linea(
            texto.to_owned(),
            (Cara::Mono, pt),
            x,
            y + base,
            Align::Left,
            tokens::HUESO_TEXTO,
        ));
        x += ancho(texto, Cara::Mono, pt) * ESCALA + tam_px(despues);
    }
    // The qualifier follows the unit when it fits; after a four-digit
    // number («en esta postura» after «1 000», a heavy body's own
    // measurements) it takes the next line.
    let (q_x, q_y) = if x + ancho(&postura, Cara::Saira, LECTURA_PT) * ESCALA <= derecha() {
        (x, y + base)
    } else {
        y += LINEA_PT.0;
        (izquierda(), y + base)
    };
    ps.push(linea(
        postura,
        (Cara::Saira, LECTURA_PT),
        q_x,
        q_y,
        Align::Left,
        tokens::GRIS,
    ));
    y += alto + despues;
    ps.extend(parrafo(nota, y, LINEA_PT.0).0);
    ps
}

/// `runs` as read text from `arriba` pt, `interlinea` pt apart (the card's
/// [`LINEA_PT`]): Saira 16 pt, wrapped greedily on
/// spaces at the margins (U+202F never breaks, so a number keeps its unit),
/// `monito-gris` with the runs marked `true` in `bone`. The pieces, one per
/// colour run per line, and where the text ends, pt. A word wider than the
/// line takes a line of its own.
pub(crate) fn parrafo(runs: &[(&str, bool)], arriba: f64, interlinea: f64) -> (Vec<Pieza>, f64) {
    let medida = |s: &str| ancho(s, Cara::Saira, LECTURA_PT) * ESCALA;
    let maximo = derecha() - izquierda();
    let mut lineas: Vec<Vec<(String, bool)>> = Vec::new();
    for palabra in palabras(runs) {
        let cabe = lineas.last().is_some_and(|l| {
            let largo: String = l.iter().map(|(s, _)| s.as_str()).collect();
            let suya: String = palabra.iter().map(|(s, _)| s.as_str()).collect();
            medida(&format!("{largo} {suya}")) <= maximo
        });
        match lineas.last_mut() {
            Some(l) if cabe => {
                // The space takes the colour of the text before it.
                if let Some(ultimo) = l.last_mut() {
                    ultimo.0.push(' ');
                }
                for (s, marca) in palabra {
                    match l.last_mut() {
                        Some(ultimo) if ultimo.1 == marca => ultimo.0.push_str(&s),
                        _ => l.push((s, marca)),
                    }
                }
            }
            _ => lineas.push(palabra),
        }
    }
    // The baseline sits as in the card's line, the leading split evenly.
    let (alto, base) = (interlinea, LINEA_PT.1 - (LINEA_PT.0 - interlinea) / 2.0);
    let mut ps = Vec::new();
    for (i, l) in lineas.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // a sheet has tens of lines
        let y = arriba + i as f64 * alto + base;
        let mut x = izquierda();
        for (s, marca) in l {
            let color = if *marca {
                tokens::HUESO_TEXTO
            } else {
                tokens::GRIS
            };
            ps.push(linea(
                s.clone(),
                (Cara::Saira, LECTURA_PT),
                x,
                y,
                Align::Left,
                color,
            ));
            x += medida(s);
        }
    }
    #[allow(clippy::cast_precision_loss)] // as above
    let fin = arriba + lineas.len() as f64 * alto;
    (ps, fin)
}

/// `runs` split into words on spaces, each word its runs' pieces, merged
/// where a run boundary falls inside it («caderas» in `bone` and «,» in
/// grey make one word).
fn palabras(runs: &[(&str, bool)]) -> Vec<Vec<(String, bool)>> {
    let mut palabras = Vec::new();
    let mut actual: Vec<(String, bool)> = Vec::new();
    for &(texto, marca) in runs {
        for (i, parte) in texto.split(' ').enumerate() {
            if i > 0 && !actual.is_empty() {
                palabras.push(std::mem::take(&mut actual));
            }
            if !parte.is_empty() {
                actual.push((parte.to_owned(), marca));
            }
        }
    }
    if !actual.is_empty() {
        palabras.push(actual);
    }
    palabras
}
