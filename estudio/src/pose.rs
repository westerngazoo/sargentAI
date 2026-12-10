//! SPEC-0069 §2.6 — a served frame to a posed figure (R-0069 AC11): the
//! served points unchanged (the horizontal translation is zero, the squat's
//! x = 0 being the mid-foot), so the drawn joints are the computed ones.

use motoreel_humano::{Ajuste, Brazos, PoseSagital, Sagital};

use crate::ajuste::{largo, ErrorFigura};
use crate::respuesta::Rango;

/// How far outside each shoulder the hands hold the bar, m (fbf's squat,
/// `prensa_sentadilla_3d_dibujo.rs`).
const ABRE_M: f64 = 0.3;

/// Frame `i` of `rango`, fitted by `ajuste`: hip, knee and ankle on the served
/// points, the trunk from the served hip to the served shoulder, the head
/// along the trunk, the foot flat, both hands on the served bar (or, with no
/// bar served, the arms straight forward).
///
/// # Errors
///
/// [`ErrorFigura::Falta`] for a frame `i` not served or a point it lacks;
/// [`ErrorFigura::Pose`] for a pose the figure refuses.
pub fn posada(
    rango: &Rango,
    ajuste: &Ajuste,
    i: usize,
    pelvis_encima: bool,
) -> Result<Sagital, ErrorFigura> {
    let cuadro = rango.frames.get(i).ok_or_else(|| ErrorFigura::Falta {
        clave: "frame".to_owned(),
    })?;
    let punto = |nombre: &str| {
        cuadro
            .points
            .iter()
            .find(|p| p.name == nombre)
            .map(|p| (p.at.x, p.at.y))
            .ok_or_else(|| ErrorFigura::Falta {
                clave: nombre.to_owned(),
            })
    };
    let (cadera, hombro) = (punto("hip")?, punto("shoulder")?);
    let torso = (hombro.0 - cadera.0).atan2(hombro.1 - cadera.1);
    let q = PoseSagital {
        cadera,
        rodilla: punto("knee")?,
        tobillo: punto("ankle")?,
        torso,
        cabeza: torso,
        pie: 0.0,
        // No bar is served without a load: the arms then reach forward.
        brazos: punto("bar").map_or(Brazos::Rectos { hacia: (1.0, 0.0) }, |en| Brazos::Agarre {
            en,
            abre: ABRE_M,
        }),
    };
    let figura = Sagital::new(&q, *ajuste).map_err(ErrorFigura::Pose)?;
    Ok(if pelvis_encima {
        figura.con_pelvis_encima()
    } else {
        figura
    })
}

/// The body of `rango`, fitted by `ajuste`, standing upright (SPEC-0069
/// §2.10, 69-f3): the ankle on the first frame's, the knee and the hip
/// straight above it at the served `shank` and `thigh`, the trunk and the head
/// vertical, the arms forward: in the squat no served frame rises above it.
/// Its hip, the sagittal `(x, y)` of the hip joint, comes with it.
///
/// # Errors
///
/// [`ErrorFigura::Falta`] for a length or a first-frame ankle not served;
/// [`ErrorFigura::Medida`] for a length that is not finite and positive;
/// [`ErrorFigura::Pose`] for a pose the figure refuses.
pub(crate) fn erguida(
    rango: &Rango,
    ajuste: &Ajuste,
) -> Result<(Sagital, (f64, f64)), ErrorFigura> {
    let tobillo = rango
        .frames
        .first()
        .and_then(|f| f.points.iter().find(|p| p.name == "ankle"))
        .map(|p| (p.at.x, p.at.y))
        .ok_or_else(|| ErrorFigura::Falta {
            clave: "ankle".to_owned(),
        })?;
    let rodilla = (tobillo.0, tobillo.1 + largo(rango, "shank")?);
    let cadera = (tobillo.0, rodilla.1 + largo(rango, "thigh")?);
    let q = PoseSagital {
        cadera,
        rodilla,
        tobillo,
        torso: 0.0,
        cabeza: 0.0,
        pie: 0.0,
        brazos: Brazos::Rectos { hacia: (1.0, 0.0) },
    };
    Ok((
        Sagital::new(&q, *ajuste).map_err(ErrorFigura::Pose)?,
        cadera,
    ))
}
