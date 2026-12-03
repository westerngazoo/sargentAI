//! SPEC-0069 §2.3 — `Respuesta`: a served description and range, parsed from
//! the exercise library's JSON (SPEC-0066 §2.3–§2.4, with §2.12's two
//! fields).
//!
//! The types mirror `fitai-core`'s and keep only what the Estudio uses; their
//! fields keep the JSON's names, so each reads against SPEC-0066 one to one.
//! An unknown field is ignored; an unknown joint, group, assumption, end or
//! reason is an error, never skipped: a new variant in the library must be
//! given its text and colour rule here before it is shown.

use std::collections::BTreeMap;

use serde::Deserialize;

/// An exercise's served description and range: the engine's answer the
/// Estudio draws (R-0069 AC26).
///
/// `#[non_exhaustive]`: no literal outside this crate, so [`Self::de_json`]
/// stays the only constructor and R-0069 AC26's equality holds by
/// construction (SPEC-0069 §2.3):
///
/// ```compile_fail
/// # fn rotorf(d: estudio::Descripcion, r: estudio::Rango) {
/// let _ = estudio::Respuesta { descripcion: d, rango: r };
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Respuesta {
    /// `GET /exercise-models/:id`.
    pub descripcion: Descripcion,
    /// `POST /exercise-models/:id/range`.
    pub rango: Rango,
}

impl Respuesta {
    /// Parses the two endpoints' bodies. The only constructor: the app passes
    /// the bodies it received; rotorf-sico serializes `fitai-core`'s output
    /// with the same `Serialize` the API answers with (SPEC-0069 §2.3).
    ///
    /// # Errors
    ///
    /// [`ErrorRespuesta`] naming the document that cannot be read and,
    /// through serde's message, the missing field or unknown variant.
    pub fn de_json(descripcion: &str, rango: &str) -> Result<Self, ErrorRespuesta> {
        Ok(Self {
            descripcion: serde_json::from_str(descripcion).map_err(ErrorRespuesta::Descripcion)?,
            rango: serde_json::from_str(rango).map_err(ErrorRespuesta::Rango)?,
        })
    }
}

/// Why a served answer cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum ErrorRespuesta {
    /// The description is not JSON, or not one the Estudio knows.
    #[error("la descripción no se puede leer: {0}")]
    Descripcion(serde_json::Error),
    /// The range is not JSON, or not one the Estudio knows.
    #[error("el rango no se puede leer: {0}")]
    Rango(serde_json::Error),
}

/// What an exercise says about itself (SPEC-0066 `Description`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Descripcion {
    /// The stable id, e.g. `back_squat`.
    pub id: String,
    /// The Spanish name shown on screen.
    pub name_es: String,
    /// The joints the range reports.
    pub joints: Vec<Articulacion>,
    /// The body measures a request may carry.
    pub body: Vec<Medida>,
    /// The controls.
    pub parameters: Vec<Parametro>,
}

/// One body measure a request may carry (SPEC-0066 `BodyMeasure`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Medida {
    /// The request's `body` key.
    pub key: String,
    /// The unit shown.
    pub unit: String,
    /// The least accepted value.
    pub min: f64,
    /// The greatest accepted value.
    pub max: f64,
    /// The control's step.
    pub step: f64,
    /// The standard body's value, when height-independent.
    pub standard: Option<f64>,
}

/// One control (SPEC-0066 `Parameter`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Parametro {
    /// The request's `values` key.
    pub key: String,
    /// Where the control sits.
    pub group: GrupoControl,
    /// A number or an option.
    pub kind: Tipo,
}

/// The group a control sits in (SPEC-0066 `Group`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrupoControl {
    /// How the body moves.
    Motion,
    /// The machine's settings.
    Machine,
    /// The load.
    Load,
}

/// A control's kind (SPEC-0066 `ParameterKind`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Tipo {
    /// A number within bounds.
    Number {
        /// The unit shown.
        unit: String,
        /// The least accepted value.
        min: f64,
        /// The greatest accepted value.
        max: f64,
        /// The control's step.
        step: f64,
        /// The value used when none is given.
        default: Option<f64>,
    },
    /// One of named options.
    Choice {
        /// The options.
        options: Vec<String>,
        /// The option used when none is given.
        default: Option<String>,
    },
}

/// One exercise's range of postures (SPEC-0066 `ExerciseRange`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Rango {
    /// Whether it reached its end, stopped part-way, or could not start.
    pub end: Fin,
    /// The served frames, in order; empty when rejected.
    pub frames: Vec<Fotograma>,
    /// Every value used, defaults included.
    pub settings: BTreeMap<String, Valor>,
    /// The body measures the model ran on.
    pub body: Vec<MedidaUsada>,
    /// Every length of the body, to draw it (SPEC-0069 §2.12).
    pub body_lengths: Vec<MedidaUsada>,
    /// The work on the bar during the rise, J; `None` without one.
    pub work_j: Option<f64>,
    /// What readings across the frames hold under.
    pub assumptions: Vec<Supuesto>,
}

/// A setting's value.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Valor {
    /// A number.
    Numero(f64),
    /// An option, by name.
    Opcion(String),
}

/// One served posture and its moments (SPEC-0066 `Frame`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Fotograma {
    /// Progress along the model's convention, `0..=1`.
    pub progress: f64,
    /// The named points.
    pub points: Vec<Punto>,
    /// Each reported joint's moment.
    pub moments: Vec<Momento>,
    /// What this frame's numbers hold under.
    pub assumptions: Vec<Supuesto>,
}

/// A named point in the sagittal plane.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Punto {
    /// `ankle`, `knee`, `hip`, `shoulder`, `bar`, …
    pub name: String,
    /// Where.
    pub at: Xy,
}

