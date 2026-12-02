//! SPEC-0066 §2.3 — the back squat in the library: an adapter over
//! `biomech::squat_range`, with its numbers unchanged.

use super::body::{
    body_lengths, body_measures, used_lengths, BodyMeasures, Source, UsedMeasure,
    STANDARD_DORSIFLEXION_DEG,
};
use super::description::{Description, Equipment, Group, Parameter, ParameterKind};
use super::input::{Invalid, Values};
use super::range::{End, ExerciseRange, Frame, NamedAngle, NamedPoint, NamedSpread, Reason};
use super::{ExerciseModel, LibraryError};
use crate::biomech::{
    squat_range, Assumption, Body, Dorsiflexion, FrameCount, Joint, Metres, ModelError, RangeEnd,
    RangeFrame, COM_PLACEMENT_SPREAD_M, G, L5S1_PLACEMENT_SPREAD_M,
};
use crate::technique::Lift;
use crate::workout::LoadKg;

/// The high-bar back squat of SPEC-0045 and SPEC-0059.
pub(super) struct BackSquat;

/// The squat's body measures. Dorsiflexion is the lifter's, a body measure
/// (SPEC-0066 §2.3.1).
const BODY: [&str; 4] = ["thigh", "shank", "trunk", "dorsiflexion_deg"];

impl ExerciseModel for BackSquat {
    fn describe(&self) -> Description {
        Description {
            id: "back_squat",
            name_es: "Sentadilla trasera",
            name_en: "Back squat",
            aliases: &["back squat", "sentadilla", "sentadilla trasera"],
            equipment: Equipment::FreeWeight,
            joints: &[Joint::Hip, Joint::Knee, Joint::Ankle, Joint::Lumbar],
            body: body_measures(&BODY),
            parameters: vec![Parameter {
                key: "bar_kg",
                group: Group::Load,
                // 0 is the bodyweight squat.
                kind: ParameterKind::Number {
                    unit: "kg",
                    min: 0.0,
                    max: 1000.0,
                    step: 2.5,
                    default: Some(0.0),
                },
            }],
            pairs: &[],
            in_plan_as: Some(Lift::Squat),
        }
    }

    fn range(
        &self,
        body: &Body,
        measures: &BodyMeasures,
        values: &Values,
        frames: FrameCount,
    ) -> Result<ExerciseRange, LibraryError> {
        // The standard body's cited dorsiflexion when the lifter gave none,
        // stated in the result (SPEC-0066 §2.3.1). The model itself always
        // takes one (SPEC-0045 §2.6.1.1).
        let ankle = match measures.dorsiflexion() {
            Some(lifter_s) => lifter_s,
            None => Dorsiflexion::from_degrees(STANDARD_DORSIFLEXION_DEG).ok_or(Invalid {
                field: "dorsiflexion_deg",
            })?,
        };
        let bar_kg = values.require("bar_kg")?;
        let bar = if bar_kg > 0.0 {
            Some(LoadKg::try_new(bar_kg).map_err(|_| Invalid { field: "bar_kg" })?)
        } else {
            None
        };
        let settings = values.clone();
        let standard = measures.dorsiflexion().is_none();
        let with_standard = |mut assumptions: Vec<Assumption>| {
            if standard {
                assumptions.push(Assumption::StandardDorsiflexion);
            }
            assumptions
        };
        let (end, frames, assumptions) = match squat_range(body, bar, ankle, frames) {
            Ok(range) => (
                end_of(range.end),
                range.frames.iter().map(frame_of).collect(),
                range.assumptions,
            ),
            Err(ModelError::Rejected(rejection)) => (
                End::Rejected {
                    reason: Reason::Squat(rejection),
                },
                Vec::new(),
                Vec::new(),
            ),
            Err(ModelError::Kernel(e)) => return Err(e.into()),
        };
        let work = work_j(bar, &frames);
        Ok(ExerciseRange {
            end,
            frames,
            settings,
            spreads: spreads(),
            body: used_body(body, measures, ankle),
            assumptions: with_standard(assumptions),
            body_lengths: body_lengths(body, measures),
            work_j: work,
        })
    }
}

/// The work on the bar during the rise, J (SPEC-0069 §2.12): `bar · g · h`,
/// `h` the served `bar` points' rise. `None` for an empty bar (`bar` is
/// `None`, as the model takes it) or no frames (a rejected range).
fn work_j(bar: Option<LoadKg>, frames: &[Frame]) -> Option<f64> {
    let kg = bar?.get();
    let heights = frames
        .iter()
        .flat_map(|f| f.points.iter())
        .filter(|p| p.name == "bar")
        .map(|p| p.at.y.0);
    let (low, high) = heights.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), y| {
        (l.min(y), h.max(y))
    });
    (high >= low).then_some(kg * G * (high - low))
}

/// The squat's end in the library's terms. Pure, so every case is testable,
/// including `Stopped { bottom: None }`, which no fixture input reaches.
pub(super) fn end_of(end: RangeEnd) -> End {
    match end {
        RangeEnd::Bottom => End::Complete,
        RangeEnd::Stopped {
            reached,
            bottom: None,
        } => End::Stopped {
            reached,
            reason: Reason::ConventionPassesHorizontal,
        },
        RangeEnd::Stopped {
            reached,
            bottom: Some(rejection),
        } => End::Stopped {
            reached,
            reason: Reason::Squat(rejection),
        },
    }
}

/// A squat frame's points, moments and assumptions, unchanged.
fn frame_of(f: &RangeFrame) -> Frame {
    let p = &f.posture;
    let named = |name, at| NamedPoint { name, at };
    let mut points = vec![
        named("ankle", p.ankle),
        named("knee", p.knee),
        named("hip", p.hip),
        named("shoulder", p.shoulder),
    ];
    if let Some(load) = p.load {
        points.push(named("bar", load.at));
    }
    let angle = |name, deg| NamedAngle { name, deg };
    Frame {
        progress: f.progress,
        points,
        angles: vec![
            angle("shank", f.shank_deg),
            angle("knee_flexion", f.knee_flexion_deg),
            angle("hip_flexion", f.hip_flexion_deg),
            angle("trunk_lean", f.trunk_lean_deg),
        ],
        moments: f.mechanics.joints.to_vec(),
        assumptions: f.mechanics.assumptions.clone(),
    }
}

/// The squat's placement spreads, SPEC-0045 §2.8's `Uncertainty`.
fn spreads() -> Vec<NamedSpread> {
    vec![
        NamedSpread {
            name: "l5s1_placement",
            metres: Metres(L5S1_PLACEMENT_SPREAD_M),
        },
        NamedSpread {
            name: "com_placement",
            metres: Metres(COM_PLACEMENT_SPREAD_M),
        },
    ]
}

/// The body the squat ran on: each length as scaled (measured or table) and
/// the dorsiflexion (measured or standard).
fn used_body(body: &Body, measures: &BodyMeasures, ankle: Dorsiflexion) -> Vec<UsedMeasure> {
    let mut used = used_lengths(body, measures, &BODY);
    used.push(UsedMeasure {
        key: "dorsiflexion_deg",
        value: ankle.degrees(),
        source: if measures.dorsiflexion().is_some() {
            Source::Measured
        } else {
            Source::Standard
        },
    });
    used
}
