//! SPEC-0069 §2.2, §2.7, §2.9, §2.11b — every Spanish string the board and
//! the muscle card show, written once: the texts of rotorf-sico's
//! `fbf/docs/estudio/README.md`, with the owner's provenance label (R-0069
//! AC17). `todos` lists the fixed ones, so the scan for clinical words
//! (AC20) covers every one.

use motoreel_humano::Grupo;

use crate::estado::Capa;
use crate::letras::{con_unidad, miles};
use crate::respuesta::{Articulacion, Fuente, Posicion, Raiz, Supuesto};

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

/// The «Cómo se calcula» sheet's title (SPEC-0069 §2.11c).
pub const COMO_SE_CALCULA: &str = "CÓMO SE CALCULA";
/// The full provenance label that heads the sheet (R-0069 AC17).
pub const PROCEDENCIA_COMPLETA: &str = "Calculado con un modelo de cuerpos rígidos, no medido.";
/// The sheet's line for the leg joints (AC15).
pub const PIERNAS_JUNTAS: &str = "Cadera y rodilla: las dos piernas juntas.";
/// The drawing's own caveats (§2.9).
pub const DIBUJO: &str = "Dibujo: el modelo es 2D y se viste en 3D; los dos lados se dibujan iguales; los anchos no se ajustan al cuerpo.";

/// The measures' paragraph, before the list.
pub const MEDIDAS: &str = "Medidas: ";

/// The load's sentence for `kg` on the bar: whole as an integer, else to a
/// tenth («62.5»). The bar's control steps by 2.5 kg, so a tenth is exact.
#[must_use]
pub fn carga(kg: f64) -> String {
    let cantidad = if kg.fract() == 0.0 {
        format!("{kg:.0}")
    } else {
        format!("{kg:.1}")
    };
    format!("Carga: {} en la barra.", con_unidad(&cantidad, "kg"))
}

/// The standard dorsiflexion's sentence, before its value.
const DORSIFLEXION_ESTANDAR: &str = "El tobillo dobla lo del cuerpo estándar";

/// `s`'s sentence on the sheet (§2.9, §2.11c). Exhaustive: a new assumption
/// does not compile without one. `SinglePosture` has one sentence whatever
/// its posture. The standard dorsiflexion's carries `dorsiflexion_deg`, the
/// served value, when there is one. The squat's twelve are the owner's
/// (2026-12-16); the others, served by no drawn exercise yet, are drafts.
#[must_use]
pub fn supuesto(s: Supuesto, dorsiflexion_deg: Option<f64>) -> String {
    let fija = match s {
        Supuesto::SagittalPlane => "Modelo 2D, de lado: lo que pasa de frente no se calcula.",
        Supuesto::QuasiStatic => {
            "Cada postura, quieta: sin aceleraciones. Donde la barra acelera, el momento real puede ser mayor."
        }
        Supuesto::RigidSegments => "Segmentos rígidos: el tronco no se curva.",
        Supuesto::SinglePosture { .. } => "Cada número es de una postura, no de una repetición.",
        Supuesto::SolvedBaseline => {
            "Las posturas se calculan con las medidas del cuerpo; no se filmaron."
        }
        Supuesto::StraightBodyUpright => {
            "Arriba, el cuerpo recto se inclina desde el tobillo hasta tener el centro de masa sobre el medio pie."
        }
        Supuesto::JointsAdvanceTogether => {
            "De arriba al fondo, la pierna y el muslo giran juntos por convención; dónde pica cada momento depende de ella."
        }
        Supuesto::RigidTrunkLumbar => "El tronco es un solo segmento que gira en L5/S1.",
        Supuesto::TableDerivedMasses => {
            "Las masas de los segmentos son fracciones del peso corporal, de la tabla de Winter."
        }
        Supuesto::TableDerivedLengths => "Las longitudes que no se midieron salen de la misma tabla.",
        Supuesto::BodyFatIgnored => "La grasa corporal no entra en el modelo.",
        Supuesto::StandardDorsiflexion => {
            return match dorsiflexion_deg {
                Some(g) => format!("{DORSIFLEXION_ESTANDAR}: {g:.1}°."),
                None => format!("{DORSIFLEXION_ESTANDAR}."),
            };
        }
        Supuesto::KneesTrackFeet => "Las rodillas siguen la línea de los pies, vistas de frente.",
        Supuesto::FixedRoot { at: Raiz::Shoulder } => "El hombro se toma como un punto fijo.",
        Supuesto::BalanceNotModelled => "El equilibrio no se calcula.",
        Supuesto::OneArm => "Los momentos son de un solo brazo.",
        Supuesto::GripAtHandCom => "El agarre está en el centro de masa de la mano.",
        Supuesto::InterpolatedMotion => {
            "El ángulo de la articulación que se mueve avanza en línea recta entre sus extremos."
        }
        Supuesto::GenericCableStation => "Una polea genérica 1:1, sin fricción.",
    };
    fija.to_owned()
}

