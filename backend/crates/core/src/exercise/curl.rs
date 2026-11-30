//! SPEC-0066 §2.5 — the dumbbell curl: one arm, a dumbbell at the hand, the
//! elbow swept from extended to flexed.

use super::arm::{arm_range, degrees, ArmLoad, Sweep};
use super::body::{body_measures, BodyMeasures};
use super::description::{Description, Equipment, Group, Ordered, Parameter, ParameterKind};
use super::input::Values;
use super::range::ExerciseRange;
use super::{ExerciseModel, LibraryError};
use crate::biomech::{Body, FrameCount, Joint};

/// The standing dumbbell curl, one arm.
pub(super) struct DumbbellCurl;

/// The curl's body measures. The legs and trunk only place the shoulder for
/// the drawing, which no moment depends on, so they are not asked for.
const BODY: [&str; 2] = ["upper_arm", "forearm"];

impl ExerciseModel for DumbbellCurl {
    fn describe(&self) -> Description {
        Description {
            id: "dumbbell_curl",
            name_es: "Curl con mancuerna",
            name_en: "Dumbbell curl",
            aliases: &[
                "dumbbell curl",
                "biceps curl",
                "bicep curl",
                "curl con mancuerna",
                "curl de bíceps",
            ],
            equipment: Equipment::FreeWeight,
            joints: &[Joint::Elbow, Joint::Shoulder],
            body: body_measures(&BODY),
            parameters: vec![
                degrees("upper_arm_deg", -20.0, 45.0, 0.0),
                degrees("elbow_extended_deg", 5.0, 60.0, 10.0),
                degrees("elbow_flexed_deg", 60.0, 150.0, 140.0),
                Parameter {
                    key: "dumbbell_kg",
                    group: Group::Load,
                    kind: ParameterKind::Number {
                        unit: "kg",
                        min: 0.0,
                        max: 100.0,
                        step: 0.5,
                        default: Some(10.0),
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
        let sweep = Sweep {
            upper_arm: settings.require("upper_arm_deg")?,
            elbow_from: settings.require("elbow_extended_deg")?,
            elbow_to: settings.require("elbow_flexed_deg")?,
        };
        let load = ArmLoad::Dumbbell {
            kg: settings.require("dumbbell_kg")?,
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
