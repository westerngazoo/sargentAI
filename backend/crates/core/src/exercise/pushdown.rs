//! SPEC-0066 §2.5 — the triceps pushdown: one arm, a cable from the hand to a
//! high pulley, the elbow swept from flexed to extended (the press).

use super::arm::{arm_range, degrees, ArmLoad, Sweep};
use super::body::{body_measures, BodyMeasures};
use super::description::{Description, Equipment, Group, Ordered, Parameter, ParameterKind};
use super::input::{Invalid, Values};
use super::range::ExerciseRange;
use super::{ExerciseModel, LibraryError};
use crate::biomech::{Body, FrameCount, Joint, Metres, Point, G};

/// The standing cable triceps pushdown, one arm.
///
/// The pulley must sit away from the grip: a cable of zero length has no line
/// of action and garust gives it no force. A pulley below the grip is
/// computed as it is (the cable pulls down and the flexors resist), and the
/// frame's moments say so.
pub(super) struct TricepsPushdown;

/// The pushdown's body measures: the legs and trunk place the shoulder, and
/// so the cable's angle (SPEC-0066 §2.5), besides the arm.
const BODY: [&str; 5] = ["thigh", "shank", "trunk", "upper_arm", "forearm"];

impl ExerciseModel for TricepsPushdown {
    fn describe(&self) -> Description {
        Description {
            id: "triceps_pushdown",
            name_es: "Extensión de tríceps en polea",
            name_en: "Triceps pushdown",
            aliases: &[
                "triceps pushdown",
                "tricep pushdown",
                "extensión de tríceps en polea",
                "jalón de tríceps",
            ],
            equipment: Equipment::Cable,
            joints: &[Joint::Elbow, Joint::Shoulder],
            body: body_measures(&BODY),
            parameters: vec![
                degrees("upper_arm_deg", -30.0, 30.0, 0.0),
                degrees("elbow_extended_deg", 0.0, 40.0, 5.0),
                degrees("elbow_flexed_deg", 60.0, 130.0, 100.0),
                metres("pulley_height_m", 1.5, 2.6, 2.2),
                metres("pulley_ahead_m", -0.3, 0.8, 0.1),
                Parameter {
                    key: "stack_kg",
                    group: Group::Load,
                    kind: ParameterKind::Number {
                        unit: "kg",
                        min: 0.0,
                        max: 100.0,
                        step: 2.5,
                        default: Some(20.0),
                    },
                },
                // The usual pushdown is two hands on a bar or rope; each arm
                // takes its share of the stack (66-c2, owner).
                Parameter {
                    key: "hands",
                    group: Group::Load,
                    kind: ParameterKind::Choice {
                        options: &["one", "two"],
                        default: Some("two"),
                    },
                },
            ],
            pairs: &[Ordered {
                low: "elbow_extended_deg",
                high: "elbow_flexed_deg",
            }],
            in_plan_as: None,
        }
    }

    fn range(
        &self,
        body: &Body,
        measures: &BodyMeasures,
        settings: &Values,
        frames: FrameCount,
    ) -> Result<ExerciseRange, LibraryError> {
        // The press: from flexed to extended.
        let sweep = Sweep {
            upper_arm: settings.require("upper_arm_deg")?,
            elbow_from: settings.require("elbow_flexed_deg")?,
            elbow_to: settings.require("elbow_extended_deg")?,
        };
        // Set from the floor and ahead of the shoulder; the arm's shoulder
        // sits at this lifter's upright height, so the cable's angle is theirs
        // (SPEC-0066 §2.5).
        let pulley = Point {
            x: Metres(settings.require("pulley_ahead_m")?),
            y: Metres(settings.require("pulley_height_m")?),
        };
        // One arm's cable: the stack's weight shared by the hands on it.
        let hands = match settings.choice("hands") {
            Some("one") => 1.0,
            Some("two") => 2.0,
            _ => return Err(Invalid { field: "hands" }.into()),
        };
        let load = ArmLoad::Cable {
            pulley,
            tension_n: settings.require("stack_kg")? * G / hands,
        };
        Ok(arm_range(
            body,
            (measures, &BODY),
            settings,
            frames,
            sweep,
            load,
        )?)
    }
}

/// A machine setting in metres, a centimetre step.
fn metres(key: &'static str, min: f64, max: f64, default: f64) -> Parameter {
    Parameter {
        key,
        group: Group::Machine,
        kind: ParameterKind::Number {
            unit: "m",
            min,
            max,
            step: 0.01,
            default: Some(default),
        },
    }
}
