//! SPEC-0069 §2.2, §2.7, §2.9 — every Spanish string the board shows,
//! written once: the texts of rotorf-sico's `fbf/docs/estudio/README.md`,
//! with the owner's provenance label (R-0069 AC17). `todos` lists the fixed
//! ones, so the scan for clinical words (AC20) covers every one.

use crate::estado::Capa;
use crate::letras::{con_unidad, miles};
use crate::respuesta::Articulacion;

/// The board's header while the figure carries colour (R-0069 AC13): the
/// colour is a joint's magnitude, not a muscle's.
pub const ENCABEZADO_COLOR: &str = "COLOR = MOMENTO EN LA ARTICULACIÓN";
/// The board's header in the layers without colour.
pub const ENCABEZADO: &str = "MOMENTO EN LA ARTICULACIÓN";
/// The help pill in the layers without colour (the mockup's).
pub const ARRASTRA: &str = "arrastra para girar";
/// The help pill in `Musculo` until the first touch: while there is colour
/// the screen says it is not activation, and the pill stays (R-0069 AC13).
pub const PASTILLA: &str = "toca un músculo · no es activación";
/// The help pill in `Musculo` after the first touch (the touch lands in
/// 69-g2).
pub const PASTILLA_COLOR: &str = "el color no es activación";
/// A bar past the scale (R-0069 AC16).
pub const FUERA_DE_ESCALA: &str = "fuera de escala";
/// The work card's title (R-0069 AC19).
pub const TRABAJO: &str = "TRABAJO EN LA SUBIDA";
/// The work card's note: what the work counts, and that it is computed.
pub const TRABAJO_NOTA: &str = "solo la barra · calculado";
/// Every number's provenance (R-0069 AC17); it heads the «Cómo se calcula»
/// sheet (69-f2b).
pub const PROCEDENCIA: &str = "calculado con un modelo de cuerpos rígidos";
/// The provenance's short form on a tight line (SPEC-0069 §2.9).
pub const CALCULADO: &str = "calculado";
/// What the compact line of the uncoloured moments opens with (§2.7).
pub const SIN_COLOR: &str = "sin color";

/// A board row's label: the leg joints say both legs (R-0069 AC15), and in
/// the muscle layer the group the joint colours. v1's board has rows for the
/// hip and the knee only; the other joints' labels are here because the
/// match is exhaustive, and the arm's row («EL BRAZO QUE TRABAJA», AC15)
/// replaces theirs when the arm exercises get a board (69-k).
#[must_use]
pub fn fila(art: Articulacion, capa: Capa) -> String {
    let (articulacion, grupo) = match art {
        Articulacion::Hip => ("2 CADERAS", Some("GLÚTEO")),
        Articulacion::Knee => ("2 RODILLAS", Some("CUÁDRICEPS")),
        Articulacion::Ankle => ("2 TOBILLOS", None),
        Articulacion::Lumbar => ("LUMBAR", None),
        Articulacion::Elbow => ("CODO", None),
        Articulacion::Shoulder => ("HOMBRO", None),
    };
    match (capa, grupo) {
        (Capa::Musculo, Some(g)) => format!("{articulacion} · {g}"),
        _ => articulacion.to_owned(),
    }
}

/// A joint's short name for the compact line.
#[must_use]
pub fn corto(art: Articulacion) -> &'static str {
    match art {
        Articulacion::Hip => "2 caderas",
        Articulacion::Knee => "2 rodillas",
        Articulacion::Ankle => "2 tobillos",
        Articulacion::Lumbar => "lumbar",
        Articulacion::Elbow => "codo",
        Articulacion::Shoulder => "hombro",
    }
}

/// The scale's legend, «0–850 N·m»: an en dash for the range, U+202F
/// before the unit and between digit groups (rotorf-sico `brand/notation.md`).
///
/// Precondition: `escala_nm` a whole number of N·m, finite and positive (the
/// constants of [`crate::escala::escala`]).
#[must_use]
pub fn escala(escala_nm: f64) -> String {
    // A scale is a positive multiple of 50 N·m, far below u64::MAX.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let tope = miles(escala_nm.round() as u64);
    con_unidad(&format!("0\u{2013}{tope}"), "N·m")
}

/// The board's legend, «0–850 N·m · calculado»: the scale and the
/// provenance's short form (SPEC-0069 §2.11a).
///
/// Precondition: as [`escala`].
#[must_use]
pub fn leyenda(escala_nm: f64) -> String {
    format!("{} · {CALCULADO}", escala(escala_nm))
}

/// Every fixed string the board can show, for the scans of R-0069 AC20.
#[must_use]
pub fn todos() -> Vec<String> {
    use Articulacion::{Ankle, Elbow, Hip, Knee, Lumbar, Shoulder};
    let mut v: Vec<String> = [
        ENCABEZADO_COLOR,
        ENCABEZADO,
        ARRASTRA,
        PASTILLA,
        PASTILLA_COLOR,
        FUERA_DE_ESCALA,
        TRABAJO,
        TRABAJO_NOTA,
        PROCEDENCIA,
        CALCULADO,
        SIN_COLOR,
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    for art in [Hip, Knee, Ankle, Lumbar, Elbow, Shoulder] {
        for capa in [Capa::Piel, Capa::Musculo, Capa::RayosX] {
            v.push(fila(art, capa));
        }
        v.push(corto(art).to_owned());
    }
    v
}
