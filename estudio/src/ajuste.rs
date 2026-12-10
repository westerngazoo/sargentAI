//! SPEC-0069 §2.6 — the served body lengths to `motoreel-humano`'s fit, in
//! three stages (R-0069 AC10). Lengths come from the server, never from a
//! table here; a length the figure refuses is a typed refusal (AC12).

use motoreel::MeshError;
use motoreel_humano::{Ajuste, Base, ErrorMedidas, ErrorPose, Medidas, TramosBrazo};

use crate::respuesta::Rango;

/// Why a served answer cannot be drawn as a figure (R-0069 AC12): never bent,
/// never the standard body in its place.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum ErrorFigura {
    /// A `body_lengths` key or a frame's point is missing.
    #[error("falta `{clave}`")]
    Falta {
        /// The key or point.
        clave: String,
    },
    /// The figure refuses a length: fitAI's key when one maps to it.
    #[error("la figura no acepta `{campo}`")]
    Medida {
        /// The length.
        campo: String,
    },
    /// The figure refuses the pose.
    #[error("la figura no acepta la pose: {0}")]
    Pose(ErrorPose),
    /// A part of the figure cannot be moved to the pose.
    #[error("la figura no se puede mover a la pose: {0}")]
    Malla(MeshError),
}

/// The fit for the body `r` ran on (§2.6's table): `Base`, then the trunk's
/// forward offset `dz` at that scale, then `tronco = sqrt(trunk² − dz²)`, so
/// the drawn hip-to-shoulder distance is `trunk`.
///
/// # Errors
///
/// [`ErrorFigura::Falta`] for a missing length; [`ErrorFigura::Medida`] for
/// one that is not finite and positive (by its own key, before any sum can
/// hide its sign), or one the figure refuses. A refused `antebrazo` is named
/// `forearm`, though `wrist_to_grip` is part of it.
pub fn ajuste(r: &Rango) -> Result<Ajuste, ErrorFigura> {
    let largo = |clave: &str| largo(r, clave);
    let (muslo, espinilla, trunk) = (largo("thigh")?, largo("shank")?, largo("trunk")?);
    let tobillo = largo("ankle_height")?;
    let brazo = largo("upper_arm")?;
    let antebrazo = largo("forearm")? + largo("wrist_to_grip")?;
    let base = Base::new(tobillo + espinilla + muslo + trunk, brazo + antebrazo).map_err(medida)?;
    let tramos = TramosBrazo::new(&base, brazo, antebrazo).map_err(medida)?;
    let reposo = Ajuste::new(base, Some(tramos), None);
    let junta = |seg: &str| {
        reposo
            .junta(seg)
            .unwrap_or_else(|| unreachable!("`Cuerpo::parse` requires `{seg}`"))
    };
    let dz = junta("upper_arm_l")[2] - junta("thigh_l")[2];
    if trunk <= dz.abs() {
        return Err(ErrorFigura::Medida {
            campo: "trunk".to_owned(),
        });
    }
    let tronco = (trunk * trunk - dz * dz).sqrt();
    let medidas = Medidas::new(muslo, espinilla, tronco, tobillo).map_err(medida)?;
    Ok(Ajuste::new(base, Some(tramos), Some(medidas)))
}

/// The served body length `clave`, m.
///
/// # Errors
///
/// [`ErrorFigura::Falta`] when it is not served; [`ErrorFigura::Medida`] when
/// it is not finite and positive.
pub(crate) fn largo(r: &Rango, clave: &str) -> Result<f64, ErrorFigura> {
    let valor = r
        .body_lengths
        .iter()
        .find(|m| m.key == clave)
        .map(|m| m.value)
        .ok_or_else(|| ErrorFigura::Falta {
            clave: clave.to_owned(),
        })?;
    if valor.is_finite() && valor > 0.0 {
        Ok(valor)
    } else {
        Err(ErrorFigura::Medida {
            campo: clave.to_owned(),
        })
    }
}

/// The refused length, by fitAI's key where one maps to it.
fn medida(e: ErrorMedidas) -> ErrorFigura {
    let (ErrorMedidas::NoFinito { campo, .. }
    | ErrorMedidas::NoPositivo { campo, .. }
    | ErrorMedidas::FueraDeRango { campo, .. }) = e;
    let campo = match campo {
        "muslo" => "thigh",
        "espinilla" => "shank",
        "tronco" => "trunk",
        "tobillo" => "ankle_height",
        "brazo" => "upper_arm",
        "antebrazo" => "forearm",
        otro => otro,
    };
    ErrorFigura::Medida {
        campo: campo.to_owned(),
    }
}
