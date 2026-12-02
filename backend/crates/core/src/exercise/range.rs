//! SPEC-0066 §2.3 — what every exercise's range returns: how it ended, its
//! frames (named points and joint moments), the settings used and what it
//! all holds under.

use serde::Serialize;

use super::body::UsedMeasure;
use super::input::Values;
use crate::biomech::{Assumption, JointMoment, Metres, Point, Rejection};

/// One exercise's range of postures.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExerciseRange {
    /// Whether it reached its end, stopped part-way, or could not start.
    pub end: End,
    /// The frames the model stands behind, in order; empty when rejected.
    pub frames: Vec<Frame>,
    /// Every value used, defaults included (R-0066 AC2).
    pub settings: Values,
    /// The placement spreads each moment's uncertainty comes from.
    pub spreads: Vec<NamedSpread>,
    /// Every body measure the model ran on, with its value and source
    /// (measured, table or standard): the body's half of R-0066 AC2.
    pub body: Vec<UsedMeasure>,
    /// What readings across the frames hold under.
    pub assumptions: Vec<Assumption>,
    /// Every length of the body the range ran on, so a client can draw that
    /// body (SPEC-0069 §2.12). `body` stays what the model used; this is the
    /// whole body, in [`super::body::body_lengths`]'s order.
    pub body_lengths: Vec<UsedMeasure>,
    /// The work on the bar during the rise, J: `m · g · h`, `h` the bar's rise
    /// over the served frames (SPEC-0069 §2.12). `None` without a bar, with an
    /// empty one, or with no frames.
    pub work_j: Option<f64>,
}

/// A placement spread, by name (SPEC-0045 §2.8, SPEC-0066 §2.3.1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct NamedSpread {
    /// e.g. `l5s1_placement`, `com_placement`.
    pub name: &'static str,
    /// The spread, metres.
    pub metres: Metres,
}

/// How a range ended (SPEC-0059's `end`, generalized).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum End {
    /// The whole motion.
    Complete,
    /// A prefix of frames, then why the motion could go no further.
    Stopped {
        /// The progress reached, `0..1`.
        reached: f64,
        /// Why it stopped.
        reason: Reason,
    },
    /// No frames: the motion cannot start.
    Rejected {
        /// Why.
        reason: Reason,
    },
}

/// Why a range stopped or could not start: a closed set for the library.
/// Further variants arrive with the exercises that can reach them.
///
/// Tagged `source`, not `reason`: the squat's [`Rejection`] is itself tagged
/// `reason`, and one object must not carry the key twice.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", tag = "source")]
pub enum Reason {
    /// The squat's own rejection, unchanged.
    Squat(Rejection),
    /// The squat's bottom balances, but its convention passes horizontal on
    /// the way down (SPEC-0045 §2.6.6, `Stopped { bottom: None }`).
    ConventionPassesHorizontal,
}

/// One posture and its moments.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Frame {
    /// Progress along the model's convention, `0..=1`.
    pub progress: f64,
    /// The named points the app draws (`ankle`, `knee`, `hip`, `shoulder`,
    /// `bar`, …).
    pub points: Vec<NamedPoint>,
    /// The solved angles, read-outs (R-0067 OQ-2).
    pub angles: Vec<NamedAngle>,
    /// Each reported joint's moment, signed, with its resisting group and
    /// uncertainty.
    pub moments: Vec<JointMoment>,
    /// What this frame's numbers hold under (R-0066 §1).
    pub assumptions: Vec<Assumption>,
}

/// A point the app draws, by name.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct NamedPoint {
    /// `ankle`, `knee`, `hip`, `shoulder`, `bar`, …
    pub name: &'static str,
    /// Where, in the sagittal plane.
    pub at: Point,
}

/// A solved angle, by name.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct NamedAngle {
    /// e.g. `shank`, `knee_flexion`, `hip_flexion`, `trunk_lean`.
    pub name: &'static str,
    /// Degrees, signed as the model states each one.
    pub deg: f64,
}