/// Sagittal coordinates, metres.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Xy {
    /// Horizontal.
    pub x: f64,
    /// Vertical.
    pub y: f64,
}

/// One joint's moment (SPEC-0045 `JointMoment`).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Momento {
    /// The joint.
    pub joint: Articulacion,
    /// The group that resists it.
    pub resisting: GrupoResistente,
    /// N·m, signed: positive loads the extensors.
    pub moment: f64,
    /// The ± from the placement spreads, N·m.
    pub uncertainty: f64,
}

/// A body measure as the range ran on it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct MedidaUsada {
    /// The `body` key.
    pub key: String,
    /// The value, in the measure's unit.
    pub value: f64,
    /// Where it came from.
    pub source: Fuente,
}

/// Where a body measure came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fuente {
    /// The request gave it.
    Measured,
    /// The anthropometric table, scaled by height.
    Table,
    /// The standard body's cited value.
    Standard,
}

/// A joint (SPEC-0045 `Joint`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Articulacion {
    /// The hip.
    Hip,
    /// The knee.
    Knee,
    /// The ankle.
    Ankle,
    /// L5/S1.
    Lumbar,
    /// The elbow.
    Elbow,
    /// The glenohumeral joint.
    Shoulder,
}

/// The muscle group resisting a joint's moment (SPEC-0045 `ResistingGroup`:
/// each joint's extensors resist a positive moment, its flexors a negative one).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrupoResistente {
    /// Resist a positive hip moment.
    HipExtensors,
    /// Resist a negative hip moment.
    HipFlexors,
    /// Resist a positive knee moment.
    KneeExtensors,
    /// Resist a negative knee moment.
    KneeFlexors,
    /// Resist a positive ankle moment.
    PlantarFlexors,
    /// Resist a negative ankle moment.
    Dorsiflexors,
    /// Resist a positive lumbar moment.
    SpinalErectors,
    /// Resist a negative lumbar moment.
    Abdominals,
    /// Resist a positive elbow moment.
    ElbowExtensors,
    /// Resist a negative elbow moment.
    ElbowFlexors,
    /// Resist a positive shoulder moment.
    ShoulderExtensors,
    /// Resist a negative shoulder moment.
    ShoulderFlexors,
}

/// Something the numbers hold under (SPEC-0045 `Assumption`; each variant's
/// meaning is documented there).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", tag = "assumption")]
pub enum Supuesto {
    /// Everything happens in one plane.
    SagittalPlane,
    /// Moment equilibrium, no acceleration terms.
    QuasiStatic,
    /// Segments are rigid.
    RigidSegments,
    /// One posture, not a rep.
    SinglePosture {
        /// Which posture.
        at: Posicion,
    },
    /// The posture was solved under a convention, not observed.
    SolvedBaseline,
    /// The trunk is one rigid link through L5/S1.
    RigidTrunkLumbar,
    /// Segment masses are table fractions of body mass.
    TableDerivedMasses,
    /// At least one length came from the table.
    TableDerivedLengths,
    /// The knee tracks over the foot in the frontal plane.
    KneesTrackFeet,
    /// Body fat is not in the model.
    BodyFatIgnored,
    /// The range's upright is a straight body over the mid-foot.
    StraightBodyUpright,
    /// Shank and femur advance together by convention.
    JointsAdvanceTogether,
    /// The standard body's dorsiflexion was used.
    StandardDorsiflexion,
    /// The tree is rooted at a point held fixed.
    FixedRoot {
        /// Which point.
        at: Raiz,
    },
    /// No balance is solved.
    BalanceNotModelled,
    /// The moments are one arm's.
    OneArm,
    /// The grip sits at the hand's centre of mass.
    GripAtHandCom,
    /// The moving joint's angle is interpolated linearly.
    InterpolatedMotion,
    /// A generic 1:1 cable station without friction.
    GenericCableStation,
}

/// Which posture a single-posture reading is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Posicion {
    /// Femur horizontal.
    Parallel,
    /// The range's upright.
    Upright,
    /// Part-way.
    Partial,
}

/// The point a model's tree is rooted at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Raiz {
    /// The glenohumeral joint.
    Shoulder,
}

/// How a range ended (SPEC-0066 `End`).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Fin {
    /// The whole motion.
    Complete,
    /// A prefix of frames, then why it went no further.
    Stopped {
        /// The progress reached, `0..1`.
        reached: f64,
        /// Why.
        reason: Razon,
    },
    /// No frames: the motion cannot start.
    Rejected {
        /// Why.
        reason: Razon,
    },
}

/// Why a range stopped or could not start (SPEC-0066 `Reason`).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", tag = "source")]
pub enum Razon {
    /// The squat's own rejection.
    Squat(RechazoSentadilla),
    /// The squat's convention passes horizontal on the way down.
    ConventionPassesHorizontal,
}

/// Why the squat rejected a posture (SPEC-0045 `Rejection`).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", tag = "reason")]
pub enum RechazoSentadilla {
    /// The balance has no solution in the unknown's domain.
    DoesNotBalance {
        /// Which unknown ran out of domain.
        unknown: Incognita,
    },
    /// A solved joint angle is outside the range observed in lifting.
    AnatomicallyImplausible {
        /// The joint.
        joint: Articulacion,
        /// The solved angle, degrees.
        angle_deg: f64,
    },
    /// The depth needs more range than the lifter has.
    DepthNotReachable {
        /// The joint that runs out first.
        limiting: Articulacion,
        /// The least range at which the depth is reached, degrees.
        needed_deg: f64,
        /// What the lifter has, degrees.
        available_deg: f64,
    },
}

/// The unknown the squat's balance is solved for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Incognita {
    /// The trunk's angle from vertical.
    TrunkAngle,
    /// The shank's angle from vertical.
    ShankAngle,
}
