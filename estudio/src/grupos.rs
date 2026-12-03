//! SPEC-0069 §2.7 — which muscle group takes which joint's moment (R-0069
//! AC13–AC15): at most one coloured group per resisting group, and the
//! groups that stay uncoloured with why. The colour is the moment at its
//! joint over the exercise's scale, never activation.

use motoreel_humano::{Capas, Fondo, Grupo};

use crate::escala::{escala, nivel};
use crate::estado::{Capa, Estado};
use crate::respuesta::{GrupoResistente, Momento};
use crate::tempo;

/// Why a group the joint loads stays uncoloured; its card says so (69-f2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motivo {
    /// It crosses two joints: no single joint's moment is its colour.
    CruzaDosArticulaciones,
    /// Its row waits for `fisico`'s review (S-OQ-3).
    PendienteFisico,
}

/// One resisting group's row: the group its moment colours, and the groups
/// shown uncoloured.
#[derive(Clone, Copy, Debug, PartialEq)]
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
        GrupoResistente::PlantarFlexors => (None, &[(Grupo::Pantorrilla, CruzaDosArticulaciones)]),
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

/// The `Musculo` layer for one served frame's moments: each coloured group
/// lit at its step over `escala` (step / 4), the others without data. The
/// served moments are both legs together (fbf's rule).
#[must_use]
pub fn capas(momentos: &[Momento], escala: f64) -> Capas {
    let base = Capas {
        fondo: Fondo::SinDato(SIN_DATO),
        ..Capas::MUSCULO
    };
    momentos
        .iter()
        .fold(base, |c, m| match fila(m.resisting).color {
            Some(grupo) => c.con(grupo, f64::from(nivel(m.moment, escala).paso) / 4.0),
            None => c,
        })
}

/// The layers the frame for `estado` at `t` draws; `None` when no frame is
/// drawn (no answer, a rejected one, or an exercise without a scale).
#[must_use]
pub fn capas_del_cuadro(estado: &Estado, t: f64) -> Option<Capas> {
    let respuesta = estado.lugar.vigente.as_deref()?;
    let indice = tempo::cuadro_en(estado, t)?;
    Some(match estado.capa {
        Capa::Piel => Capas::PIEL,
        Capa::RayosX => Capas::RAYOS,
        Capa::Musculo => capas(
            &respuesta.rango.frames.get(indice)?.moments,
            escala(&estado.lugar.ejercicio)?,
        ),
    })
}