/// A served body measure's name on the sheet; `None` for a key the crate
/// does not name (the sheet shows it as served).
#[must_use]
pub fn medida(clave: &str) -> Option<&'static str> {
    Some(match clave {
        "thigh" => "muslo",
        "shank" => "pierna",
        "trunk" => "tronco",
        "dorsiflexion_deg" => "tobillo",
        "upper_arm" => "brazo",
        "forearm" => "antebrazo",
        _ => return None,
    })
}

/// Where a measure came from, as the sheet says it.
#[must_use]
pub fn fuente(f: Fuente) -> &'static str {
    match f {
        Fuente::Measured => "medido",
        Fuente::Table => "tabla",
        Fuente::Standard => "estándar",
    }
}

/// A group's card (SPEC-0069 §2.11b): `fisico`'s texts (rotorf-sico
/// `fbf/docs/estudio/README.md`), the calf's and the upper body's corrected
/// to what the squat serves (owner, 2026-12-16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tarjeta {
    /// A group a joint's moment colours (§2.7).
    Color {
        /// The joint whose moment it takes.
        articulacion: Articulacion,
        /// Where it is and what it does.
        donde: &'static str,
        /// The moment's name, both legs (AC15).
        momento: &'static str,
        /// What the colour is, in runs; `true` marks the key phrase.
        nota: &'static [(&'static str, bool)],
    },
    /// A group without colour, and why (AC14).
    SinColor(&'static str),
}

/// The uncoloured upper body's card: the squat serves no shoulder or elbow.
const SIN_TREN_SUPERIOR: &str = "Sin color: la sentadilla no calcula hombro ni codo.";

/// `g`'s card. Exhaustive: a group the figure gains does not compile
/// without one. The cuádriceps omits the rectus femoris line until `fisico`
/// confirms it (§2.7).
#[must_use]
pub fn tarjeta(g: Grupo) -> Tarjeta {
    match g {
        Grupo::Gluteo => Tarjeta::Color {
            articulacion: Articulacion::Hip,
            donde: "Atrás de la cadera. Extiende la cadera.",
            momento: "MOMENTO EN LAS DOS CADERAS",
            nota: &[
                ("Es lo que ", false),
                ("piden las caderas", true),
                (
                    ", no lo que trabaja el glúteo. También las extienden los isquiotibiales y el aductor mayor.",
                    false,
                ),
            ],
        },
        Grupo::Cuadriceps => Tarjeta::Color {
            articulacion: Articulacion::Knee,
            donde: "Extiende la rodilla.",
            momento: "MOMENTO EN LAS DOS RODILLAS",
            nota: &[
                ("Es lo que ", false),
                ("piden las rodillas", true),
                (", no lo que trabaja el cuádriceps.", false),
            ],
        },
        Grupo::Isquiotibiales => Tarjeta::SinColor(
            "Sin color: cruzan la cadera y la rodilla, y el modelo no reparte el momento entre músculos.",
        ),
        Grupo::Pantorrilla => Tarjeta::SinColor(
            "Sin color por ahora: el tobillo sí se calcula, pero el gemelo también cruza la rodilla.",
        ),
        Grupo::Abdomen => {
            Tarjeta::SinColor("Sin color: el modelo no reparte el momento lumbar entre músculos.")
        }
        Grupo::Deltoides
        | Grupo::Pectoral
        | Grupo::Dorsal
        | Grupo::Trapecio
        | Grupo::Biceps
        | Grupo::Triceps
        | Grupo::Antebrazo => Tarjeta::SinColor(SIN_TREN_SUPERIOR),
    }
}

