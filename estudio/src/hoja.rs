//! SPEC-0069 §2.9, §2.11c, slice 69-f2b2 — «Cómo se calcula»: the sheet's
//! text, built from the drawn `Respuesta` (R-0069 AC17), which is also the
//! reel's caption; and the sheet drawn in the card's style from under the
//! app bar to the canvas's foot (`tarjeta::lamina`, `tarjeta::parrafo`).

use crate::estado::{Estado, Modo};
use crate::letras::con_unidad;
use crate::respuesta::{Articulacion, MedidaUsada, Respuesta, Valor};
use crate::tablero::Pieza;
use crate::tarjeta::{lamina, parrafo, CUERPO_PT};
use crate::textos;

/// The sheet's top, pt: under the app bar (`reparto::BARRA` ends at 131).
pub(crate) const HOJA_PT: f64 = 134.0;
/// The read text's line height, pt: 16 pt at 1.2, tighter than the card's
/// 1.3, so the squat's text fits without scrolling.
const INTERLINEA_PT: f64 = 19.2;
/// The gap between paragraphs, pt.
const ENTRE_PARRAFOS_PT: f64 = 4.0;

/// The sheet's paragraphs for `r`, top down:
/// 1. the full provenance label, then one sentence per served assumption,
///    the frames' then the range's, each once in order of first appearance;
/// 2. the measures the range ran on, each with its source;
/// 3. the load, and the leg joints' «las dos piernas juntas» when served;
/// 4. the drawing's caveats.
#[must_use]
pub fn parrafos(r: &Respuesta) -> Vec<String> {
    let dorsiflexion = r
        .rango
        .body
        .iter()
        .find(|m| m.key == "dorsiflexion_deg")
        .map(|m| m.value);
    let mut frases: Vec<String> = vec![textos::PROCEDENCIA_COMPLETA.to_owned()];
    let servidos = r
        .rango
        .frames
        .iter()
        .flat_map(|f| f.assumptions.iter())
        .chain(r.rango.assumptions.iter());
    for &s in servidos {
        let frase = textos::supuesto(s, dorsiflexion);
        if !frases.contains(&frase) {
            frases.push(frase);
        }
    }
    let medidas: Vec<String> = r.rango.body.iter().map(|m| medida(r, m)).collect();
    let mut carga = Vec::new();
    if let Some(Valor::Numero(kg)) = r.rango.settings.get("bar_kg") {
        carga.push(textos::carga(*kg));
    }
    let piernas = r
        .rango
        .frames
        .iter()
        .flat_map(|f| f.moments.iter())
        .any(|m| matches!(m.joint, Articulacion::Hip | Articulacion::Knee));
    if piernas {
        carga.push(textos::PIERNAS_JUNTAS.to_owned());
    }
    [
        frases.join(" "),
        if medidas.is_empty() {
            String::new()
        } else {
            format!("{}{}", textos::MEDIDAS, medidas.join(" · "))
        },
        carga.join(" "),
        textos::DIBUJO.to_owned(),
    ]
    .into_iter()
    .filter(|p| !p.is_empty())
    .collect()
}

/// The reel's caption: [`parrafos`], one per line.
#[must_use]
pub fn texto(r: &Respuesta) -> String {
    parrafos(r).join("\n")
}

/// The open sheet for `estado`: none when closed, in a reel, or before an
/// answer. Its title, then [`parrafos`], the label that opens the first in
/// `bone`.
#[must_use]
pub fn piezas(estado: &Estado) -> Vec<Pieza> {
    if !estado.hoja || estado.modo != Modo::App {
        return Vec::new();
    }
    let Some(r) = estado.lugar.vigente.as_deref() else {
        return Vec::new();
    };
    let mut ps = lamina(HOJA_PT, textos::COMO_SE_CALCULA);
    let mut y = HOJA_PT + CUERPO_PT;
    for p in &parrafos(r) {
        let runs: Vec<(&str, bool)> = match p.strip_prefix(textos::PROCEDENCIA_COMPLETA) {
            Some(resto) => vec![(textos::PROCEDENCIA_COMPLETA, true), (resto, false)],
            None => vec![(p.as_str(), false)],
        };
        let (piezas, fin) = parrafo(&runs, y, INTERLINEA_PT);
        ps.extend(piezas);
        y = fin + ENTRE_PARRAFOS_PT;
    }
    ps
}

/// One measure, «muslo 43 cm (tabla)», in the unit the description serves
/// for its key: metres in whole centimetres, degrees to a tenth, any other
/// unit as served; a key the crate does not name, by its key.
fn medida(r: &Respuesta, m: &MedidaUsada) -> String {
    let nombre = textos::medida(&m.key).unwrap_or(&m.key);
    let unidad = r
        .descripcion
        .body
        .iter()
        .find(|d| d.key == m.key)
        .map(|d| d.unit.as_str());
    let valor = match unidad {
        Some("m") => {
            // A served length is a few metres at most: its centimetres fit.
            #[allow(clippy::cast_possible_truncation)]
            let cm = (m.value * 100.0).round() as i64;
            con_unidad(&cm.to_string(), "cm")
        }
        Some("deg") => format!("{:.1}°", m.value),
        Some(otra) => con_unidad(&m.value.to_string(), otra),
        None => m.value.to_string(),
    };
    format!("{nombre} {valor} ({})", textos::fuente(m.source))
}
