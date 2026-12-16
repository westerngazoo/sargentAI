//! SPEC-0069 §2.7 — which muscle group takes which joint's moment (R-0069
//! AC13–AC15): at most one coloured group per resisting group, and the
//! groups that stay uncoloured with why. The colour is the moment at its
//! joint over the exercise's scale, never activation.

use motoreel_humano::{Capas, Fondo, Grupo};

use crate::escala::{escala, fraccion, nivel};
use crate::estado::Capa;
use crate::respuesta::{Articulacion, GrupoResistente, Momento};

/// Why a group the joint loads stays uncoloured. The card's text is
/// `textos::tarjeta`'s, tested to colour exactly the groups this table does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motivo {
    /// It crosses two joints: no single joint's moment is its colour.
    CruzaDosArticulaciones,
    /// Its row waits for `fisico`'s review (S-OQ-3).
    PendienteFisico,
}

/// One resisting group's row: the group its moment colours, and the groups
/// shown uncoloured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fila {
    /// The one group lit by this joint's moment, if any.
    pub color: Option<Grupo>,
    /// The groups the joint loads that stay uncoloured, with why.
    pub sin_color: &'static [(Grupo, Motivo)],
}

/// §2.7's table, v1. Exhaustive: a new resisting group does not compile
/// without its row.
#[must_use]
pub fn fila(g: GrupoResistente) -> Fila {
    use Motivo::{CruzaDosArticulaciones, PendienteFisico};
    let (color, sin_color): (Option<Grupo>, &'static [(Grupo, Motivo)]) = match g {
        GrupoResistente::HipExtensors => (
            Some(Grupo::Gluteo),
            &[(Grupo::Isquiotibiales, CruzaDosArticulaciones)],
        ),
        GrupoResistente::KneeExtensors => (Some(Grupo::Cuadriceps), &[]),
        GrupoResistente::PlantarFlexors => (None, &[(Grupo::Pantorrilla, PendienteFisico)]),
        GrupoResistente::ElbowFlexors => (None, &[(Grupo::Biceps, PendienteFisico)]),
        GrupoResistente::ElbowExtensors => (None, &[(Grupo::Triceps, PendienteFisico)]),
        GrupoResistente::ShoulderFlexors => (None, &[(Grupo::Deltoides, PendienteFisico)]),
        GrupoResistente::ShoulderExtensors => (None, &[(Grupo::Dorsal, PendienteFisico)]),
        GrupoResistente::HipFlexors
        | GrupoResistente::KneeFlexors
        | GrupoResistente::Dorsiflexors
        | GrupoResistente::SpinalErectors
        | GrupoResistente::Abdominals => (None, &[]),
    };
    Fila { color, sin_color }
}

/// The opacity of the groups without data (motoreel-humano's
/// `Fondo::SinDato`; fbf's `SIN_DATO`, the owner's choice on the prototype).
pub const SIN_DATO: f64 = 0.5;

/// The group that extends `joint`, the one its moment may colour.
pub(crate) fn extensores(joint: Articulacion) -> GrupoResistente {
    match joint {
        Articulacion::Hip => GrupoResistente::HipExtensors,
        Articulacion::Knee => GrupoResistente::KneeExtensors,
        Articulacion::Ankle => GrupoResistente::PlantarFlexors,
        Articulacion::Lumbar => GrupoResistente::SpinalErectors,
        Articulacion::Elbow => GrupoResistente::ElbowExtensors,
        Articulacion::Shoulder => GrupoResistente::ShoulderExtensors,
    }
}

/// The `Musculo` layer for one served frame's moments (SPEC-0069 §2.7):
/// each joint whose extensors are coloured lights that group at its step
/// over `escala` (`escala::fraccion` of its step), or at step 0 when the opposite group
/// holds the joint (it is computed: its extensors are asked nothing); every
/// other group without data. The served moments are both legs together
/// (fbf's rule).
///
/// Precondition: one moment per joint, as SPEC-0066 serves them; two for one
/// joint would light its group twice (`Capas::con` keeps no set).
#[must_use]
pub fn capas(momentos: &[Momento], escala: f64) -> Capas {
    let base = Capas {
        fondo: Fondo::SinDato(SIN_DATO),
        ..Capas::MUSCULO
    };
    momentos.iter().fold(base, |c, m| {
        let extensor = extensores(m.joint);
        match fila(extensor).color {
            Some(grupo) if m.resisting == extensor => {
                c.con(grupo, fraccion(nivel(m.moment, escala).paso))
            }
            Some(grupo) => c.con(grupo, 0.0),
            None => c,
        }
    })
}

/// The layers a frame of `ejercicio` with `momentos` draws in `capa`; `None`
/// for the muscle layer of an exercise without a scale (no colour on a
/// guessed scale).
#[must_use]
pub fn capas_de(capa: Capa, ejercicio: &str, momentos: &[Momento]) -> Option<Capas> {
    Some(match capa {
        Capa::Piel => Capas::PIEL,
        Capa::RayosX => Capas::RAYOS,
        Capa::Musculo => capas(momentos, escala(ejercicio)?),
    })
}