/// `g`'s name, the card's title.
#[must_use]
pub fn nombre(g: Grupo) -> &'static str {
    match g {
        Grupo::Deltoides => "DELTOIDES",
        Grupo::Pectoral => "PECTORAL",
        Grupo::Dorsal => "DORSAL",
        Grupo::Trapecio => "TRAPECIO",
        Grupo::Biceps => "BÍCEPS",
        Grupo::Triceps => "TRÍCEPS",
        Grupo::Antebrazo => "ANTEBRAZO",
        Grupo::Abdomen => "ABDOMEN",
        Grupo::Gluteo => "GLÚTEO",
        Grupo::Cuadriceps => "CUÁDRICEPS",
        Grupo::Isquiotibiales => "ISQUIOTIBIALES",
        Grupo::Pantorrilla => "PANTORRILLA",
    }
}

/// The card number's qualifier: the served posture, then the provenance's
/// short form (§2.9); a frame that names no posture says only the latter.
#[must_use]
pub fn postura(at: Option<Posicion>) -> String {
    let donde = match at {
        Some(Posicion::Parallel) => "en el fondo",
        Some(Posicion::Upright) => "arriba",
        Some(Posicion::Partial) => "en esta postura",
        None => return CALCULADO.to_owned(),
    };
    format!("{donde} · {CALCULADO}")
}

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
        COMO_SE_CALCULA,
        PROCEDENCIA_COMPLETA,
        PIERNAS_JUNTAS,
        DIBUJO,
        MEDIDAS,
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
    for g in Grupo::TODOS {
        v.push(nombre(g).to_owned());
        match tarjeta(g) {
            Tarjeta::Color {
                donde,
                momento,
                nota,
                ..
            } => {
                v.push(donde.to_owned());
                v.push(momento.to_owned());
                v.push(nota.iter().map(|&(s, _)| s).collect());
            }
            Tarjeta::SinColor(s) => v.push(s.to_owned()),
        }
    }
    for at in [
        None,
        Some(Posicion::Parallel),
        Some(Posicion::Upright),
        Some(Posicion::Partial),
    ] {
        v.push(postura(at));
    }
    for s in SUPUESTOS {
        v.push(supuesto(s, None));
    }
    v.push(carga(100.0));
    for f in [Fuente::Measured, Fuente::Table, Fuente::Standard] {
        v.push(fuente(f).to_owned());
    }
    for clave in [
        "thigh",
        "shank",
        "trunk",
        "dorsiflexion_deg",
        "upper_arm",
        "forearm",
    ] {
        v.extend(medida(clave).map(str::to_owned));
    }
    v
}

/// One of each assumption, for [`todos`]: `SinglePosture`'s sentence is one
/// for every posture. [`listado`] keeps it whole.
const SUPUESTOS: [Supuesto; 19] = [
    Supuesto::SagittalPlane,
    Supuesto::QuasiStatic,
    Supuesto::RigidSegments,
    Supuesto::SinglePosture {
        at: Posicion::Parallel,
    },
    Supuesto::SolvedBaseline,
    Supuesto::RigidTrunkLumbar,
    Supuesto::TableDerivedMasses,
    Supuesto::TableDerivedLengths,
    Supuesto::KneesTrackFeet,
    Supuesto::BodyFatIgnored,
    Supuesto::StraightBodyUpright,
    Supuesto::JointsAdvanceTogether,
    Supuesto::StandardDorsiflexion,
    Supuesto::FixedRoot { at: Raiz::Shoulder },
    Supuesto::BalanceNotModelled,
    Supuesto::OneArm,
    Supuesto::GripAtHandCom,
    Supuesto::InterpolatedMotion,
    Supuesto::GenericCableStation,
];

/// Does not compile when an assumption is added: list the new one in
/// [`SUPUESTOS`] too, so [`todos`]' scans (AC20) see its sentence.
const fn listado(s: Supuesto) {
    match s {
        Supuesto::SagittalPlane
        | Supuesto::QuasiStatic
        | Supuesto::RigidSegments
        | Supuesto::SinglePosture { .. }
        | Supuesto::SolvedBaseline
        | Supuesto::RigidTrunkLumbar
        | Supuesto::TableDerivedMasses
        | Supuesto::TableDerivedLengths
        | Supuesto::KneesTrackFeet
        | Supuesto::BodyFatIgnored
        | Supuesto::StraightBodyUpright
        | Supuesto::JointsAdvanceTogether
        | Supuesto::StandardDorsiflexion
        | Supuesto::FixedRoot { .. }
        | Supuesto::BalanceNotModelled
        | Supuesto::OneArm
        | Supuesto::GripAtHandCom
        | Supuesto::InterpolatedMotion
        | Supuesto::GenericCableStation => {}
    }
}
const _: () = listado(Supuesto::SagittalPlane);
